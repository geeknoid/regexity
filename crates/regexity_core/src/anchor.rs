//! Line/string anchor predicates (`^`, `$`, `\Z`) used by generated matchers.
//!
//! The trivial `\A`/`\z`/`\G` anchors (`pos == 0` / `pos == bytes.len()`) are
//! emitted inline; only the multi-term predicates live here so the logic is
//! written and tested once instead of being regenerated for every pattern.

use core::str::from_utf8;

/// `^` in multiline mode: start of input, or just after a line terminator.
#[inline]
#[must_use]
pub fn is_bol(bytes: &[u8], pos: usize, terminator: u8) -> bool {
    pos == 0 || bytes[pos - 1] == terminator
}

/// `^` in multiline + CRLF mode: start of input, just after `\n`, or just after a
/// lone `\r` that is not part of a `\r\n` pair.
#[inline]
#[must_use]
pub fn is_bol_crlf(bytes: &[u8], pos: usize) -> bool {
    pos == 0
        || bytes[pos - 1] == b'\n'
        || (bytes[pos - 1] == b'\r' && (pos >= bytes.len() || bytes[pos] != b'\n'))
}

/// `$` in multiline mode: end of input, or right before a line terminator.
#[inline]
#[must_use]
pub fn is_eol(bytes: &[u8], pos: usize, terminator: u8) -> bool {
    pos == bytes.len() || bytes[pos] == terminator
}

/// `$` in multiline + CRLF mode: end of input, right before `\r`, or right before
/// a `\n` that is not part of a `\r\n` pair.
#[inline]
#[must_use]
pub fn is_eol_crlf(bytes: &[u8], pos: usize) -> bool {
    pos == bytes.len()
        || bytes[pos] == b'\r'
        || (bytes[pos] == b'\n' && (pos == 0 || bytes[pos - 1] != b'\r'))
}

/// `^` for a dialect whose line terminators are a set of characters rather than
/// a single byte: start of input, or just after any member of `terminators`.
///
/// JavaScript and Java end a line at `\u{2028}` and `\u{2029}` as well as at
/// `\n` and `\r`. JavaScript does not pair `\r\n` into one terminator, which
/// is what this function is for; Java does, and uses [`is_bol_any_paired`].
#[inline]
#[must_use]
pub fn is_bol_any(bytes: &[u8], pos: usize, terminators: &[char]) -> bool {
    pos == 0 || prev_char(bytes, pos).is_some_and(|c| is_terminator(terminators, c))
}

/// `$` for a dialect whose line terminators are a set of characters. See
/// [`is_bol_any`].
#[inline]
#[must_use]
pub fn is_eol_any(bytes: &[u8], pos: usize, terminators: &[char]) -> bool {
    pos == bytes.len() || next_char(bytes, pos).is_some_and(|c| is_terminator(terminators, c))
}

/// `^` for a dialect that reads `\r\n` as **one** terminator: [`is_bol_any`],
/// minus the position between the two bytes.
///
/// `java.util.regex` pairs them, so `"a\r\nb"` starts lines at 0 and 3 only;
/// a JavaScript `RegExp` does not, and reports 2 as well. Java's other rule --
/// that a multiline `^` never matches at the end of input -- is emitted inline
/// by the caller rather than folded in here, because it is one comparison and
/// it is a separate question from what a line terminator is.
#[inline]
#[must_use]
pub fn is_bol_any_paired(bytes: &[u8], pos: usize, terminators: &[char]) -> bool {
    is_bol_any(bytes, pos, terminators) && !in_crlf_pair(bytes, pos)
}

/// `$` for a dialect that reads `\r\n` as one terminator. See
/// [`is_bol_any_paired`].
#[inline]
#[must_use]
pub fn is_eol_any_paired(bytes: &[u8], pos: usize, terminators: &[char]) -> bool {
    is_eol_any(bytes, pos, terminators) && !in_crlf_pair(bytes, pos)
}

/// Is `pos` the offset *between* a `\r` and a `\n`?
///
/// Both bytes are ASCII, so this needs no decoding: a `\r` immediately before
/// and a `\n` immediately at `pos` can only be that pair.
#[inline]
fn in_crlf_pair(bytes: &[u8], pos: usize) -> bool {
    pos > 0 && pos < bytes.len() && bytes[pos - 1] == b'\r' && bytes[pos] == b'\n'
}

/// `\Z` for a dialect whose line terminators are a set of characters: end of
/// input, or before a single final terminator. A trailing `\r\n` counts as one
/// terminator, matching Java.
#[inline]
#[must_use]
pub fn is_end_z_any(bytes: &[u8], pos: usize, terminators: &[char]) -> bool {
    if pos == bytes.len() {
        return true;
    }
    if is_terminator(terminators, '\r') && in_crlf_pair(bytes, pos) {
        return false;
    }
    let Some(c) = next_char(bytes, pos) else {
        return false;
    };
    if !is_terminator(terminators, c) {
        return false;
    }
    let rest = pos + c.len_utf8();
    rest == bytes.len() || (c == '\r' && bytes[rest..] == *b"\n")
}

