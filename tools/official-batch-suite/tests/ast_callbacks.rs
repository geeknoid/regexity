use quote::ToTokens;

#[allow(
    dead_code,
    reason = "exercise the production build adapter without invoking its entry point"
)]
#[path = "../build.rs"]
mod adapter;

#[test]
fn preserves_generated_facade_macros_and_exact_callback_bodies() {
    let source = r"
        use gungraun::prelude::*;
        use regexity::Regex as _;
        struct Member;
        ::regexity::impl_regex!(@ ltr_operations_count Member, implementation, str, true);
        fn setup() -> &'static Input { original_setup_and_warmup() }
        #[library_benchmark(setup = setup)]
        fn regexity(input: &'static Input) -> usize {
            black_box(Member.count(black_box(input.haystack)))
        }
        library_benchmark_group!(name = members, benchmarks = [regexity]);
        main!(library_benchmark_groups = members);
    ";
    let transformed = syn::parse_file(&adapter::original_items(source)).expect("oracle AST");
    let original = syn::parse_file(source).expect("native AST");
    let macro_paths: Vec<_> = transformed
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Macro(item) => Some(item.mac.path.to_token_stream().to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(macro_paths, [":: regexity :: impl_regex"]);
    for original_fn in original.items.iter().filter_map(|item| match item {
        syn::Item::Fn(function) => Some(function),
        _ => None,
    }) {
        let native_fn = transformed
            .items
            .iter()
            .find_map(|item| match item {
                syn::Item::Fn(function) if function.sig.ident == original_fn.sig.ident => {
                    Some(function)
                }
                _ => None,
            })
            .expect("every original function retained");
        assert_eq!(
            native_fn.block.to_token_stream().to_string(),
            original_fn.block.to_token_stream().to_string()
        );
        assert_eq!(
            native_fn.sig.to_token_stream().to_string(),
            original_fn.sig.to_token_stream().to_string()
        );
        assert!(native_fn.attrs.is_empty());
    }
}

#[test]
fn does_not_drop_other_original_function_pointer_or_content_macros() {
    let source = r"
        ::regexity::impl_regex!(@ ltr Full, implementation, str, true);
        define_function_pointer!(Member, count);
        fn callback(input: Input) -> usize {
            let function: fn(&str) -> usize = input.function;
            black_box(function(black_box(input.haystack)))
        }
        library_benchmark_group!(name = members, benchmarks = [callback]);
        main!(library_benchmark_groups = members);
    ";
    let transformed = adapter::original_items(source);
    assert!(transformed.contains(":: regexity :: impl_regex !"));
    assert!(transformed.contains("define_function_pointer !"));
    assert!(transformed.contains("fn callback (input : Input)"));
    assert!(!transformed.contains("library_benchmark_group !"));
    assert!(!transformed.contains("main !"));
}
