//! Extract the Count body actually connected to the public runtime macro.

use proc_macro2::{Delimiter, TokenStream, TokenTree};

pub(crate) fn body(tokens: TokenStream, matcher: &str) -> String {
    let source = tokens.to_string();
    assert!(
        [
            "ltr_count",
            "ltr_memo",
            "ltr_prefilter_count",
            "ltr_span_memo",
            "ltr_operations_count",
            "ltr_span_operations",
        ]
        .iter()
        .any(|shape| source.contains(&format!("impl_regex ! (@ {shape} {matcher} ,"))),
        "public binding must call the selected module's Count function: {source}"
    );
    let top = tokens.into_iter().collect::<Vec<_>>();
    let module = top
        .windows(3)
        .find_map(|window| match window {
            [
                TokenTree::Ident(keyword),
                TokenTree::Ident(name),
                TokenTree::Group(body),
            ] if keyword == "mod"
                && body.delimiter() == Delimiter::Brace
                && source.contains(&format!("{matcher} , {name} ,")) =>
            {
                Some(body.stream())
            }
            _ => None,
        })
        .expect("module bound by the public impl_regex invocation");
    let items = module.into_iter().collect::<Vec<_>>();
    let index = items
        .windows(2)
        .position(|window| matches!(
            window,
            [TokenTree::Ident(keyword), TokenTree::Ident(name)] if keyword == "fn" && name == "count"
        ))
        .expect("bound Count function");
    items[index + 2..]
        .iter()
        .find_map(|token| match token {
            TokenTree::Group(body) if body.delimiter() == Delimiter::Brace => {
                Some(body.stream().to_string())
            }
            _ => None,
        })
        .expect("bound Count function body")
}
