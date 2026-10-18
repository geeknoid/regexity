use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use regexity::{Dialect, RegexBuilder, RegexSetBuilder};
use regexity_macros_impl::PlanBackend;
use std::{
    env, fs,
    path::{Path, PathBuf},
};
use syn::{
    Token,
    parse::{Parse, ParseStream},
    punctuated::Punctuated,
};

struct Matcher {
    name: syn::Ident,
    pattern: syn::LitStr,
    flags: Vec<String>,
    dialect: Option<String>,
    forced: bool,
}

impl Parse for Matcher {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let name = input.parse()?;
        input.parse::<Token![,]>()?;
        let pattern = input.parse()?;
        let mut result = Self {
            name,
            pattern,
            flags: Vec::new(),
            dialect: None,
            forced: false,
        };
        while input.parse::<Token![,]>().is_ok() && !input.is_empty() {
            let flag: syn::Ident = input.parse()?;
            if input.parse::<Token![=]>().is_ok() {
                let value: syn::Ident = input.parse()?;
                match flag.to_string().as_str() {
                    "dialect" => result.dialect = Some(value.to_string()),
                    "force_backend" => {
                        assert_eq!(value, "Cps");
                        result.forced = true;
                    }
                    _ => panic!("unrecognized original matcher option"),
                }
            } else {
                result.flags.push(flag.to_string());
            }
        }
        Ok(result)
    }
}

fn read(path: &Path) -> syn::File {
    println!("cargo:rerun-if-changed={}", path.display());
    syn::parse_file(&fs::read_to_string(path).expect("original source")).expect("original AST")
}

fn expand(item: &syn::ItemMacro) -> TokenStream {
    if item
        .mac
        .path
        .segments
        .last()
        .is_some_and(|segment| segment.ident == "regex_set")
    {
        let parser = |input: ParseStream<'_>| -> syn::Result<(syn::Ident, Vec<syn::LitStr>)> {
            let name = input.parse()?;
            input.parse::<Token![,]>()?;
            let content;
            syn::bracketed!(content in input);
            let patterns = Punctuated::<syn::LitStr, Token![,]>::parse_terminated(&content)?;
            Ok((name, patterns.into_iter().collect()))
        };
        use syn::parse::Parser as _;
        let (name, patterns) = parser
            .parse2(item.mac.tokens.clone())
            .expect("original set");
        return RegexSetBuilder::new(name.to_string(), patterns.iter().map(syn::LitStr::value))
            .build()
            .expect("actual native set codegen");
    }
    let matcher: Matcher =
        syn::parse2(item.mac.tokens.clone()).expect("original regex declaration");
    let mut builder = RegexBuilder::new(matcher.name.to_string(), matcher.pattern.value());
    for flag in &matcher.flags {
        builder = match flag.as_str() {
            "bytes" => builder.bytes(true),
            "multi_line" => builder.multi_line(true),
            "push" => builder.push(true),
            _ => panic!("unrecognized original flag {flag}"),
        };
    }
    builder = match matcher.dialect.as_deref() {
        None => builder,
        Some("Pcre") => builder.dialect(Dialect::Pcre),
        Some("Java") => builder.dialect(Dialect::Java),
        Some(other) => panic!("unrecognized original dialect {other}"),
    };
    if matcher.forced {
        builder = builder.force_backend(PlanBackend::Cps);
    }
    builder.build().expect("actual selected native codegen")
}

