use quote::{ToTokens, quote};
use std::{env, fs, path::PathBuf};

fn local_name(statement: &syn::Stmt) -> Option<&syn::Ident> {
    let syn::Stmt::Local(local) = statement else {
        return None;
    };
    let pattern = match &local.pat {
        syn::Pat::Type(pattern) => &*pattern.pat,
        pattern => pattern,
    };
    match pattern {
        syn::Pat::Ident(pattern) => Some(&pattern.ident),
        _ => None,
    }
}

fn write_reduced(
    declarations: &[syn::Item],
    statements: &[syn::Stmt],
    source: &std::path::Path,
    target: &str,
    index: usize,
) {
    let position = |name: &str| {
        statements
            .iter()
            .position(|statement| local_name(statement).is_some_and(|ident| ident == name))
            .expect("original reduced-regression local")
    };
    let setup = &statements[position("name")..position("empty")];
    let repetitions = &statements[position("repetitions")];
    let reduction = &statements[position("got")..statements.len() - 1];
    assert!(
        matches!(
            reduction.last(),
            Some(syn::Stmt::Expr(syn::Expr::ForLoop(_), _))
        ),
        "original native repetition loop changed"
    );
    let generated = quote! {
        #(#declarations)*

        pub struct Input {
            engine: &'static String,
            fixture: &'static Fixture,
            haystack: String,
            reference: regex::Regex,
            operation: Operation,
            repetitions: usize,
        }

        fn prepare(args: &'static [String]) -> Input {
            #(#setup)*
            #repetitions
            Input { engine, fixture, haystack, reference, operation, repetitions }
        }

        #[inline(never)]
        pub fn run(input: Input) -> usize {
            let Input { engine, fixture, haystack, reference, operation, repetitions } = input;
            let empty = false;
            #(#reduction)*
            got
        }
    };
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output"));
    fs::write(output.join("original.rs"), generated.to_string()).expect("write original AST");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-env-changed=REGEXITY_OFFICIAL_CASE_INDEX");
    println!("cargo:rustc-env=REGEXITY_OFFICIAL_TARGET={target}");
    println!("cargo:rustc-env=REGEXITY_OFFICIAL_COMPILED_INDEX={index}");
}

fn write_bounded(
    declarations: &[syn::Item],
    statements: &[syn::Stmt],
    source: &std::path::Path,
    target: &str,
    index: usize,
) {
    let position = |name: &str| {
        statements
            .iter()
            .position(|statement| local_name(statement).is_some_and(|ident| ident == name))
            .expect("original bounded CPS local")
    };
    let setup = &statements[position("case")..=position("text")];
    let reduction = &statements[position("count")];
    let generated = quote! {
        #(#declarations)*

        pub struct Input {
            case: &'static Case,
            text: &'static String,
            args: &'static [String],
            reference: ReferenceCase,
        }

        struct ReferenceCase {
            regex: &'static regex::Regex,
            count: fn(&regex::Regex, &str) -> usize,
        }

        fn reference_count(reference: &regex::Regex, text: &str) -> usize {
            reference.find_iter(text).count()
        }

        fn prepare(args: &'static [String]) -> Input {
            #(#setup)*
            let reference = Box::leak(Box::new(regex::Regex::new(case.pattern)
                .expect("independent original Count oracle pattern")));
            // The official exported boundary borrows both case and input;
            // materialization and destruction are outside that region.
            let text = Box::leak(Box::new(text));
            let reference = ReferenceCase { regex: reference, count: reference_count };
            Input { case, text, args, reference }
        }

        #[inline(never)]
        fn reference_boundary(case: &ReferenceCase, text: &str, empty: bool) -> usize {
            if empty {
                return 0;
            }
            (case.count)(case.regex, std::hint::black_box(text))
        }

        #[allow(
            clippy::let_and_return,
            clippy::needless_borrow,
            reason = "Preserve the original benchmark local and boundary invocation AST"
        )]
        #[inline(never)]
        pub fn run(input: Input) -> usize {
            let Input { case, text, args, reference } = input;
            match args.get(3).map(String::as_str) {
                Some("ours") => {
                    #reduction
                    count
                }
                Some("regex") => reference_boundary(&reference, text, false),
                _ => panic!("unknown bounded CPS native engine"),
            }
        }
    };
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output"));
    fs::write(output.join("original.rs"), generated.to_string()).expect("write original AST");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-env-changed=REGEXITY_OFFICIAL_CASE_INDEX");
    println!("cargo:rustc-env=REGEXITY_OFFICIAL_TARGET={target}");
    println!("cargo:rustc-env=REGEXITY_OFFICIAL_COMPILED_INDEX={index}");
}

