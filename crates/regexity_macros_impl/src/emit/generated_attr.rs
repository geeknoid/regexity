use proc_macro2::TokenStream;
use quote::quote;

/// The lint suppression every generated item carries.
///
/// Generated code lands in a consumer crate whose lint configuration we do not
/// control and cannot predict. A matcher is a machine-written state machine —
/// redundant casts, `pub` items inside a private module, and boolean expressions
/// that a human would simplify are all natural products of code generation, and
/// none of them are actionable by the person who wrote `regex!(…)`. So the
/// generated code is made inert under every lint we can name rather than
/// idiomatic under the ones we happen to run here.
///
/// `clippy::all` alone is not enough, which is what made this necessary: it
/// covers neither the rustc lints (`unreachable_pub`, `trivial_numeric_casts`,
/// `missing_docs`) nor clippy's `pedantic`, `nursery`, and `restriction` groups.
/// A downstream crate enabling any of those saw thousands of warnings from code
/// it did not write.
///
/// `warnings` is deliberately a group rather than a list of lint names. It picks
/// up lints that do not exist yet, it is shorter than the enumeration it
/// replaced — generated matchers shrank by 2–3% — and at item level it still
/// takes precedence over a crate-level `deny`, since the closer attribute wins.
pub(crate) fn generated_code_attr() -> TokenStream {
    quote! {
        #[allow(warnings, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]
    }
}

