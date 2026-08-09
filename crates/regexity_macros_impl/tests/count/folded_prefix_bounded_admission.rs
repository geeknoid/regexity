#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "compiler integration test"
)]

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{RegexBuilder, dialect::Dialect};

const PATTERN: &str = r"(?i)Sherlock|Holmes|Watson|Irene|Adler|John|Baker";

fn body(stream: TokenStream, keyword: &str, name: &str) -> TokenStream {
    let tokens = stream.into_iter().collect::<Vec<_>>();
    let position = tokens
        .windows(2)
        .position(|pair| {
            matches!(&pair[0], TokenTree::Ident(id) if id == keyword)
                && matches!(&pair[1], TokenTree::Ident(id) if id == name)
        })
        .expect("test fixture must compile or produce the expected match");
    tokens[position + 2..]
        .iter()
        .find_map(|token| match token {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                Some(group.stream())
            }
            _ => None,
        })
        .expect("test fixture must compile or produce the expected match")
}

#[test]
fn selected_public_span_body_really_calls_folded_prefix_helper() {
    let tokens = RegexBuilder::new("BoundedRoute", PATTERN)
        .dialect(Dialect::Rust)
        .build()
        .expect("test fixture must compile or produce the expected match");
    let module = body(tokens, "mod", "__regexity_boundedroute");
    let selected = body(module, "fn", "run_span_from");
    assert!(
        selected.to_string().contains(":: find_folded_prefix"),
        "selected public span body: {selected}"
    );
    assert!(selected.to_string().contains("FoldedPrefixSearcher :: new"));
    assert!(selected.to_string().contains("\"ba\""));
}

#[test]
fn byte_mode_declines_unicode_scalar_prefix_confirmation() {
    let bytes = RegexBuilder::new("ByteRoute", PATTERN)
        .dialect(Dialect::Rust)
        .bytes(true)
        .build()
        .expect("test fixture must compile or produce the expected match");
    assert!(
        !bytes.to_string().contains("find_folded_prefix"),
        "byte mode must not select Unicode scalar-prefix confirmation"
    );
}
