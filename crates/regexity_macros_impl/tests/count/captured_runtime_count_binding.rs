//! Verify natural public Count bindings, not just portfolio strategy labels.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{RegexBuilder, dialect::Dialect};

fn ident(token: &TokenTree, expected: &str) -> bool {
    matches!(token, TokenTree::Ident(name) if name == expected)
}

fn item_body(tokens: &TokenStream, kind: &str, name: &str) -> TokenStream {
    let tokens: Vec<_> = tokens.clone().into_iter().collect();
    let start = tokens
        .windows(2)
        .position(|pair| ident(&pair[0], kind) && ident(&pair[1], name))
        .expect("named item exists at this lexical scope");
    tokens[start + 2..]
        .iter()
        .find_map(|token| match token {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                Some(group.stream())
            }
            _ => None,
        })
        .expect("named item has a body")
}

#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn bound_count(pattern: &str, bytes: bool) -> String {
    let generated = RegexBuilder::new("FrozenBinding", pattern)
        .dialect(Dialect::Rust)
        .bytes(bytes)
        .build()
        .expect("natural fixture compiles");
    let top: Vec<_> = generated.clone().into_iter().collect();
    let invocation = top
        .windows(3)
        .find_map(|tokens| match &tokens[2] {
            TokenTree::Group(group) if ident(&tokens[0], "impl_regex") => Some(group.stream()),
            _ => None,
        })
        .expect("public Regex implementation macro is emitted");
    let args: Vec<_> = invocation.into_iter().collect();
    let TokenTree::Ident(arm) = &args[1] else {
        panic!("implementation macro has a named arm")
    };
    assert!(
        arm.to_string().ends_with("_count")
            || matches!(
                arm.to_string().as_str(),
                "ltr_memo" | "ltr_span_memo" | "ltr_span_operations"
            ),
        "public Count must call the module count function: {arm}"
    );
    let TokenTree::Ident(module) = &args[4] else {
        panic!("implementation macro has a module argument")
    };
    let module = item_body(&generated, "mod", &module.to_string());
    item_body(&module, "fn", "count").to_string()
}

#[test]
fn captured_utf8_byte_count_binds_raw_byte_constructor_once() {
    let body = bound_count("(\u{e9}x|\u{e8}|x\u{e9}|\u{1f642}!)", true);
    assert!(body.contains("AhoLiteralSet :: new_bytes"), "{body}");
    assert!(
        body.contains("COUNT_LITERALS") && body.contains(". count (bytes)"),
        "{body}"
    );
    assert!(body.contains(r#"b"\xC3\xA9x""#), "{body}");
    assert!(!body.contains(r"\xC3\x83\xC2\xA9"), "{body}");
}

#[test]
fn captured_raw_latin1_count_does_not_utf8_encode_ast_byte_characters() {
    let body = bound_count(r"(?-u:(\xE9x|\xFF|\x80z))", true);
    assert!(body.contains("AhoLiteralSet :: new_bytes"), "{body}");
    assert!(body.contains(r#"b"\xE9x""#), "{body}");
    assert!(!body.contains(r"\xC3\xA9"), "{body}");
}

#[test]
fn captured_few_literal_count_binds_reusable_literal_set() {
    let body = bound_count("(UVWXYZ|bc|def)", false);
    assert!(body.contains("LiteralSet :: new"), "{body}");
    assert!(
        body.contains("false") && body.contains(". count (bytes)"),
        "{body}"
    );
}

#[test]
fn captured_equal_prefix_and_punctuation_count_bind_casefolded_runtime() {
    for pattern in [r"(?i:(alpha!|alpha\?|alpha#))", r"(?i:(a!x|b!y|c!z))"] {
        let body = bound_count(pattern, false);
        assert!(body.contains("LiteralSet :: new"), "{pattern}: {body}");
        assert!(
            body.contains("true") && body.contains(". count (bytes)"),
            "{pattern}: {body}"
        );
    }
}
