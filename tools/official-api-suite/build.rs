use quote::{ToTokens, quote};
use std::{env, fs, path::PathBuf};
use syn::parse::Parser;
use syn::visit::Visit;

#[derive(Default)]
struct CallbackInputs {
    inputs: Vec<syn::Expr>,
}

impl<'ast> Visit<'ast> for CallbackInputs {
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if ["is_match", "is_match_at", "find", "captures", "push"]
            .iter()
            .any(|name| call.method == name)
        {
            let input = call.args.first().expect("original operation input");
            let syn::Expr::Call(wrapper) = input else {
                panic!("unsupported original operation input: expected black_box");
            };
            assert!(
                matches!(&*wrapper.func, syn::Expr::Path(path) if path.path.is_ident("black_box")),
                "unsupported original operation input wrapper"
            );
            assert_eq!(wrapper.args.len(), 1);
            let input = wrapper.args[0].clone();
            assert!(
                matches!(&input, syn::Expr::Lit(literal) if matches!(literal.lit, syn::Lit::Str(_)))
                    || matches!(&input, syn::Expr::Path(path) if path.path.is_ident("HAYSTACK")),
                "unsupported original callback haystack"
            );
            self.inputs.push(input);
        }
        syn::visit::visit_expr_method_call(self, call);
    }
}

