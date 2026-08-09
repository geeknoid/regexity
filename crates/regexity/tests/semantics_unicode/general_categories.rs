//! Public semantics unicode contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::needless_collect,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]

use regexity::{Regex, regex};

regex!(AnyUpper, r"\p{Lu}");

regex!(AnyLetterGroup, r"\p{Letter}");

regex!(AnyLetterShort, r"\pL");

regex!(BasicLatinBlock, r"\p{IsGreek}");

#[test]
fn unicode_general_categories() {
    // One non-ASCII character from many general categories (ASCII chars hit a
    // separate fast path; surrogates can't appear in a `&str`).
    let diverse = concat!(
        "\u{00C0}", // Lu  À
        "\u{00E0}", // Ll  à
        "\u{01C5}", // Lt  ǅ
        "\u{02B0}", // Lm  ʰ
        "\u{4F60}", // Lo  你
        "\u{0300}", // Mn  combining grave
        "\u{0903}", // Mc  Devanagari visarga
        "\u{0488}", // Me  combining cyrillic
        "\u{0660}", // Nd  Arabic-indic zero
        "\u{2164}", // Nl  Roman numeral five
        "\u{00BD}", // No  ½
        "\u{203F}", // Pc  undertie
        "\u{2013}", // Pd  en dash
        "\u{300C}", // Ps  left corner bracket
        "\u{300D}", // Pe  right corner bracket
        "\u{00AB}", // Pi  «
        "\u{00BB}", // Pf  »
        "\u{00A1}", // Po  ¡
        "\u{00D7}", // Sm  ×
        "\u{00A3}", // Sc  £
        "\u{02C6}", // Sk  modifier circumflex
        "\u{00A9}", // So  ©
        "\u{2003}", // Zs  em space
        "\u{2028}", // Zl  line separator
        "\u{2029}", // Zp  paragraph separator
        "\u{0085}", // Cc  next line
        "\u{00AD}", // Cf  soft hyphen
        "\u{E000}", // Co  private use
        "\u{0378}", // Cn  unassigned
    );
    // Each matcher scans every character, computing its category.
    assert_eq!(AnyUpper.find_iter(diverse).count(), 1); // only À is Lu
    assert!(AnyLetterGroup.find_iter(diverse).count() >= 5);
    assert!(AnyLetterShort.find_iter(diverse).count() >= 5);
    // Block matcher (the `Is…` prefix path).
    assert!(BasicLatinBlock.find_iter("abcαβγ").count() >= 1);
}
