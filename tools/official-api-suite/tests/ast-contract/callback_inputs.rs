#![allow(dead_code, reason = "test the real build-script AST visitor without running its entry point")]

include!("../../build.rs");

#[cfg(test)]
mod contract {
    use super::*;

    fn extract(body: syn::Block) -> (Vec<syn::Expr>, String, String) {
        let before = body.to_token_stream().to_string();
        let mut visitor = CallbackInputs::default();
        visitor.visit_block(&body);
        let after = body.to_token_stream().to_string();
        (visitor.inputs, before, after)
    }

    #[test]
    fn original_handwritten_callbacks_keep_their_actual_literal_input() {
        let original = syn::parse_file(include_str!(
            "../../../../crates/regexity/benches/operation_attribution_gungraun.rs"
        ))
        .expect("original benchmark AST");
        for (name, expected) in [
            ("heldout_2_onepass_is_match", "ab"),
            ("heldout_2_selected_is_match", "ab"),
            ("dfa_1_is_match", "a"),
            ("onepass_1_is_match", "a"),
        ] {
            let function = original.items.iter().find_map(|item| match item {
                syn::Item::Fn(function) if function.sig.ident == name => Some(function),
                _ => None,
            }).expect("documented original callback");
            let (inputs, before, after) = extract((*function.block).clone());
            assert_eq!(before, after, "input inspection must not rewrite the callback");
            assert_eq!(inputs.len(), 1, "{name}");
            let syn::Expr::Lit(literal) = &inputs[0] else {
                panic!("{name} must certify its literal, not the default HAYSTACK");
            };
            let syn::Lit::Str(text) = &literal.lit else {
                panic!("expected original string literal");
            };
            assert_eq!(text.value(), expected, "{name}");
            assert_ne!(text.value(), "abcdefgh");
        }
    }

    #[test]
    fn named_haystack_is_preserved_without_modifying_callback_ast() {
        let (inputs, before, after) = extract(syn::parse_quote!({
            (0..ITERATIONS).map(|_| matcher.find(black_box(HAYSTACK))).count()
        }));
        assert_eq!(before, after);
        assert_eq!(inputs.len(), 1);
        assert_eq!(inputs[0].to_token_stream().to_string(), "HAYSTACK");
    }

    #[test]
    fn push_chunks_remain_ordered_original_literals() {
        let (inputs, before, after) = extract(syn::parse_quote!({
            state.push(black_box("first"));
            state.push(black_box("second"));
        }));
        assert_eq!(before, after);
        assert_eq!(
            inputs.iter().map(|input| input.to_token_stream().to_string()).collect::<Vec<_>>(),
            ["\"first\"", "\"second\""]
        );
    }

    #[test]
    #[should_panic(expected = "unsupported original callback haystack")]
    fn unknown_haystack_identifier_fails_closed() {
        extract(syn::parse_quote!({ matcher.find(black_box(OTHER_HAYSTACK)); }));
    }

    #[test]
    #[should_panic(expected = "unsupported original callback haystack")]
    fn computed_haystack_fails_closed() {
        extract(syn::parse_quote!({ matcher.find(black_box(make_input())); }));
    }

    #[test]
    #[should_panic(expected = "unsupported original operation input")]
    fn absent_black_box_wrapper_fails_closed() {
        extract(syn::parse_quote!({ matcher.find("ab"); }));
    }

    #[test]
    #[should_panic(expected = "unsupported original operation input wrapper")]
    fn substituted_input_wrapper_fails_closed() {
        extract(syn::parse_quote!({ matcher.find(other_wrapper("ab")); }));
    }
}