fn main() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let output = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output"));
    let target = env::var("API_SUITE_TARGET").expect("explicit API_SUITE_TARGET");
    let index: usize = env::var("API_SUITE_INDEX")
        .expect("explicit API_SUITE_INDEX")
        .parse()
        .expect("numeric API_SUITE_INDEX");
    let engine = env::var("API_SUITE_ENGINE").expect("explicit native engine");
    assert!(engine == "ours" || engine == "regex");
    println!("cargo:rustc-check-cfg=cfg(api_reference)");
    if engine == "regex" {
        println!("cargo:rustc-cfg=api_reference");
    }
    for key in ["API_SUITE_TARGET", "API_SUITE_INDEX", "API_SUITE_ENGINE"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
    let source = root
        .join("crates/regexity/benches")
        .join(format!("{target}.rs"));
    println!("cargo:rerun-if-changed={}", source.display());
    let text = fs::read_to_string(&source).expect("original benchmark source");
    let mut file = syn::parse_file(&text).expect("original Rust AST");
    file.attrs.clear();
    if target == "features" {
        assert!(index < 157);
        let helper = root.join("tools/features-warmed");
        let generate = root.join("tools/official-api-suite/generate.py");
        assert!(
            std::process::Command::new("python3")
                .arg(&generate)
                .arg(&output)
                .status()
                .expect("original metadata generator")
                .success()
        );
        let helper_source = helper.join("src/lib.rs");
        let mut adapter = syn::parse_file(
            &fs::read_to_string(&helper_source).expect("existing native feature adapter"),
        )
        .expect("feature adapter AST");
        adapter.attrs.clear();
        let cases = root.join("crates/regexity/benches/feature_cases.rs");
        let snapshots = helper.join("src/native_snapshots.rs");
        let parity = helper.join("src/parity.rs");
        let cases_path = cases.to_str().expect("UTF-8 source path");
        let snapshots_path = snapshots.to_str().expect("UTF-8 snapshot path");
        let parity_path = parity.to_str().expect("UTF-8 parity path");
        let reference_source = root.join("tools/official-api-suite/src/feature_reference.rs");
        let reference_path = reference_source.to_str().expect("UTF-8 reference path");
        let mut callbacks = Vec::new();
        for item in file.items {
            match item {
                syn::Item::Struct(mut item)
                    if item.ident == "FeatureInput" || item.ident == "SetFeatureInput" =>
                {
                    item.vis = syn::parse_quote!(pub);
                    callbacks.push(syn::Item::Struct(item));
                }
                syn::Item::Fn(mut item)
                    if [
                        "setup_feature",
                        "setup_set_feature",
                        "feature",
                        "set_feature",
                    ]
                    .iter()
                    .any(|name| item.sig.ident == name) =>
                {
                    item.attrs.clear();
                    item.vis = syn::parse_quote!(pub(super));
                    // Labels are CLI bookkeeping, not matcher setup.
                    if item.sig.ident.to_string().starts_with("setup_") {
                        item.block.stmts.retain(|statement| {
                            !statement
                                .to_token_stream()
                                .to_string()
                                .starts_with("record_instruction_label")
                        });
                    }
                    callbacks.push(syn::Item::Fn(item));
                }
                _ => {}
            }
        }
        assert_eq!(callbacks.len(), 6, "original feature callbacks changed");
        for item in &mut adapter.items {
            match item {
                syn::Item::Mod(module) if module.ident == "original" => {
                    *module = syn::parse_quote! {
                        #[allow(dead_code)]
                        mod original {
                            use std::hint::black_box;
                            include!(#cases_path);
                            include!(#snapshots_path);
                            #(#callbacks)*
                            pub(super) fn cold(index: usize) {
                                if index < FEATURES.len() {
                                    let _ = setup_feature(index);
                                } else {
                                    let _ = setup_set_feature(index - FEATURES.len());
                                }
                            }
                            pub(super) fn measured(index: usize) -> usize {
                                if index < FEATURES.len() {
                                    feature(FeatureInput { case: &FEATURES[index] })
                                } else {
                                    set_feature(SetFeatureInput {
                                        case: &SET_FEATURES[index - FEATURES.len()]
                                    })
                                }
                            }
                        }
                    };
                }
                syn::Item::Mod(module) if module.ident == "parity" => {
                    module.attrs.push(syn::parse_quote!(#[path = #parity_path]));
                }
                syn::Item::Impl(implementation) => {
                    for method in &mut implementation.items {
                        if let syn::ImplItem::Fn(method) = method {
                            if method.sig.ident == "prepare" {
                                method.block = syn::parse_quote!({
                                    assert!(index < METADATA.len());
                                    original::cold(index);
                                    Self {
                                        index,
                                        reference: compile_reference(index),
                                    }
                                });
                            } else if method.sig.ident == "baseline" {
                                method.block =
                                    syn::parse_quote!({ original::measured(self.index) });
                            } else if method.sig.ident == "reference" {
                                let body = &method.block;
                                method.block = syn::parse_quote!({
                                    if let Some(answer) = stream_reference(self) {
                                        return answer;
                                    }
                                    #body
                                });
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        let selected = syn::Index::from(index);
        let (native_input, native_setup, native_run) = if index < 151 {
            (
                quote!(original::FeatureInput),
                quote!(original::setup_feature(#index)),
                quote!(original::feature(input)),
            )
        } else {
            let set_index = index - 151;
            (
                quote!(original::SetFeatureInput),
                quote!(original::setup_set_feature(#set_index)),
                quote!(original::set_feature(input)),
            )
        };
        let code = quote! {
            #adapter
            include!(#reference_path);
            pub type NativeInput = #native_input;
            pub fn cold_native() -> NativeInput { #native_setup }
            pub fn run_native(input: NativeInput) -> usize { #native_run }
            pub fn cold() -> Input { Input::prepare(#selected) }
            pub fn run(input: &'static Input) -> usize {
                match #engine {
                    "ours" => input.baseline(),
                    "regex" => input.reference(),
                    _ => panic!("explicit engine required"),
                }
            }
            pub fn input_bytes() -> Vec<u8> {
                if #selected < FEATURES.len() {
                    FEATURES[#selected].corpus.bytes().to_vec()
                } else {
                    SET_FEATURES[#selected - FEATURES.len()].corpus.bytes().to_vec()
                }
            }
            pub fn check() -> serde_json::Value {
                let input = cold();
                if METADATA[#selected].1.contains("right_to_left")
                    && METADATA[#selected].2.is_empty()
                {
                    return rtl_certificate(&input);
                }
                let mut certificate = input.parity_certificate();
                certificate["scope"] = serde_json::json!("separate native original-operation parity");
                assert_ne!(certificate["reference_status"], "semantic-mismatch");
                assert_ne!(certificate["reference_status"], "compile-failure");
                let object = certificate.as_object_mut().expect("native certificate");
                object.remove("baseline_observable");
                object.remove("reference_observable");
                certificate["cold_constructor"]["reason"] = serde_json::json!(
                    "No runtime constructor timed; original cold search retains its lazy first execution"
                );
                certificate
            }
        };
        fs::write(output.join("original.rs"), code.to_string()).expect("generated feature adapter");
        for path in [
            generate,
            helper_source,
            cases,
            snapshots,
            parity,
            reference_source,
        ] {
            println!("cargo:rerun-if-changed={}", path.display());
        }
        return;
    }
    if target == "operation_attribution_gungraun" {
        let registry = file
            .items
            .iter()
            .find_map(|item| match item {
                syn::Item::Macro(item) if item.mac.path.is_ident("library_benchmark_group") => {
                    Some(item.mac.tokens.to_string())
                }
                _ => None,
            })
            .expect("original registered functions");
        let names = registry
            .split("benchmarks =")
            .nth(1)
            .expect("registry body")
            .split(',')
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .collect::<Vec<_>>();
        assert_eq!(names.len(), 63);
        let selected: syn::Ident = syn::parse_str(names[index]).expect("registered function name");
        let mut inputs = Vec::new();
        for item in &file.items {
            if let syn::Item::Macro(item) = item
                && [
                    "class_is_match_bench",
                    "replacement_case",
                    "split_case",
                    "splitn_case",
                ]
                .iter()
                .any(|name| item.mac.path.is_ident(name))
            {
                let arguments =
                    syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated
                        .parse2(item.mac.tokens.clone())
                        .expect("original benchmark macro arguments");
                if matches!(
                    arguments.first().expect("macro name"),
                    syn::Expr::Path(path) if path.path.get_ident() == Some(&selected)
                ) {
                    let input = arguments.iter().nth(2).expect("original macro haystack");
                    inputs.push(quote!(#input));
                }
            }
        }
        for item in &file.items {
            if let syn::Item::Fn(function) = item
                && function.sig.ident == selected
            {
                let mut callback = CallbackInputs::default();
                callback.visit_block(&function.block);
                if selected == "delegated_push_find" {
                    assert_eq!(callback.inputs.len(), 2, "original push chunk count");
                    let chunks = &callback.inputs;
                    inputs.push(quote!(concat!(#(#chunks),*)));
                } else {
                    assert_eq!(callback.inputs.len(), 1, "unique original callback input");
                    let input = &callback.inputs[0];
                    inputs.push(quote!(#input));
                }
            }
        }
        assert_eq!(inputs.len(), 1, "unique selected callback haystack required");
        let haystack = &inputs[0];
        file.items.retain(|item| match item {
            syn::Item::Use(item) => !item.to_token_stream().to_string().contains("gungraun"),
            syn::Item::Macro(item) => !["include", "library_benchmark_group", "main"]
                .iter()
                .any(|name| item.mac.path.is_ident(name)),
            _ => true,
        });
        for item in &mut file.items {
            match item {
                syn::Item::Fn(function) => function.attrs.clear(),
                syn::Item::Macro(item) if item.mac.path.is_ident("macro_rules") => {
                    let body = item
                        .mac
                        .tokens
                        .to_string()
                        .replace("# [library_benchmark]", "");
                    item.mac.tokens = body
                        .parse()
                        .expect("original macro without harness attribute");
                }
                _ => {}
            }
        }
        let mut oracle = file.clone();
        for item in &mut oracle.items {
            match item {
                syn::Item::Macro(declaration) if declaration.mac.path.is_ident("regex") => {
                    let arguments =
                        syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated
                            .parse2(declaration.mac.tokens.clone())
                            .expect("original matcher arguments");
                    let matcher = &arguments[0];
                    let pattern = &arguments[1];
                    *item = syn::parse_quote! {
                        static #matcher: std::sync::LazyLock<regex::Regex> =
                            std::sync::LazyLock::new(|| regex::Regex::new(#pattern)
                                .expect("same-operation native regex oracle"));
                    };
                }
                syn::Item::Fn(function) if function.sig.ident == "delegated_push_find" => {
                    function.block = syn::parse_quote!({
                        (0..OUTPUT_ITERATIONS)
                            .map(|_| {
                                SinglePush
                                    .find_iter(concat!("xxxxabxxxx", "xxxxabxxxx"))
                                    .count()
                            })
                            .sum()
                    });
                }
                _ => {}
            }
        }
        let code = quote! {
            #file
            #[allow(non_upper_case_globals)]
            mod independent_oracle {
                #oracle
                pub(super) fn run() -> usize { #selected() }
            }
            pub fn run() -> usize { #selected() }
            pub fn input_bytes() -> Vec<u8> {
                (#haystack).as_bytes().to_vec()
            }
            pub fn check() -> serde_json::Value {
                let answer = run();
                let expected = independent_oracle::run();
                assert_eq!(answer, expected, "source operation native parity");
                serde_json::json!({
                    "answer": answer, "reference_answer": expected,
                    "reference_status": "parity-oracle-only-missing-original-reference-arm"
                })
            }
        };
        fs::write(output.join("original.rs"), code.to_string()).expect("original operation AST");
        return;
    }
    assert!(target == "pike_attribution" || target == "cps_bound_attribution");
    let mut original_main = None;
    let mut original_tests = Vec::new();
    file.items.retain(|item| {
        if let syn::Item::Fn(function) = item
            && function.sig.ident == "main"
        {
            original_main = Some(function.clone());
            return false;
        }
        if let syn::Item::Mod(module) = item
            && module.ident == "tests"
        {
            original_tests.push(item.clone());
            return false;
        }
        true
    });
    let original_main = original_main.expect("original CLI");
    let name = |statement: &syn::Stmt, expected: &str| {
        let syn::Stmt::Local(local) = statement else {
            return false;
        };
        let pattern = match &local.pat {
            syn::Pat::Type(pattern) => &*pattern.pat,
            pattern => pattern,
        };
        matches!(pattern, syn::Pat::Ident(pattern) if pattern.ident == expected)
    };
    let statements = &original_main.block.stmts;
    let mut generated = quote!();
    if target == "cps_bound_attribution" {
        let got = statements
            .iter()
            .find(|statement| name(statement, "got"))
            .expect("original single operation");
        let case_index = index / 3;
        let len = [256usize, 4096, 65536][index % 3];
        generated.extend(quote! {
            pub struct Input { case: &'static Case, haystack: &'static String }
            pub fn cold() -> Input {
                let case = &CASES[#case_index];
                let haystack = Box::leak(Box::new((case.input)(#len)));
                Input { case, haystack }
            }
            #[allow(clippy::needless_borrow,
                reason = "retain original CLI expression while input storage stays in setup")]
            pub fn run(input: Input) -> usize {
                let Input { case, haystack } = input;
                #got
                assert_eq!(got, 0, "{} unexpectedly matched", case.name);
                got
            }
            pub fn input_bytes() -> Vec<u8> { cold().haystack.as_bytes().to_vec() }
            pub fn prepared_bytes(input: &Input) -> &[u8] { input.haystack.as_bytes() }
            pub fn check() -> serde_json::Value {
                let input = cold();
                assert_eq!(facts(input.case).backends.chosen, input.case.expected_backend);
                let reference = regex::Regex::new(input.case.pattern).expect("native oracle");
                let expected = if input.case.name == "nullable-choice-paths" {
                    reference.captures(input.haystack).map_or(0, |captures| {
                        captures.iter().flatten().map(|m| m.start() + m.end() + 1).sum()
                    })
                } else { usize::from(reference.is_match(input.haystack)) };
                let answer = run(input);
                assert_eq!(answer, expected);
                serde_json::json!({"answer": answer, "reference_answer": expected,
                    "reference_status": "parity-oracle-only-missing-original-reference-arm"})
            }
        });
    } else if index < 22 {
        let reduction = statements
            .iter()
            .find(|statement| name(statement, "matches"))
            .expect("original fixed-engine reduction");
        generated.extend(quote! {
            pub struct Input {
                case: &'static Case, engine: String, regex: regex::Regex
            }
            pub fn cold() -> Input {
                let case = &CASES[#index];
                let regex = reference(case.pattern);
                let engine = std::env::var("API_SUITE_ENGINE").expect("explicit engine");
                Input { case, engine, regex }
            }
            pub fn run(input: Input) -> usize {
                let Input { case, engine, regex } = input;
                #reduction
                matches
            }
            pub fn input_bytes() -> Vec<u8> { CASES[#index].haystack.as_bytes().to_vec() }
            pub fn prepared_bytes(input: &Input) -> &[u8] { input.case.haystack.as_bytes() }
            pub fn check() -> serde_json::Value {
                let mut input = cold();
                input.engine = "ours".into();
                let actual = run(input);
                let mut input = cold();
                input.engine = "regex".into();
                let expected = run(input);
                assert_eq!(actual, expected);
                serde_json::json!({"answer": actual, "reference_answer": expected,
                    "reference_status": "parity"})
            }
        });
    } else {
        // The Python registry carries the recipe union in original campaign order.
        let selector = env::var("API_SUITE_SELECTOR").expect("original geometric selector");
        println!("cargo:rerun-if-env-changed=API_SUITE_SELECTOR");
        let parts = selector.split('/').collect::<Vec<_>>();
        assert_eq!(parts.len(), 3);
        let (case_name, regime) = (parts[0], parts[1]);
        let len: usize = parts[2].parse().expect("recipe bytes");
        generated.extend(quote! {
            pub struct Input { case: &'static GeometricCase, haystack: &'static String }
            pub fn cold() -> Input {
                let case = find_geometric_case(#case_name);
                let haystack = Box::leak(Box::new(geometric_haystack(case, #regime, #len)));
                Input { case, haystack }
            }
            pub fn run(input: Input) -> usize {
                let Input { case, haystack } = input;
                pike_measure_boundary(case, haystack, false)
            }
            pub fn input_bytes() -> Vec<u8> { cold().haystack.as_bytes().to_vec() }
            pub fn prepared_bytes(input: &Input) -> &[u8] { input.haystack.as_bytes() }
            pub fn check() -> serde_json::Value {
                let input = cold();
                let form = emitted_form(input.case.pattern,
                    input.case.expected_form.contains("tagged")).0;
                assert_eq!(form, input.case.expected_form);
                let regex = reference(input.case.pattern);
                let expected = if input.case.expected_form.contains("tagged") {
                    reference_checksum(&regex, input.haystack)
                } else { usize::from(regex.is_match(input.haystack)) };
                let answer = run(input);
                assert_eq!(answer, expected);
                serde_json::json!({"answer": answer, "reference_answer": expected,
                    "reference_status": "parity-oracle-only-missing-original-reference-arm"})
            }
        });
    }
    fs::write(
        output.join("original.rs"),
        quote!(#file #generated #(#original_tests)*).to_string(),
    )
    .expect("write original native reduction");
}
