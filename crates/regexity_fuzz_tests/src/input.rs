use crate::MAX_HAYSTACK;
/// Truncate `s` to at most [`MAX_HAYSTACK`] bytes, respecting char boundaries.
pub(super) fn clamp(s: &str) -> &str {
    clamp_to(s, MAX_HAYSTACK)
}

pub(super) fn clamp_to(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut end = max;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

/// The characters fuzzed haystacks are drawn from.
///
/// Bolero generates arbitrary `String`s, but arbitrary Unicode is a poor fit
/// here: patterns are built from a six-character alphabet, so a random code
/// point almost never participates in a match and the run degenerates into
/// testing "no match" over and over. Projecting onto a curated alphabet raises
/// the hit rate by orders of magnitude while still covering the awkward cases
/// (case pairs, combining marks, astral plane, line terminators).
///
/// The UTS#18 `\w` members and the case-folding outliers are deliberately
/// **included**: they are the differential regression coverage for those two
/// behaviors.
const ALPHABET: &[char] = &[
    'a', 'b', 'c', 'A', 'B', 'C', '0', '1', '_', '-', ' ', '\t', '\n', '\r', 'é', 'É',
    '\u{0300}', // Mn combining grave
    '中',       // Lo
    '𝔞',        // Ll, astral plane
    // UTS#18 `\w` members that exercise each non-`L*` branch of `is_word_char`.
    '\u{2167}', // Nl, Roman numeral eight
    '\u{24D0}', // Other_Alphabetic So, circled latin small a
    '\u{0903}', // Mc, Devanagari sign visarga
    '\u{0488}', // Me, combining cyrillic hundred thousands sign
    '\u{200D}', // Join_Control, ZWJ
    // Characters where simple case *folding* differs from case *mapping*.
    '\u{00DF}', // ß, folds with ẞ U+1E9E although it uppercases to "SS"
    '\u{1E9E}', // ẞ
    '\u{0131}', // ı, uppercases to 'I' but is excluded from folding
    '\u{212A}', // Kelvin sign, folds with 'k'
    '\u{017F}', // ſ long s, folds with 's'
];

/// Project an arbitrary fuzzer-generated string onto the fuzz alphabet.
#[must_use]
pub fn project(s: &str) -> String {
    s.chars()
        .take(MAX_HAYSTACK)
        .map(|c| ALPHABET[(c as usize) % ALPHABET.len()])
        .collect()
}