/// Is `c` one of the dialect's line terminators?
///
/// Every terminator set in every dialect is a subset of `\n`, `\r`, `\u{2028}`
/// and `\u{2029}`, so the set is at most four elements and the scan is a fully
/// unrolled compare against a `&'static` slice the caller passes as a constant.
#[inline]
fn is_terminator(terminators: &[char], c: char) -> bool {
    terminators.contains(&c)
}

/// Could a byte be part of a line terminator's encoding?
///
/// Terminators are `\n` and `\r`, which are ASCII, and `\u{2028}`/`\u{2029}`,
/// which both encode as `E2 80 A8`/`E2 80 A9`. So a byte that is neither ASCII
/// nor `0xE2` and is not a UTF-8 continuation byte cannot participate in one --
/// and, more usefully, an ASCII byte *is* the whole character, so no decoding is
/// needed to answer the question. This is the case for essentially every position
/// in a text scan, which is what makes the check worth making.
#[inline]
const fn ascii_char(b: u8) -> Option<char> {
    if b < 0x80 { Some(b as char) } else { None }
}

/// Decode the character ending at `pos`.
///
/// The non-ASCII tail still validates through [`from_utf8`] rather than reusing
/// the crate's total [`decode_char`](crate::decode_char): that decoder never
/// fails, so it accepts an overlong `F0 82 80 A8` as U+2028 and would report a
/// line terminator inside invalid input, which a byte-mode haystack can contain.
/// Since the ASCII path never reaches here, validating costs nothing that matters.
///
/// Returns `None` at a position that is not a character boundary, which cannot
/// happen for a haystack that came from a `str` but keeps the helper total rather
/// than panicking.
#[inline]
fn prev_char(bytes: &[u8], pos: usize) -> Option<char> {
    let start = pos.checked_sub(1)?;
    if let Some(c) = ascii_char(bytes[start]) {
        return Some(c);
    }
    // No encoded character is longer than four bytes, so the lead byte is at
    // most three continuation bytes back.
    let floor = pos.saturating_sub(4);
    let mut i = start;
    while bytes[i] & 0b1100_0000 == 0b1000_0000 {
        if i == floor {
            return None;
        }
        i -= 1;
    }
    from_utf8(&bytes[i..pos]).ok()?.chars().next()
}

/// Decode the character starting at `pos`, or `None` if the bytes there are not
/// a complete, valid encoding.
#[inline]
pub(super) fn next_char(bytes: &[u8], pos: usize) -> Option<char> {
    let lead = *bytes.get(pos)?;
    if let Some(c) = ascii_char(lead) {
        return Some(c);
    }
    let len = match lead {
        0xC0..=0xDF => 2,
        0xE0..=0xEF => 3,
        0xF0..=0xF7 => 4,
        _ => return None,
    };
    from_utf8(bytes.get(pos..pos + len)?).ok()?.chars().next()
}