/// The derives the generated matcher type gets by default, minus any the caller
/// already asked for.
///
/// The generated type is public whenever the caller says so, and every public
/// type should implement `Debug` (C-DEBUG). Without one, a downstream crate that
/// denies `missing_debug_implementations` saw a `pub struct` it did not write
/// trip the lint — the `#[allow(warnings, …)]` above sits on the sibling module,
/// not on the type — and `Window` had to hand-write its own `Debug` because the
/// matcher it holds had none.
///
/// The derive is skipped when `attributes` already derives `Debug`, because
/// forwarding derives onto the generated type is the crate's documented
/// mechanism (`regex!(#[derive(Clone, Copy)] pub Digits, …)`), and emitting a
/// second `Debug` under it would be `E0119` on code that compiles today.
///
/// Only `Debug` is added. `Clone` and `Copy` on a zero-sized type are free to
/// derive and were considered, but nothing in the crate needs them, the
/// documented forwarding example already demonstrates exactly how to get them,
/// and every derive is emitted once per matcher into pools that hold thousands.
pub(crate) fn default_derives(attributes: &TokenStream) -> TokenStream {
    if derives_debug(attributes) {
        TokenStream::new()
    } else {
        quote! { #[derive(Debug)] }
    }
}

/// The doc comment the generated matcher type gets by default, minus one the
/// caller already wrote.
///
/// Same reasoning as [`default_derives`], and found the same way: the
/// `#[allow(warnings, …)]` sits on the sibling module, not on the type, so a
/// consumer crate that denies `missing_docs` — as this workspace does — saw a
/// `pub struct` it did not write trip the lint. The committed `build.rs` example
/// crate is what surfaced it; every test before that either lived in a crate
/// with the lint off or never named the generated type at all.
///
/// A real sentence rather than an `#[allow]`, because the type *is* public API
/// in the consumer's crate and lands on their docs.rs page, where "a matcher for
/// `[A-Za-z_]\w*`" is the one thing a reader wants to know. The pattern goes in a
/// code span unless it contains a backtick, in which case it is written plainly:
/// balancing fences around arbitrary user input is not worth a malformed doc.
///
/// Skipped when the caller supplied any `#[doc]` — which `///` desugars to —
/// since two doc attributes would concatenate into something neither party
/// wrote.
pub(crate) fn default_doc(attributes: &TokenStream, description: &str) -> TokenStream {
    if has_doc(attributes) {
        return TokenStream::new();
    }
    quote! { #[doc = #description] }
}

/// Describes a matcher for one pattern.
///
/// Truncated at [`DOC_PATTERN_LIMIT`], because this string is emitted once per
/// matcher into pools that hold thousands and a pattern has no length bound: a
/// generated alternation of a hundred keywords would otherwise pay for itself
/// twice, once as the matcher and once as its own doc comment. Measured on the
/// `codegen_size` corpus, the untruncated form cost `alt-16` 169 bytes (+12.5%)
/// against about +70 for every other case; truncating to 48 characters and
/// keeping the prose to one word brings that to +94 (+6.9%) and leaves only two
/// of the twelve cases moving by more than 2%. `Regex::as_str` still returns the
/// pattern in full.
pub(crate) fn describe_pattern(pattern: &str) -> String {
    // An empty code span is *itself* a doc-lint failure (`clippy::doc_markdown`
    // reads ``` `` ``` as an unbalanced backtick), and this attribute sits on the
    // matcher type, outside the `#[allow(warnings, …)]` that covers the module.
    // Generated docs therefore have to be lint-clean in a consumer's crate.
    if pattern.is_empty() {
        return "Matches the empty pattern.".to_string();
    }

    let (shown, elided) = match pattern.char_indices().nth(DOC_PATTERN_LIMIT) {
        Some((end, _)) => (&pattern[..end], "…"),
        None => (pattern, ""),
    };

    // A backtick in the pattern would close the code span early. Balancing
    // fences around arbitrary user input is not worth a malformed doc page, so
    // the span is simply dropped.
    if shown.contains('`') {
        format!("Matches {shown}{elided}")
    } else {
        format!("Matches `{shown}{elided}`.")
    }
}

/// How much of a pattern a generated doc comment shows.
const DOC_PATTERN_LIMIT: usize = 48;

/// Describes a matcher for a set of patterns.
pub(crate) fn describe_set(count: usize) -> String {
    format!("Matches any of {count} patterns.")
}

/// Whether `attributes` contains a `#[doc = …]`, which is what `///` becomes.
fn has_doc(attributes: &TokenStream) -> bool {
    use proc_macro2::{Delimiter, TokenTree};

    let mut tokens = attributes.clone().into_iter().peekable();
    while let Some(tt) = tokens.next() {
        let TokenTree::Punct(p) = &tt else { continue };
        if p.as_char() != '#' {
            continue;
        }
        let Some(TokenTree::Group(outer)) = tokens.peek() else {
            continue;
        };
        if outer.delimiter() == Delimiter::Bracket
            && matches!(outer.stream().into_iter().next(), Some(TokenTree::Ident(i)) if i == "doc")
        {
            return true;
        }
    }
    false
}

/// Whether `attributes` contains a `#[derive(…)]` naming `Debug`.
///
/// The attributes arrive as an opaque token stream — the `codegen` front-end
/// takes them from a `build.rs` caller, not from a parsed item — so this reads
/// the tokens rather than a `syn::Attribute`. It looks for the shape
/// `# [ derive ( … Debug … ) ]` and nothing else: `derive` written through an
/// alias or a macro is not recognised, which fails towards emitting the derive
/// and being told so at compile time, rather than silently omitting it.
fn derives_debug(attributes: &TokenStream) -> bool {
    use proc_macro2::{Delimiter, TokenTree};

    let mut tokens = attributes.clone().into_iter().peekable();
    while let Some(tt) = tokens.next() {
        let TokenTree::Punct(p) = &tt else { continue };
        if p.as_char() != '#' {
            continue;
        }
        let Some(TokenTree::Group(outer)) = tokens.peek() else {
            continue;
        };
        if outer.delimiter() != Delimiter::Bracket {
            continue;
        }
        let mut inner = outer.stream().into_iter();
        let Some(TokenTree::Ident(name)) = inner.next() else {
            continue;
        };
        if name != "derive" {
            continue;
        }
        if let Some(TokenTree::Group(list)) = inner.next()
            && list
                .stream()
                .into_iter()
                .any(|t| matches!(&t, TokenTree::Ident(i) if i == "Debug"))
        {
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream;
    use quote::quote;

    use super::{default_derives, default_doc, describe_pattern, describe_set};

    #[test]
    fn a_matcher_with_no_forwarded_attributes_gets_debug() {
        assert_eq!(
            default_derives(&quote! {}).to_string(),
            quote! { #[derive(Debug)] }.to_string()
        );
    }

    #[test]
    fn a_forwarded_debug_derive_suppresses_the_default_one() {
        assert!(default_derives(&quote! { #[derive(Debug)] }).is_empty());
        assert!(default_derives(&quote! { #[derive(Clone, Debug, Copy)] }).is_empty());
        assert!(
            default_derives(&quote! { #[doc = "x"] #[derive(Clone, Debug)] }).is_empty(),
            "the derive need not be the first attribute"
        );
    }

    #[test]
    fn an_unrelated_forwarded_attribute_still_gets_debug() {
        for attrs in [
            quote! { #[derive(Clone, Copy)] },
            quote! { #[doc = "a matcher"] },
            quote! { #[cfg(test)] },
            // `Debug` naming something other than a derived trait must not be
            // mistaken for one, or the matcher silently loses its `Debug`.
            quote! { #[doc = "Debug"] },
            quote! { #[allow(Debug)] },
        ] {
            assert!(
                !default_derives(&attrs).is_empty(),
                "expected a Debug derive alongside {attrs}"
            );
        }
    }

    #[test]
    fn a_matcher_with_no_doc_gets_one_naming_its_pattern() {
        assert_eq!(
            default_doc(&quote! {}, &describe_pattern(r"[a-z]+")).to_string(),
            quote! { #[doc = "Matches `[a-z]+`."] }.to_string()
        );
    }

    /// Two doc attributes concatenate, so a caller who wrote one must not get a
    /// second. `///` desugars to `#[doc = …]`, which is the form this sees.
    #[test]
    fn a_caller_supplied_doc_suppresses_the_default() {
        assert!(default_doc(&quote! { #[doc = "mine"] }, "theirs").is_empty());
        assert!(
            !default_doc(&quote! { #[derive(Clone)] }, "theirs").is_empty(),
            "an unrelated attribute must not count as a doc"
        );
    }

    /// An empty code span reads as an unbalanced backtick to `clippy::doc_markdown`,
    /// and this attribute sits outside the generated `#[allow(warnings, …)]`, so
    /// the empty pattern needs prose instead. Two of the fuzz corpus's compiled
    /// patterns are empty, which is how this was found.
    #[test]
    fn the_empty_pattern_is_described_without_a_code_span() {
        assert_eq!(describe_pattern(""), "Matches the empty pattern.");
    }

    #[test]
    fn a_long_pattern_is_elided() {
        let long = "a".repeat(100);
        let doc = describe_pattern(&long);
        assert!(doc.ends_with("\u{2026}`."), "{doc}");
        assert!(
            doc.len() < 80,
            "the doc is emitted once per matcher into pools of thousands: {doc}"
        );

        // The boundary itself: 48 characters is shown whole, 49 is elided.
        assert!(!describe_pattern(&"b".repeat(48)).contains('\u{2026}'));
        assert!(describe_pattern(&"b".repeat(49)).contains('\u{2026}'));
    }

    /// Elision must not split a character. A pattern of multi-byte characters
    /// would panic on a byte-indexed slice.
    #[test]
    fn elision_respects_character_boundaries() {
        let doc = describe_pattern(&"\u{e9}".repeat(60));
        assert_eq!(doc.matches('\u{e9}').count(), 48);
    }

    /// A backtick in the pattern would close the span early, so the span is
    /// dropped rather than balanced.
    #[test]
    fn a_pattern_containing_a_backtick_gets_no_code_span() {
        assert_eq!(describe_pattern("a`b"), "Matches a`b");
    }

    #[test]
    fn a_set_is_described_by_its_size() {
        assert_eq!(describe_set(3), "Matches any of 3 patterns.");
    }

    /// Token shapes that are not attributes at all.
    ///
    /// The attributes arrive as an opaque `TokenStream` from a `build.rs`
    /// caller rather than as parsed `syn::Attribute`s, so both scanners walk raw
    /// tokens and step over anything that does not have the exact shape they are
    /// looking for. Each case below is a different point at which the walk gives
    /// up, and the consequence of skipping one is the same both ways round: a
    /// stream mistaken for a `derive` costs the matcher its `Debug`, and a
    /// stream mistaken for a `doc` costs it its documentation -- and in the
    /// other direction, a scanner that stopped rather than continued would miss
    /// a real attribute sitting after the malformed one.
    ///
    /// Written with `parse` rather than `quote!`, which reads `#` as its own
    /// interpolation sigil and cannot produce these shapes.
    #[test]
    fn token_streams_that_are_not_attributes_are_stepped_over() {
        let ts = |s: &str| s.parse::<TokenStream>().expect("valid tokens");
        for src in [
            // A punctuation token that is not `#`.
            "+ ! ?",
            // A `#` at the very end, with nothing to peek at.
            "#",
            // A `#` followed by something that is not a group.
            "# foo",
            // A group, but not a bracketed one.
            "#(derive(Debug))",
            "#{derive(Debug)}",
            // Bracketed, but the first token inside is not an identifier.
            "#[\"derive\"]",
            "#[= 1]",
            // An identifier that is not an attribute at all.
            "struct S;",
        ] {
            let attrs = ts(src);
            assert!(
                !default_derives(&attrs).is_empty(),
                "{src} is not a Debug derive, so the default one is still needed"
            );
            assert!(
                !default_doc(&attrs, "theirs").is_empty(),
                "{src} is not a doc attribute, so the default one is still needed"
            );
        }

        // ...and a real attribute is still found when one of those sits in
        // front of it, which is what distinguishes stepping over from stopping.
        assert!(default_derives(&ts("# foo #[derive(Debug)]")).is_empty());
        assert!(default_doc(&ts("#(x) #[doc = \"mine\"]"), "theirs").is_empty());
    }
}