fn array_entry(item: &mut syn::ItemConst, index: usize) -> syn::Expr {
    let syn::Expr::Reference(reference) = &*item.expr else {
        panic!("array registry reference")
    };
    let syn::Expr::Array(array) = &*reference.expr else {
        panic!("array registry")
    };
    let selected = array.elems[index].clone();
    item.expr = syn::parse_quote!(&[#selected]);
    selected
}

fn declaration(item: syn::Item, output: &mut TokenStream, native: &mut TokenStream) {
    match item {
        syn::Item::Macro(item)
            if item.mac.path.segments.last().is_some_and(|segment| {
                segment.ident == "regex" || segment.ident == "regex_set"
            }) =>
        {
            let expanded = expand(&item);
            output.extend(expanded.clone());
            native.extend(expanded);
        }
        syn::Item::Fn(mut item) => {
            item.attrs.retain(|attr| {
                !matches!(
                    attr.path()
                        .segments
                        .first()
                        .expect("attribute")
                        .ident
                        .to_string()
                        .as_str(),
                    "library_benchmark" | "benches" | "bench" | "metabench"
                )
            });
            output.extend(item.into_token_stream());
        }
        syn::Item::Struct(mut item) if item.ident == "Prepared" => {
            item.vis = syn::parse_quote!(pub);
            output.extend(item.into_token_stream());
        }
        item => output.extend(item.into_token_stream()),
    }
}

fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest"))
        .join("../..")
        .canonicalize()
        .expect("checkout");
    let benches = root.join("crates/regexity/benches");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("output"));
    let index: usize = env::var("REGEXITY_OPERATION_INDEX")
        .unwrap_or_else(|_| "0".into())
        .parse()
        .expect("numeric index");
    let regime = env::var_os("CARGO_FEATURE_REGIME").is_some();
    let reverse = env::var_os("CARGO_FEATURE_REVERSE").is_some();
    let performance = env::var_os("CARGO_FEATURE_PERFORMANCE").is_some();
    assert_eq!(
        usize::from(regime) + usize::from(reverse) + usize::from(performance),
        1
    );
    let target = if regime {
        "regime_matrix"
    } else if reverse {
        "reverse_gungraun"
    } else {
        "performance"
    };
    assert!(
        index
            < if regime {
                154
            } else if reverse {
                96
            } else {
                64
            }
    );
    let mut original = read(&benches.join(format!("{target}.rs")));
    let mut output = TokenStream::new();
    let mut native = TokenStream::new();
    let mut original_reduction = Vec::new();
    let mut original_repetitions = Vec::new();
    if regime {
        let main = original
            .items
            .iter()
            .find_map(|item| match item {
                syn::Item::Fn(function) if function.sig.ident == "main" => Some(function),
                _ => None,
            })
            .expect("original regime main");
        let name = |statement: &syn::Stmt, wanted: &str| {
            matches!(statement, syn::Stmt::Local(local)
                if matches!(&local.pat, syn::Pat::Ident(pat) if pat.ident == wanted))
        };
        let start = main
            .block
            .stmts
            .iter()
            .position(|stmt| name(stmt, "got"))
            .expect("original Count reduction");
        original_reduction.extend_from_slice(&main.block.stmts[start..main.block.stmts.len() - 1]);
        assert!(matches!(
            original_reduction.last(),
            Some(syn::Stmt::Expr(syn::Expr::ForLoop(_), _))
        ));
        let repetitions = main
            .block
            .stmts
            .iter()
            .position(|stmt| name(stmt, "repetitions"))
            .expect("original repetition expression");
        original_repetitions.extend_from_slice(&main.block.stmts[repetitions..=repetitions + 1]);
    }
    let registry_name = if regime { "PATTERNS" } else { "CASES" };
    let mut selected = TokenStream::new();
    if !performance {
        for item in &mut original.items {
            if let syn::Item::Const(item) = item
                && item.ident == registry_name
            {
                selected =
                    array_entry(item, if regime { index / 7 } else { index }).to_token_stream();
            }
        }
    }
    let selected_text = selected.to_string();
    let mut oracle_matcher = None;
    for item in original.items {
        match &item {
            syn::Item::Macro(item) if item.mac.path.is_ident("include") => continue,
            syn::Item::Macro(item) if !item.mac.path.is_ident("regex") && item.ident.is_none() => {
                continue;
            }
            syn::Item::Macro(item) if !performance && item.mac.path.is_ident("regex") => {
                let matcher: Matcher = syn::parse2(item.mac.tokens.clone()).expect("matcher");
                if !selected_text
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| matcher.name == word)
                {
                    continue;
                }
                oracle_matcher = Some(matcher);
            }
            syn::Item::Use(item)
                if item.to_token_stream().to_string().contains("gungraun")
                    || item.to_token_stream().to_string().contains("criterion")
                    || item
                        .to_token_stream()
                        .to_string()
                        .contains("regexity_macros_impl")
                    || performance
                        && item
                            .to_token_stream()
                            .to_string()
                            .contains("regexity_bench_corpus") =>
            {
                continue;
            }
            syn::Item::Fn(item)
                if item.sig.ident == "main"
                    || performance
                        && ![
                            "all_scenarios",
                            "prepare",
                            "setup_regexity",
                            "setup_reference",
                            "bench_regexity",
                            "bench_regex_crate",
                            "setup_binary",
                            "bench_regexity_binary",
                            "bench_regex_crate_binary",
                        ]
                        .iter()
                        .any(|name| item.sig.ident == *name) =>
            {
                continue;
            }
            _ => {}
        }
        declaration(item, &mut output, &mut native);
    }
    let instruction = benches
        .join("instruction_label.rs")
        .to_str()
        .expect("UTF8 path")
        .to_owned();
    output.extend(quote!(include!(#instruction);));
    if performance {
        let customer = read(&benches.join("customer_suite.rs"));
        for item in customer.items {
            declaration(item, &mut output, &mut native);
        }
        output.extend(performance_support(&root, &out, index, &mut native));
    } else if regime {
        output.extend(regime_support(
            index,
            &original_reduction,
            &original_repetitions,
        ));
    } else {
        output.extend(reverse_support());
    }
    if let Some(matcher) = oracle_matcher {
        let name = matcher.name;
        let bytes = matcher.flags.iter().any(|flag| flag == "bytes");
        let pattern = matcher.pattern.value();
        let equivalent = match matcher.dialect.as_deref() {
            Some("Pcre") => pattern.replace(r"\Z", r"\z"),
            Some("Java") if pattern.contains(r"\Z") => pattern.replace(r"\Z", r"\z"),
            Some("Java") => {
                pattern.replace("(?m:^", r"(?m:(?:\A|^|[\r\x{85}\x{2028}\x{2029}])")
            }
            _ => pattern,
        };
        output.extend(quote! {
            fn ordered_oracle(text: &str) -> serde_json::Value {
                let reference = regex::bytes::RegexBuilder::new(#equivalent)
                    .unicode(!#bytes).build().expect("explicit equivalent independent reference");
                ORACLE_TEXT
                ORACLE_CALL
            }
        }.to_string().replace("ORACLE_TEXT", if matcher.dialect.as_deref() == Some("Pcre") {
            "let reference_text = text.strip_suffix('\\n').unwrap_or(text);"
        } else if matcher.dialect.as_deref() == Some("Java") && equivalent.ends_with(r"\z") && matcher.pattern.value().contains(r"\Z") {
            "let reference_text = text.strip_suffix(\"\\r\\n\").unwrap_or_else(|| text.strip_suffix(['\\n', '\\r', '\\u{85}', '\\u{2028}', '\\u{2029}']).unwrap_or(text));"
        } else { "let reference_text = text;" }).replace("ORACLE_CALL", &if bytes {
            quote!(crate::compare_bytes_at(&#name, &reference, text.as_bytes(), reference_text.as_bytes())).to_string()
        } else {
            quote!(crate::compare_str_at(&#name, &reference, text, reference_text.as_bytes())).to_string()
        }).parse::<TokenStream>().expect("oracle tokens"));
    }
    fs::write(out.join("original.rs"), output.to_string()).expect("original AST output");
    fs::write(out.join("native_generated.rs"), native.to_string())
        .expect("native generated source");
    println!("cargo:rustc-env=REGEXITY_OPERATION_TARGET={target}");
    println!("cargo:rustc-env=REGEXITY_OPERATION_COMPILED_INDEX={index}");
    println!("cargo:rerun-if-env-changed=REGEXITY_OPERATION_INDEX");
}

fn regime_support(index: usize, reduction: &[syn::Stmt], repetitions: &[syn::Stmt]) -> TokenStream {
    let regime = index % 7;
    quote! {
        pub struct Input {
            pattern: &'static PatternCase, text: String, reference: regex::Regex,
            engine: &'static String, repetitions: usize,
        }
        pub fn setup_native() -> Input {
            let pattern = &PATTERNS[0];
            let text = HaystackRegime::ALL[#regime].materialize(pattern.sample);
            let reference = reference(pattern.pattern);
            let engine = Box::leak(Box::new(crate::engine()));
            let args: Vec<String> = Vec::new();
            #(#repetitions)*
            crate::attest(&format!("{}/{}", pattern.name, HaystackRegime::ALL[#regime].name()), text.as_bytes());
            Input { pattern, text, reference, engine, repetitions }
        }
        #[inline(never)]
        pub fn run(input: Input) -> usize {
            let Input { pattern, text, reference, engine, repetitions } = input;
            #(#reduction)*
            got
        }
        pub fn parity() -> serde_json::Value {
            let input = setup_native();
            let certificate = ordered_oracle(&input.text);
            let expected = input.reference.find_iter(&input.text).count();
            assert_eq!((input.pattern.ours)(&input.text), expected);
            certificate
        }
    }
}

fn reverse_support() -> TokenStream {
    quote! {
        pub type Input = Prepared;
        pub fn setup_native() -> Input {
            let input = setup(0);
            crate::attest(CASES[0].name, input.input.as_bytes());
            input
        }
        pub fn run(input: Input) -> usize { reverse(input) }
        pub fn parity() -> serde_json::Value {
            let input = setup_native();
            let certificate = ordered_oracle(&input.input);
            assert_eq!(reverse(input), CASES[0].expected);
            certificate
        }
    }
}

fn performance_support(
    root: &Path,
    out: &Path,
    index: usize,
    native: &mut TokenStream,
) -> TokenStream {
    let corpus = read(&root.join("crates/regexity_bench_corpus/src/lib.rs"));
    let mut shared = TokenStream::new();
    for item in corpus.items {
        let text = item.to_token_stream().to_string();
        if text.contains("pcre2")
            || text.contains("Re2")
            || text.contains("re2_")
            || matches!(&item, syn::Item::Macro(_))
            || matches!(&item, syn::Item::Struct(item) if item.ident == "ComparisonScenario")
            || matches!(&item, syn::Item::Enum(item) if item.ident == "EngineArm")
        {
            continue;
        }
        shared.extend(item.to_token_stream());
    }
    let mut generated = TokenStream::new();
    if (18..63).contains(&index) {
        let selected = corpus_source::selected(index - 18);
        fs::write(out.join("input.bin"), &selected.input).expect("durable curated input");
        let tokens: TokenStream = selected.tokens.parse().expect("native corpus Rust");
        native.extend(tokens.clone());
        let pattern = selected.pattern;
        let ci = selected.case_insensitive;
        let unicode = selected.unicode;
        let model: TokenStream = selected.model.parse().expect("original model");
        let name = selected.name;
        let call = if unicode {
            quote!(run_str(#model, &SelectedCorpus, h))
        } else {
            quote!(run_bytes(#model, &SelectedCorpus, h.as_bytes()))
        };
        let oracle = if unicode {
            quote!(crate::compare_str(&SelectedCorpus, &reference, h))
        } else {
            quote!(crate::compare_bytes(
                &SelectedCorpus,
                &reference,
                h.as_bytes()
            ))
        };
        let line_oracle = if unicode {
            quote!(crate::compare_str(
                &SelectedCorpus,
                &reference,
                std::str::from_utf8(line).expect("original Unicode line")
            ))
        } else {
            quote!(crate::compare_bytes(&SelectedCorpus, &reference, line))
        };
        let grep = selected.model == "Model::Grep" || selected.model == "Model::GrepCaptures";
        generated.extend(quote! {
            #tokens
            fn input() -> &'static str { include_str!(concat!(env!("OUT_DIR"), "/input.bin")) }
            fn ours(h: &str) -> usize { #call }
            fn theirs(h: &str) -> usize {
                static RE: std::sync::OnceLock<regex::bytes::Regex> = std::sync::OnceLock::new();
                let re = RE.get_or_init(|| regex::bytes::RegexBuilder::new(#pattern)
                    .case_insensitive(#ci).unicode(#unicode)
                    .size_limit(100 * (1 << 20)).dfa_size_limit(100 * (1 << 20))
                    .build().expect("a benchmark pattern must compile with the reference engine"));
                run_reference(#model, re, h.as_bytes())
            }
            pub static SCENARIOS: &[Scenario] = &[Scenario {
                name: #name, group: "", about: "", size: "", input, ours, theirs
            }];
            pub fn oracle(h: &str) -> serde_json::Value {
                let reference = regex::bytes::RegexBuilder::new(#pattern)
                    .case_insensitive(#ci).unicode(#unicode)
                    .size_limit(100 * (1 << 20)).dfa_size_limit(100 * (1 << 20))
                    .build().expect("independent original corpus reference");
                let whole_input = #oracle;
                let per_line = if #grep {
                    h.as_bytes().lines().map(|line| #line_oracle).collect::<Vec<_>>()
                } else { Vec::new() };
                serde_json::json!({"whole_input": whole_input, "per_line": per_line})
            }
        });
    } else {
        generated.extend(quote!(
            pub static SCENARIOS: &[Scenario] = &[];
        ));
    }
    let selected = if index < 18 { index } else { 18 };
    let binary = index == 63;
    let ours = env::var("REGEXITY_OPERATION_ENGINE").unwrap_or_else(|_| "ours".into()) == "ours";
    let boundary = if binary {
        if ours {
            quote!(bench_regexity_binary(input))
        } else {
            quote!(bench_regex_crate_binary(input))
        }
    } else if ours {
        quote!(bench_regexity(input))
    } else {
        quote!(bench_regex_crate(input))
    };
    let input_type = if binary {
        quote!(&'static [u8])
    } else {
        quote!(Prepared)
    };
    let setup = if binary {
        quote! {
            let input = setup_binary();
            crate::attest("bytes/png-signature", input);
            input
        }
    } else {
        quote! {
            let input = prepare(#selected, #ours);
            crate::attest(all_scenarios()[#selected].name, input.input.as_bytes());
            input
        }
    };
    let oracle = if binary {
        quote! {
            let input = setup_native();
            let reference = regex::bytes::Regex::new(r"(?-u)\x89PNG\r\n\x1a\n").expect("binary reference");
            crate::compare_bytes(&Magic, &reference, input)
        }
    } else if (18..63).contains(&index) {
        quote! {
            let input = setup_native();
            regexity_bench_corpus::oracle(input.input)
        }
    } else {
        quote! {
            let input = setup_native();
            customer_oracle(#index, input.input)
        }
    };
    println!("cargo:rerun-if-env-changed=REGEXITY_OPERATION_ENGINE");
    let shared_oracles = read(&root.join("tools/features-warmed/src/parity.rs"));
    let set_oracles = shared_oracles.items.into_iter().filter(|item| matches!(
        item, syn::Item::Fn(function) if function.sig.ident == "native_set" || function.sig.ident == "reference_set"
    ));
    quote! {
        mod regexity_bench_corpus { #shared #generated }
        mod shared_oracles {
            use regexity::RegexSet;
            use serde_json::{Value, json};
            #(#set_oracles)*
        }
        pub type Input = #input_type;
        pub fn setup_native() -> Input {
            #setup
        }
        pub fn run(input: Input) -> usize {
            #boundary
        }
        pub fn parity() -> serde_json::Value {
            #oracle
        }
    }
}
