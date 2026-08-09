//! Public-bound admission for canonical nonempty character-class loops.
#![allow(clippy::panic, reason = "missing public bindings must fail the proof")]

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::RegexBuilder;
use regexity_macros_impl::dialect::Dialect;

fn compact(tokens: &TokenStream) -> String {
    tokens.to_string().split_whitespace().collect()
}

fn function(tokens: &TokenStream, name: &str) -> Option<TokenStream> {
    let items: Vec<_> = tokens.clone().into_iter().collect();
    for (index, pair) in items.windows(2).enumerate() {
        if pair[0].to_string() == "fn" && pair[1].to_string() == name {
            return items[index + 2..].iter().find_map(|item| match item {
                TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
                    Some(body.stream())
                }
                _ => None,
            });
        }
    }
    None
}

fn public_module(tokens: &TokenStream) -> (String, TokenStream) {
    let items: Vec<_> = tokens.clone().into_iter().collect();
    for triple in items.windows(3) {
        if triple[0].to_string() == "impl_regex"
            && triple[1].to_string() == "!"
            && let TokenTree::Group(arguments) = &triple[2]
        {
            let args: Vec<_> = arguments.stream().into_iter().collect();
            if args
                .get(2)
                .is_some_and(|ty| ty.to_string() == "GeneralClassProof")
            {
                let name = args[4].to_string();
                for declaration in items.windows(3) {
                    if declaration[0].to_string() == "mod"
                        && declaration[1].to_string() == name
                        && let TokenTree::Group(body) = &declaration[2]
                    {
                        return (args[1].to_string(), body.stream());
                    }
                }
            }
        }
    }
    panic!("missing public GeneralClassProof binding");
}

fn emitted(builder: &RegexBuilder) -> (String, TokenStream) {
    public_module(&builder.build().expect("heldout expression compiles"))
}

fn is_general_class_module(module: &TokenStream) -> bool {
    function(module, "run_is_match")
        .is_some_and(|body| compact(&body).contains("::contains_class_run(bytes,from,"))
        && function(module, "run_span_from")
            .is_some_and(|body| compact(&body).contains("::find_class_run(bytes,from,"))
}

#[test]
fn default_constructor_binds_canonical_loops_to_real_class_operations() {
    for pattern in [
        r"\w+",
        r"\s+",
        r"\d+",
        r"[^\w\s]+",
        r"[\p{L}\p{M}]+",
        r"(?i:[ks])+",
        r"(?:\w){1,}",
        r"(?:(?:[\p{L}\p{M}]))+",
    ] {
        let (binding, module) =
            emitted(&RegexBuilder::new("GeneralClassProof", pattern).dialect(Dialect::Rust));
        assert_eq!(binding, "ltr_operations_count", "{pattern}");
        assert!(
            is_general_class_module(&module),
            "{pattern}: {}",
            compact(&module)
        );
        let count = compact(&function(&module, "count").expect("bound Count entry"));
        assert!(
            count.contains("::count_class_runs(bytes,"),
            "{pattern}: {count}"
        );
        let count_body = function(&module, "count").expect("bound Count entry");
        let items: Vec<_> = count_body.into_iter().collect();
        let arguments = items
            .windows(2)
            .find_map(|pair| {
                if pair[0].to_string() == "count_class_runs"
                    && let TokenTree::Group(arguments) = &pair[1]
                {
                    Some(arguments.stream().into_iter().collect::<Vec<_>>())
                } else {
                    None
                }
            })
            .expect("Count invokes the shared run counter");
        // The first mask lists the bytes to skip and the tail mask lists the
        // members, so a canonical loop shows in its two character tests.
        let tests: Vec<String> = arguments
            .iter()
            .map(ToString::to_string)
            .filter(|argument| argument.starts_with("(| character |"))
            .collect();
        assert_eq!(tests.len(), 2, "{pattern}: {arguments:?}");
        assert_eq!(
            tests[0], tests[1],
            "{pattern}: canonical loops require identical first and tail classes"
        );
        let captures =
            compact(&function(&module, "run_captures_from").expect("bound Captures entry"));
        assert_eq!(captures, "run_find_from(bytes,from)", "{pattern}");
        let find = compact(&function(&module, "run_find_from").expect("bound Find entry"));
        assert!(
            find.starts_with("run_span_from(bytes,from).map("),
            "{pattern}: {find}"
        );
        assert!(compact(&module).contains("pubconstNGROUPS:usize=1;"));
    }
}

#[test]
fn pcre_atomic_single_class_loop_is_eligible_without_rust_atomic_oracle() {
    let (binding, module) =
        emitted(&RegexBuilder::new("GeneralClassProof", r"[\p{L}\p{M}]++").dialect(Dialect::Pcre));
    assert_eq!(binding, "ltr_operations_count");
    assert!(is_general_class_module(&module));
}

#[test]
fn nullable_lazy_minimum_context_and_captures_do_not_publish_zero_group_shortcut() {
    for pattern in [
        r"\w*",
        r"\w?",
        r"\w+?",
        r"\w{2,}",
        r"\w{1,3}",
        r"(?m:^\w+)",
        r"\A\w+",
        r"\w+\z",
        r"\b\w+",
        r"\w+!",
        r"(?P<word>\w+)",
        r"((\w)+)",
        r"(?:\w?)+",
    ] {
        let (_, module) =
            emitted(&RegexBuilder::new("GeneralClassProof", pattern).dialect(Dialect::Rust));
        assert!(!is_general_class_module(&module), "{pattern}");
    }
}

#[test]
fn byte_and_reverse_configurations_keep_their_existing_routes() {
    for builder in [
        RegexBuilder::new("GeneralClassProof", r"\w+").bytes(true),
        RegexBuilder::new("GeneralClassProof", r"[\x00\x7f-\xff]+").bytes(true),
        RegexBuilder::new("GeneralClassProof", r"\w+")
            .dialect(Dialect::DotNet)
            .right_to_left(true),
        RegexBuilder::new("GeneralClassProof", r"\w+").heuristics(false),
    ] {
        let (_, module) = emitted(&builder);
        assert!(!is_general_class_module(&module), "{builder:?}");
    }
}

#[test]
fn unicode_disabled_retains_ascii_membership_in_the_bound_plan() {
    let builder = RegexBuilder::new("GeneralClassProof", r"\w+")
        .dialect(Dialect::Rust)
        .unicode(false);
    let (_, module) = emitted(&builder);
    let source = compact(&module);
    assert!(!source.contains("is_word_char("), "{source}");
    assert!(!source.contains("unicode_general_category"), "{source}");
}
