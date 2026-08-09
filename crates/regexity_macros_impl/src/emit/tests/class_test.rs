//! Tests for `emit/emitter/class_test.rs`: the boolean expression a character
//! class becomes.

use proc_macro2::TokenStream;
use quote::quote;

use crate::char_class::Builtin;
use crate::emit::*;

/// The three spellings a `\p{name}` test can take.
///
/// A general category resolves to a bitmask, a boolean property to a direct
/// `char` predicate call, and anything else is handed to the runtime as a
/// string. Only the first is reachable from a pattern today: the parser resolves
/// boolean properties to baked code-point ranges before the emitter sees them,
/// and no name survives to the third at all -- it exists so that an
/// unrecognized property degrades to a slow answer rather than a wrong one.
///
/// So the arms are driven from the emitter's own seam rather than from a
/// pattern string. What they protect is not the choice but its *consequence*:
/// all three are valid Rust, so choosing the wrong one is a matcher that
/// compiles and tests the wrong predicate. The string form in particular is the
/// one the emitter exists to avoid, since it re-matches the name against a
/// table once per character tested.
#[test]
fn a_unicode_property_test_takes_the_cheapest_spelling_its_name_allows() {
    let em = Emitter::new(quote! { ::regexity }, Dir::Forward, 1);
    let c = quote! { c };
    let test = |b: Builtin| em.builtin_test(&b, &c).to_string();
    let same = |a: &str, b: TokenStream| assert_eq!(a, b.to_string());

    // A general category: a mask test, with the mask resolved at build time so
    // the name does not survive into the generated code. `Lu` is bit 0.
    same(
        &test(Builtin::UnicodeCategory("Lu".into())),
        quote! { ::regexity::in_category_mask(1u32, c) },
    );

    // A boolean property: a direct call to the `char` predicate that answers it,
    // again with no name in the output. Both spellings of the same property
    // resolve to the same method.
    same(
        &test(Builtin::UnicodeCategory("Alphabetic".into())),
        quote! { (c).is_alphabetic() },
    );
    assert_eq!(
        test(Builtin::UnicodeCategory("Alpha".into())),
        test(Builtin::UnicodeCategory("Alphabetic".into())),
        "an alias must resolve to the same method"
    );
    same(
        &test(Builtin::UnicodeCategory("White_Space".into())),
        quote! { (c).is_whitespace() },
    );

    // Neither: the name is passed through to the runtime, which is the only arm
    // that keeps it as a string.
    same(
        &test(Builtin::UnicodeCategory("Not_A_Real_Property".into())),
        quote! { ::regexity::in_unicode_category("Not_A_Real_Property", c) },
    );

    // Every negated form is its positive form negated, so the three arms are
    // reached from both sides and neither loses the negation.
    for name in ["Lu", "Alphabetic", "Not_A_Real_Property"] {
        let pos = test(Builtin::UnicodeCategory(name.into()));
        let neg = test(Builtin::NotUnicodeCategory(name.into()));
        let pos: TokenStream = pos.parse().expect("valid tokens");
        assert_eq!(neg, quote! { !(#pos) }.to_string(), "negated {name}");
    }
}