fn main() {
    let backend = env::var_os("CARGO_FEATURE_BACKEND").is_some();
    let alternation = env::var_os("CARGO_FEATURE_ALTERNATION").is_some();
    let reduced = env::var_os("CARGO_FEATURE_REDUCED").is_some();
    let bounded = env::var_os("CARGO_FEATURE_BOUNDED_CPS").is_some();
    assert_eq!(
        usize::from(backend)
            + usize::from(alternation)
            + usize::from(reduced)
            + usize::from(bounded),
        1,
        "select exactly one original target"
    );
    let (target, selector) = if backend {
        ("backend_attribution", "groups")
    } else if reduced {
        ("reduced_regressions", "name")
    } else if bounded {
        ("bounded_cps_attribution", "name")
    } else {
        ("alternation_candidate_attribution", "branches")
    };
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"))
        .parent()
        .and_then(|path| path.parent())
        .expect("repository root")
        .to_owned();
    let source = root.join(format!("crates/regexity/benches/{target}.rs"));
    let mut parsed = syn::parse_file(&fs::read_to_string(&source).expect("original target source"))
        .expect("parse original benchmark");
    let index: usize = env::var_os("REGEXITY_OFFICIAL_CASE_INDEX").map_or(0, |value| {
        value
            .into_string()
            .expect("original case index must be Unicode")
            .parse()
            .expect("numeric original case index")
    });
    let cases = parsed
        .items
        .iter_mut()
        .find_map(|item| match item {
            syn::Item::Const(item) if item.ident == if reduced { "FIXTURES" } else { "CASES" } => {
                Some(item)
            }
            _ => None,
        })
        .expect("original case registry");
    let syn::Expr::Reference(reference) = &*cases.expr else {
        panic!("original registry must be an array reference");
    };
    let syn::Expr::Array(array) = &*reference.expr else {
        panic!("original registry must be an array reference");
    };
    let selected = array
        .elems
        .get(if reduced {
            index / 4
        } else if bounded {
            index / 12
        } else {
            index
        })
        .expect("original case index exists");
    assert!(!reduced || index < 12, "original operation index exists");
    assert!(!bounded || index < 84, "original bounded CPS case exists");
    let selected_tokens = selected.to_token_stream().to_string();
    cases.expr = syn::parse_quote!(&[#selected]);
    let mut declarations = Vec::new();
    let mut main = None;
    for item in parsed.items {
        match &item {
            syn::Item::Fn(function) if function.sig.ident == "main" => {
                assert!(main.replace(function.clone()).is_none());
            }
            syn::Item::Use(import)
                if import
                    .to_token_stream()
                    .to_string()
                    .contains("regexity_macros_impl") => {}
            syn::Item::Macro(item)
                if item.mac.path.is_ident("regex")
                    || item.mac.path.is_ident("define_case")
                    || bounded && item.mac.path.is_ident("case") =>
            {
                let matcher = item
                    .mac
                    .tokens
                    .clone()
                    .into_iter()
                    .next()
                    .expect("original matcher identifier")
                    .to_string();
                if selected_tokens
                    .split(|character: char| !character.is_alphanumeric() && character != '_')
                    .any(|word| word == matcher)
                {
                    declarations.push(syn::Item::Macro(item.clone()));
                }
            }
            _ => declarations.push(item),
        }
    }
    let statements = main.expect("original main").block.stmts;
    if reduced {
        write_reduced(&declarations, &statements, &source, target, index);
        return;
    }
    if bounded {
        write_bounded(&declarations, &statements, &source, target, index);
        return;
    }
    let start = statements
        .iter()
        .position(|statement| local_name(statement).is_some_and(|name| name == selector))
        .expect("original CLI selector");
    let reduction = statements
        .iter()
        .position(|statement| local_name(statement).is_some_and(|name| name == "got"))
        .expect("original native reduction");
    // Only the CLI's --empty subtraction branch is excluded from native setup.
    let empty = &statements[reduction - 1];
    assert!(
        empty.to_token_stream().to_string().contains("\"--empty\""),
        "original subtraction branch changed"
    );
    let setup = &statements[start..reduction - 1];
    let reduction = &statements[reduction];
    let syn::Stmt::Local(local) = reduction else {
        unreachable!("named reduction is a local");
    };
    assert!(
        matches!(
            local.init.as_ref().map(|init| &*init.expr),
            Some(syn::Expr::Match(_))
        ),
        "original engine reduction changed"
    );
    let (fields, names, reference_type) = if backend {
        (
            quote!(text: &'static str,),
            quote!(text,),
            quote!(regex::Regex),
        )
    } else {
        (
            quote!(hay: &'static [u8],),
            quote!(hay,),
            quote!(regex::bytes::Regex),
        )
    };
    let generated = quote! {
        #(#declarations)*

        pub struct Input {
            case: &'static Case,
            #fields
            reference: #reference_type,
            engine: &'static String,
        }

        fn prepare(args: &'static [String]) -> Input {
            #(#setup)*
            Input { case, #names reference, engine }
        }

        #[inline(never)]
        pub fn run(input: Input) -> usize {
            let Input { case, #names reference, engine } = input;
            #reduction
            got
        }
    };
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("build output"));
    fs::write(output.join("original.rs"), generated.to_string()).expect("write original AST");
    println!("cargo:rerun-if-changed={}", source.display());
    println!("cargo:rerun-if-env-changed=REGEXITY_OFFICIAL_CASE_INDEX");
    println!("cargo:rustc-env=REGEXITY_OFFICIAL_TARGET={target}");
    println!("cargo:rustc-env=REGEXITY_OFFICIAL_COMPILED_INDEX={index}");
}
