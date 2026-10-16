//! Local folding must not widen ASCII-only classes to Unicode fold orbits.

use regexity::{Regex, regex};

regex!(AsciiPair, r"(?i-u)(sk(z)?)", force_backend = OnePass);
regex!(
    RustAsciiPair,
    r"(?i-u)(sk(z)?)",
    dialect = Rust,
    force_backend = OnePass
);
regex!(
    ForcedAsciiPair,
    r"(?i-u)(sk(z)?)",
    dialect = Rust,
    force_backend = OnePass,
    force_operation = CountLiteral
);
regex!(
    UnicodePair,
    r"(?i)(sk(z)?)",
    dialect = Rust,
    force_backend = OnePass
);
regex!(
    MixedPair,
    r"(?i-u:s)(?i:k)((?i:z)?)",
    dialect = Rust,
    force_backend = OnePass
);

const WITNESS: &str = "\u{17f}\u{212a}z SKz s\u{212a} \u{17f}K \u{e9}\u{1f980}sk";

fn generated_parity(matcher: &impl Regex, text: &str) {
    let reference = regex::Regex::new(matcher.as_str()).expect("Rust folding oracle");
    let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "Find pattern {:?}, text {text:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher.count(text),
        expected.len(),
        "Count pattern {:?}, text {text:?}",
        matcher.as_str()
    );
    for start in text
        .char_indices()
        .map(|(index, _)| index)
        .chain([text.len()])
    {
        assert_eq!(
            matcher.find_at(text, start).map(|m| m.range()),
            reference.find_at(text, start).map(|m| m.range()),
            "start {start}"
        );
        assert_eq!(
            matcher.captures_at(text, start).map(|caps| {
                (0..caps.len())
                    .map(|index| caps.get(index).map(|m| m.range()))
                    .collect::<Vec<_>>()
            }),
            reference.captures_at(text, start).map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| m.range()))
                    .collect::<Vec<_>>()
            }),
            "capture start {start}"
        );
    }
}

// These two witnesses retain Caper's exact patterns, fixture, and expectations.
#[test]
fn unicode_disabled_count_agrees_with_ascii_only_iteration() {
    generated_parity(&AsciiPair, WITNESS);
}

#[test]
fn rust_dialect_unicode_disabled_count_agrees_with_ascii_only_iteration() {
    generated_parity(&RustAsciiPair, WITNESS);
    generated_parity(&ForcedAsciiPair, WITNESS);
}

#[test]
fn unicode_enabled_count_retains_complete_long_s_and_kelvin_orbits() {
    assert_eq!(
        regex::Regex::new(UnicodePair.as_str())
            .expect("Rust oracle")
            .find_iter(WITNESS)
            .count(),
        5
    );
    for text in ["", "SKz", WITNESS] {
        generated_parity(&UnicodePair, text);
    }
}

#[test]
fn mixed_local_flags_keep_ascii_s_and_unicode_k_semantics() {
    assert_eq!(
        regex::Regex::new(MixedPair.as_str())
            .expect("Rust oracle")
            .find_iter(WITNESS)
            .count(),
        3
    );
    for text in ["", "sKZ", WITNESS, "\u{17f}k s\u{212a}Z SKz"] {
        generated_parity(&MixedPair, text);
    }
}
