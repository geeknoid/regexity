//! Backreference matching used by generated matchers.
//!
//! Pulled into the runtime so the resolve-and-compare logic (and its
//! case-insensitive char-by-char variant) is written and tested once rather than
//! regenerated for every `\1`-style backreference in every pattern.

use core::ops::Range;

use super::unicode::{decode_char, prev_char_boundary, step_forward};

/// Normalize a capture span to `(start, end)` with `start <= end`, or `None` when
/// the referenced group did not participate in the match.
fn span(group: Option<(usize, usize)>) -> Option<(usize, usize)> {
    let (s, e) = group?;
    Some(if s <= e { (s, e) } else { (e, s) })
}

/// Case-insensitive character equality under Unicode **simple case folding**,
/// matching the `regex` crate, PCRE and .NET.
///
/// Case mapping approximates folding well enough for almost every character, so
/// it stays on the fast path. The characters it gets wrong are settled first by
/// the shared exception table, which is authoritative: it both adds pairs that
/// mapping misses (`ß`/`ẞ`, `k`/`K`) and removes ones mapping invents (`ı`/`I`).
#[inline]
pub(crate) fn eq_ignore_case(a: char, b: char) -> bool {
    if a == b {
        return true;
    }
    if let Some(eq) = super::case_fold::exceptional_fold_eq(a, b) {
        return eq;
    }
    a.to_lowercase().eq(b.to_lowercase()) || a.to_uppercase().eq(b.to_uppercase())
}

/// The ASCII fast path shared by the two `&str` case-insensitive backreference
/// comparisons.
///
/// Returns `Some(verdict)` only when both spans are wholly ASCII, in which case
/// they hold the same number of characters, one byte each, and simple case
/// folding over them is exactly `eq_ignore_ascii_case` -- no orbit in
/// [`super::case_fold`] relates two ASCII characters, so the exception table
/// cannot change the answer. `None` means the caller must decode.
///
/// A non-ASCII byte on either side is not a mismatch: `k` folds to `K`
/// (U+212A) and `s` to `ſ` (U+017F), so an all-ASCII group can legitimately
/// match non-ASCII text of a different byte length. Those cases fall through.
///
/// One pass decides both questions. Reaching index `i` means every byte before
/// it was ASCII on both sides, so `i` is a character boundary in both spans and
/// the characters there are ASCII; a fold mismatch between two ASCII characters
/// is final, by the same orbit argument that licenses the fast path at all. A
/// non-ASCII byte at `i` is not final, and declines.
#[inline]
fn ascii_ci_eq(bytes: &[u8], g: Range<usize>, c: Range<usize>) -> Option<bool> {
    if c.end > bytes.len() {
        return None;
    }
    debug_assert_eq!(g.len(), c.len(), "backreference spans are equal in bytes");
    for (&a, &b) in bytes[g].iter().zip(&bytes[c]) {
        if (a | b) & 0x80 != 0 {
            return None;
        }
        if !a.eq_ignore_ascii_case(&b) {
            return Some(false);
        }
    }
    Some(true)
}

/// Match the referenced `group`'s text forward at `pos`, returning the position
/// just past the match, or `None` if the group is absent or the bytes differ.
#[must_use]
#[inline]
pub fn backref_forward(bytes: &[u8], group: Option<(usize, usize)>, pos: usize) -> Option<usize> {
    let (gs, ge) = span(group)?;
    let len = ge - gs;
    if pos + len > bytes.len() || bytes[gs..ge] != bytes[pos..pos + len] {
        return None;
    }
    Some(pos + len)
}

/// Case-insensitive [`backref_forward`]: compares character by character so that
/// case-equivalent characters of differing byte lengths still match.
#[must_use]
#[inline]
pub fn backref_forward_ci(
    bytes: &[u8],
    group: Option<(usize, usize)>,
    pos: usize,
) -> Option<usize> {
    let (gs, ge) = span(group)?;
    if let Some(hit) = ascii_ci_eq(bytes, gs..ge, pos..pos + (ge - gs)) {
        return hit.then_some(pos + (ge - gs));
    }
    let mut gi = gs;
    let mut pi = pos;
    while gi < ge {
        if pi >= bytes.len() {
            return None;
        }
        let (ca, _la) = decode_char(bytes, gi);
        let (cb, _lb) = decode_char(bytes, pi);
        if !eq_ignore_case(ca, cb) {
            return None;
        }
        gi = step_forward(bytes, gi, true);
        pi = step_forward(bytes, pi, true);
    }
    Some(pi)
}