/// `\Z` (or `$` outside multiline): end of input, or right before a single final
/// line terminator.
#[inline]
#[must_use]
pub fn is_end_z(bytes: &[u8], pos: usize, terminator: u8) -> bool {
    pos == bytes.len() || (pos + 1 == bytes.len() && bytes[pos] == terminator)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The JavaScript terminator set, used by the `*_any` tests below.
    const JS: &[char] = &['\n', '\r', '\u{2028}', '\u{2029}'];

    #[test]
    fn any_variants_see_multi_byte_terminators() {
        let s = "a\u{2028}b";
        let b = s.as_bytes();
        // The separator occupies bytes 1..4, so the line starts at byte 4.
        assert!(is_bol_any(b, 0, JS));
        assert!(!is_bol_any(b, 1, JS));
        assert!(is_bol_any(b, 4, JS));
        assert!(is_eol_any(b, 1, JS));
        assert!(!is_eol_any(b, 0, JS));
        assert!(is_eol_any(b, 5, JS));
    }

    #[test]
    fn any_variants_do_not_pair_crlf() {
        // Unlike `is_bol_crlf`, JavaScript ends a line after `\r` *and* after
        // the `\n` that follows it.
        let b = b"a\r\nb";
        assert!(is_bol_any(b, 2, JS));
        assert!(is_bol_any(b, 3, JS));
        assert!(is_eol_any(b, 1, JS));
        assert!(is_eol_any(b, 2, JS));
    }

    #[test]
    fn end_z_any_allows_one_final_terminator() {
        assert!(is_end_z_any(b"ab", 2, JS));
        assert!(is_end_z_any(b"ab\n", 2, JS));
        // A trailing `\r\n` is one terminator, but `\n\n` is two.
        assert!(is_end_z_any(b"ab\r\n", 2, JS));
        assert!(!is_end_z_any(b"ab\n\n", 2, JS));
        assert!(!is_end_z_any(b"a\nb", 1, JS));
    }

    #[test]
    fn char_decoding_rejects_non_boundaries() {
        let b = "\u{2028}".as_bytes();
        assert_eq!(prev_char(b, 3), Some('\u{2028}'));
        assert_eq!(prev_char(b, 2), None);
        assert_eq!(next_char(b, 0), Some('\u{2028}'));
        assert_eq!(next_char(b, 1), None);
    }

    #[test]
    fn bol_matches_start_and_after_terminator() {
        let b = b"ab\ncd";
        assert!(is_bol(b, 0, b'\n'));
        assert!(!is_bol(b, 1, b'\n'));
        assert!(!is_bol(b, 2, b'\n'));
        assert!(is_bol(b, 3, b'\n')); // just after '\n'
        assert!(!is_bol(b, 4, b'\n'));
    }

    #[test]
    fn eol_matches_end_and_before_terminator() {
        let b = b"ab\ncd";
        assert!(!is_eol(b, 0, b'\n'));
        assert!(is_eol(b, 2, b'\n')); // right before '\n'
        assert!(!is_eol(b, 3, b'\n'));
        assert!(is_eol(b, 5, b'\n')); // end of input
    }

    #[test]
    fn end_z_matches_end_or_before_final_terminator() {
        assert!(is_end_z(b"abc", 3, b'\n')); // end
        assert!(is_end_z(b"abc\n", 3, b'\n')); // before the final '\n'
        assert!(is_end_z(b"abc\n", 4, b'\n')); // end
        assert!(!is_end_z(b"a\nb", 1, b'\n')); // '\n' is not final
    }

    #[test]
    fn bol_crlf_handles_cr_lf_pairs() {
        let b = b"a\r\nb";
        assert!(is_bol_crlf(b, 0));
        assert!(!is_bol_crlf(b, 2)); // between '\r' and '\n': the '\r' belongs to "\r\n"
        assert!(is_bol_crlf(b, 3)); // just after '\n'
        let cr = b"a\rb";
        assert!(is_bol_crlf(cr, 2)); // just after a lone '\r'
    }

    #[test]
    fn eol_crlf_handles_cr_lf_pairs() {
        let b = b"a\r\nb";
        assert!(is_eol_crlf(b, 1)); // right before '\r'
        assert!(!is_eol_crlf(b, 2)); // before '\n' that follows '\r'
        let lf = b"a\nb";
        assert!(is_eol_crlf(lf, 1)); // before a lone '\n'
        assert!(is_eol_crlf(b"abc", 3)); // end
    }

    #[test]
    fn end_z_any_rejects_undecodable_and_non_terminator_positions() {
        // A lead byte that starts no valid encoding makes `next_char` fail, and
        // `\Z` cannot hold in the middle of the haystack without a terminator.
        assert!(!is_end_z_any(b"a\xff", 1, JS));
        // A decodable character that is not in the terminator set.
        assert!(!is_end_z_any(b"ab", 1, JS));
        // A terminator that is not the final one.
        assert!(!is_end_z_any(b"a\nb", 1, JS));
        // The two accepting cases: end of input, and a single final terminator.
        assert!(is_end_z_any(b"ab", 2, JS));
        assert!(is_end_z_any(b"a\n", 1, JS));
        // A trailing CRLF counts as one terminator.
        assert!(is_end_z_any(b"a\r\n", 1, JS));
    }

    #[test]
    fn char_decoders_handle_four_byte_and_malformed_sequences() {
        // A four-byte encoding round-trips through both decoders.
        let emoji = "a\u{1F600}b".as_bytes();
        assert_eq!(next_char(emoji, 1), Some('\u{1F600}'));
        assert_eq!(prev_char(emoji, 5), Some('\u{1F600}'));
        // A lead byte outside every defined range decodes to nothing.
        assert_eq!(next_char(b"\xff", 0), None);
        // A truncated sequence has no complete character at `pos`.
        assert_eq!(next_char(b"\xc3", 0), None);
        // Five consecutive continuation bytes exceed the four-byte window, so the
        // backward walk gives up rather than scanning indefinitely.
        assert_eq!(prev_char(b"\x80\x80\x80\x80\x80", 5), None);
        // A continuation-byte run that reaches a lead byte forming invalid UTF-8.
        assert_eq!(prev_char(b"\xff\x80", 2), None);
        assert_eq!(prev_char(b"", 0), None);
    }
}
