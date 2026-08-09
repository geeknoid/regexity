//! The byte alphabets the SIMD property tests draw from.
//!
//! Kept in one place because the property tests' blind spot has historically been
//! the alphabet rather than the property. The `CiTeddy` fold defect — a Critical
//! silent wrong answer — was a disagreement between `| 0x20` and
//! `to_ascii_lowercase()`, and `citeddy_random_against_scalar` drew from
//! `b"abAB.x Yz"`, which contains not one byte on which those two folds differ.
//! The property was sound; it was simply never handed an input that could fail.
//!
//! So the alphabets below are chosen for what they can *distinguish*, and
//! [`the_alphabets_can_see_the_fold_disagreement`] fails if that property is ever
//! narrowed away again.

/// Bytes a randomly generated needle or literal may be built from.
///
/// ASCII only, because `CiSubstring::new` and `CiTeddy::new` take `&str`. It
/// covers the whole of the `0x40`–`0x5F` block where `| 0x20` and
/// `to_ascii_lowercase()` part company for non-letters — `@ [ \ ] ^ _` — as well
/// as both letter cases, digits and ordinary punctuation.
pub(super) const PATTERN_BYTES: &[u8] = b"abABzZ019.@[\\]^_ `{|}~";

/// Bytes a randomly generated haystack may be built from.
///
/// A superset of [`PATTERN_BYTES`] with the non-ASCII half represented, since a
/// haystack is a `&[u8]` and need not be UTF-8. `0x80`–`0x9F` and `0xC0`–`0xDF`
/// are the high-half blocks where the two folds disagree, and `0x7F` is DEL,
/// which `| 0x20` merges with `_`.
pub(super) const HAYSTACK_BYTES: &[u8] =
    b"abABzZ019.@[\\]^_ `{|}~\x00\x1f\x7f\x80\x9f\xa0\xc3\xdf\xe9\xff";

/// Whether the two folds disagree on `b` — the exact discrepancy that hid the
/// `CiTeddy` defect.
pub(super) fn folds_disagree(b: u8) -> bool {
    b | 0x20 != b.to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::{HAYSTACK_BYTES, PATTERN_BYTES, folds_disagree};

    /// The guard the alphabets exist for.
    ///
    /// Without it, narrowing an alphabet back to letters and a dot is a silent,
    /// green change that reopens the whole defect class. Asserting on the
    /// *distinguishing power* rather than on the literal contents lets the
    /// alphabets be edited freely and still fails the edit that guts them.
    #[test]
    fn the_alphabets_can_see_the_fold_disagreement() {
        for (name, alphabet) in [("pattern", PATTERN_BYTES), ("haystack", HAYSTACK_BYTES)] {
            assert!(
                alphabet.iter().any(|&b| folds_disagree(b)),
                "the {name} alphabet contains no byte where `| 0x20` and \
                 `to_ascii_lowercase()` differ, so it cannot see the fold defect"
            );
        }
        // The specific bytes the closed defect turned on, named so that dropping
        // one is a failure rather than a coincidence absorbed by the `any` above.
        for &b in b"@[\\]^_" {
            assert!(folds_disagree(b), "{b:#04x} should disagree");
            assert!(PATTERN_BYTES.contains(&b), "pattern alphabet lost {b:#04x}");
        }
        // ...and a byte the folds agree on, so `folds_disagree` is not a constant.
        assert!(!folds_disagree(b'A'));
        assert!(!folds_disagree(b'a'));
    }

    /// A haystack drawn only from ASCII cannot exercise the high-half lanes, and
    /// every vector path treats `>= 0x80` differently from the rest.
    #[test]
    fn the_haystack_alphabet_reaches_past_ascii() {
        assert!(HAYSTACK_BYTES.iter().any(|&b| b >= 0x80));
        assert!(PATTERN_BYTES.iter().all(u8::is_ascii));
    }
}