/// Case-insensitive [`backref_forward`] over bytes, folding ASCII only.
///
/// Byte mode has no characters to decode, so the comparison is byte for byte and
/// the referenced span and the candidate always have the same length. Bytes at or
/// above `0x80` compare exactly, as they do in `regex::bytes` with Unicode off.
#[must_use]
#[inline]
pub fn backref_forward_ci_ascii(
    bytes: &[u8],
    group: Option<(usize, usize)>,
    pos: usize,
) -> Option<usize> {
    let (gs, ge) = span(group)?;
    let len = ge - gs;
    if pos + len > bytes.len() || !bytes[gs..ge].eq_ignore_ascii_case(&bytes[pos..pos + len]) {
        return None;
    }
    Some(pos + len)
}

/// Case-insensitive [`backref_backward`] over bytes, folding ASCII only.
#[must_use]
#[inline]
pub fn backref_backward_ci_ascii(
    bytes: &[u8],
    group: Option<(usize, usize)>,
    pos: usize,
) -> Option<usize> {
    let (gs, ge) = span(group)?;
    let len = ge - gs;
    if pos < len || !bytes[gs..ge].eq_ignore_ascii_case(&bytes[pos - len..pos]) {
        return None;
    }
    Some(pos - len)
}

/// Match the referenced `group`'s text backward ending at `pos` (right-to-left),
/// returning the new position, or `None`.
#[must_use]
#[inline]
pub fn backref_backward(bytes: &[u8], group: Option<(usize, usize)>, pos: usize) -> Option<usize> {
    let (gs, ge) = span(group)?;
    let len = ge - gs;
    if pos < len || bytes[gs..ge] != bytes[pos - len..pos] {
        return None;
    }
    Some(pos - len)
}

/// Case-insensitive [`backref_backward`].
#[must_use]
#[inline]
pub fn backref_backward_ci(
    bytes: &[u8],
    group: Option<(usize, usize)>,
    pos: usize,
) -> Option<usize> {
    let (gs, ge) = span(group)?;
    if let Some(cs) = pos.checked_sub(ge - gs)
        && let Some(hit) = ascii_ci_eq(bytes, gs..ge, cs..pos)
    {
        return hit.then_some(cs);
    }
    let mut gi = ge;
    let mut pi = pos;
    while gi > gs {
        if pi == 0 {
            return None;
        }
        let gstart = prev_char_boundary(bytes, gi);
        let pstart = prev_char_boundary(bytes, pi);
        let (ca, _la) = decode_char(bytes, gstart);
        let (cb, _lb) = decode_char(bytes, pstart);
        if !eq_ignore_case(ca, cb) {
            return None;
        }
        gi = gstart;
        pi = pstart;
    }
    Some(pi)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_fast_path_defers_to_folding_across_the_ascii_boundary() {
        // "k" at 0..1 replayed as U+212A KELVIN SIGN: the fast path sees a
        // non-ASCII candidate, declines, and the decode loop finds the fold.
        let h = "k\u{212a}".as_bytes();
        assert_eq!(backref_forward_ci(h, Some((0, 1)), 1), Some(h.len()));
        assert_eq!(backref_backward_ci(h, Some((0, 1)), h.len()), Some(1));
        // And the reverse direction: a non-ASCII group replayed as ASCII, where
        // the candidate is *shorter* in bytes than the group.
        let h = "\u{212a}k".as_bytes();
        assert_eq!(backref_forward_ci(h, Some((0, 3)), 3), Some(4));
        assert_eq!(backref_backward_ci(h, Some((0, 3)), 4), Some(3));
    }

    #[test]
    fn an_ascii_mismatch_before_a_non_ascii_byte_is_still_a_mismatch() {
        // The single pass answers as soon as two ASCII characters disagree,
        // without looking at the non-ASCII byte behind them. That is sound
        // because everything before the disagreement was ASCII on both sides,
        // so both spans are at the same character boundary.
        let h = "abx\u{212a}".as_bytes();
        assert_eq!(ascii_ci_eq(h, 0..2, 2..4), Some(false));
        assert_eq!(backref_forward_ci(h, Some((0, 2)), 2), None);
    }

    #[test]
    fn no_fold_orbit_relates_two_ascii_characters() {
        // The fast path's soundness rests on this: within ASCII, simple case
        // folding is exactly `eq_ignore_ascii_case`.
        for a in 0..0x80u8 {
            for b in 0..0x80u8 {
                assert_eq!(
                    eq_ignore_case(char::from(a), char::from(b)),
                    a.eq_ignore_ascii_case(&b),
                    "U+{a:04X} vs U+{b:04X}"
                );
            }
        }
    }

    #[test]
    fn absent_group_never_matches() {
        assert_eq!(backref_forward(b"abab", None, 2), None);
        assert_eq!(backref_forward_ci(b"abab", None, 2), None);
        assert_eq!(backref_backward(b"abab", None, 2), None);
        assert_eq!(backref_backward_ci(b"abab", None, 2), None);
    }

    #[test]
    fn forward_matches_repeated_text() {
        // group "ab" at 0..2, replayed at pos 2.
        assert_eq!(backref_forward(b"abab", Some((0, 2)), 2), Some(4));
        assert_eq!(backref_forward(b"abac", Some((0, 2)), 2), None);
        assert_eq!(backref_forward(b"ab", Some((0, 2)), 2), None); // not enough input
    }

    #[test]
    fn forward_normalizes_reversed_span() {
        // A right-to-left capture may store (end, start); span() normalizes it.
        assert_eq!(backref_forward(b"abab", Some((2, 0)), 2), Some(4));
    }

    #[test]
    fn backward_ci_stops_when_the_haystack_runs_out() {
        // The group is three chars but only two precede `pos`, so the walk hits
        // the start of the haystack mid-comparison.
        // "bc" matches the tail of the group "abc", then the walk runs out.
        assert_eq!(backref_backward_ci(b"bcabc", Some((2, 5)), 2), None);
        assert_eq!(backref_backward_ci(b"BCabc", Some((2, 5)), 2), None);
    }

    #[test]
    fn forward_ci_matches_case_insensitively() {
        assert_eq!(backref_forward_ci(b"abAB", Some((0, 2)), 2), Some(4));
        assert_eq!(backref_forward_ci(b"abAC", Some((0, 2)), 2), None);
    }

    #[test]
    fn backward_matches_repeated_text() {
        // group "ab" at 2..4, replayed ending at pos 2.
        assert_eq!(backref_backward(b"abab", Some((2, 4)), 2), Some(0));
        assert_eq!(backref_backward(b"xbab", Some((2, 4)), 2), None);
        assert_eq!(backref_backward(b"ab", Some((0, 2)), 1), None); // not enough input
    }

    #[test]
    fn ascii_ci_variants_fold_ascii_only() {
        // Forward: ASCII case folds, and the run must fit in the haystack.
        assert_eq!(backref_forward_ci_ascii(b"abAB", Some((0, 2)), 2), Some(4));
        assert_eq!(backref_forward_ci_ascii(b"abAC", Some((0, 2)), 2), None);
        assert_eq!(backref_forward_ci_ascii(b"ab", Some((0, 2)), 2), None);
        assert_eq!(backref_forward_ci_ascii(b"abab", None, 2), None);

        // Backward: same folding, walking left from `pos`.
        assert_eq!(backref_backward_ci_ascii(b"ABab", Some((2, 4)), 2), Some(0));
        assert_eq!(backref_backward_ci_ascii(b"AXab", Some((2, 4)), 2), None);
        assert_eq!(backref_backward_ci_ascii(b"ab", Some((0, 2)), 1), None);
        assert_eq!(backref_backward_ci_ascii(b"abab", None, 2), None);

        // Bytes at or above 0x80 compare exactly: no folding is applied to them.
        assert_eq!(
            backref_forward_ci_ascii(b"\xc3\xa9\xc3\xa9", Some((0, 2)), 2),
            Some(4)
        );
        assert_eq!(
            backref_forward_ci_ascii(b"\xc3\xa9\xc3\x89", Some((0, 2)), 2),
            None
        );
        assert_eq!(
            backref_backward_ci_ascii(b"\xc3\x89\xc3\xa9", Some((2, 4)), 2),
            None
        );
    }

    #[test]
    fn ci_variants_stop_at_the_haystack_edge() {
        // The character-wise loops bail out when they run off the end of the
        // haystack mid-comparison rather than indexing out of bounds.
        assert_eq!(backref_forward_ci(b"aba", Some((0, 2)), 2), None);
        assert_eq!(backref_backward_ci(b"aab", Some((1, 3)), 1), None);
    }

    #[test]
    fn backward_ci_matches_case_insensitively() {
        assert_eq!(backref_backward_ci(b"ABab", Some((2, 4)), 2), Some(0));
        assert_eq!(backref_backward_ci(b"AXab", Some((2, 4)), 2), None);
    }

    #[test]
    fn eq_ignore_case_folds_via_both_directions() {
        // Trivially equal, and the two ASCII-case directions.
        assert!(eq_ignore_case('a', 'a'));
        assert!(eq_ignore_case('A', 'a'));
        // Greek theta symbol vs small theta fold via `to_lowercase` (they share a
        // lowercase but NOT an uppercase) — kills the first `||` (`&&` would drop it).
        assert!(eq_ignore_case('\u{03F4}', '\u{03B8}')); // ϴ / θ
        // Final vs regular sigma fold via `to_uppercase` (they share an uppercase but
        // NOT a lowercase) — kills the second `||` (`&&` would drop it).
        assert!(eq_ignore_case('\u{03C2}', '\u{03C3}')); // ς / σ
        // A genuine mismatch stays false.
        assert!(!eq_ignore_case('a', 'b'));
    }
}
