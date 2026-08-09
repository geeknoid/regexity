//! Unicode character classification and UTF-8 decoding helpers.

use core::cmp::{max, min};

use unicode_general_category::{GeneralCategory, get_general_category};

pub use super::general_category::{
    in_category_mask, in_unicode_category, is_digit, is_space, is_space_python, is_word_char,
    is_word_char_dotnet, is_word_char_python,
};

/// Whether any simple case variant of `c` satisfies `f`.
///
/// This is the match-time half of a case-insensitive built-in class such as
/// `(?i)\p{Lu}`, and it must mirror the compile-time `char_class::case_variants`
/// exactly, or the two halves of the same class disagree.
///
/// Characters whose simple-case-folding class differs from their case *mapping*
/// are resolved from the shared exception table, which is authoritative and
/// complete for them. Everything else uses single-character upper/lower
/// mappings; multi-character expansions such as `ß` -> `SS` are deliberately not
/// applied, since simple folding does not use them.
#[inline]
#[must_use]
pub fn case_folded_any<F: FnMut(char) -> bool>(c: char, mut f: F) -> bool {
    if f(c) {
        return true;
    }
    if let Some(orbit) = super::case_fold::exceptional_fold_orbit(c) {
        return orbit.iter().any(|&v| v != c && f(v));
    }
    let mut up = c.to_uppercase();
    let first_up = up.next();
    if up.next().is_none()
        && let Some(u) = first_up
        && u != c
        && f(u)
    {
        return true;
    }
    let mut lo = c.to_lowercase();
    let first_lo = lo.next();
    if lo.next().is_none()
        && let Some(l) = first_lo
        && l != c
        && f(l)
    {
        return true;
    }
    false
}

/// ASCII-only counterpart of [`case_folded_any`], used when the pattern was
/// compiled with Unicode matching disabled.
#[inline]
#[must_use]
pub fn ascii_case_folded_any<F: FnMut(char) -> bool>(c: char, mut f: F) -> bool {
    if f(c) {
        return true;
    }
    if c.is_ascii_alphabetic() {
        let other = if c.is_ascii_lowercase() {
            c.to_ascii_uppercase()
        } else {
            c.to_ascii_lowercase()
        };
        return f(other);
    }
    false
}

/// Word-boundary test (`\b`) at byte position `pos` within `bytes`.
#[expect(
    clippy::inline_always,
    reason = "keep scanner codegen stable when additional Count guards change LLVM's inlining budget"
)]
#[inline(always)]
pub fn is_boundary(bytes: &[u8], pos: usize) -> bool {
    // ASCII neighbors can be classified directly; non-ASCII bytes require UTF-8
    // decoding before Unicode category lookup.
    let before = match pos.checked_sub(1) {
        None => false,
        Some(i) => {
            let b = bytes[i];
            if b < 0x80 {
                ascii_word_byte(b)
            } else {
                char_before(bytes, pos).is_some_and(is_boundary_word_char)
            }
        }
    };
    let after = if pos < bytes.len() {
        let b = bytes[pos];
        if b < 0x80 {
            ascii_word_byte(b)
        } else {
            is_boundary_word_char(decode_char(bytes, pos).0)
        }
    } else {
        false
    };
    before != after
}

/// Word character for boundary purposes.
///
/// Identical to [`is_word_char`]: UTS#18 places `Join_Control` (ZWNJ/ZWJ) in `\w`
/// itself, so `\b` and `\w` agree. The alias exists because `\b` is defined in
/// terms of a *word character*, and naming that at the call site documents the
/// intent.
#[inline]
fn is_boundary_word_char(c: char) -> bool {
    is_word_char(c)
}

/// Word-boundary test using Python's `\w` set. See [`is_word_char_python`].
#[inline]
#[must_use]
pub fn is_boundary_python(bytes: &[u8], pos: usize) -> bool {
    let before = match pos.checked_sub(1) {
        None => false,
        Some(i) => {
            let b = bytes[i];
            if b < 0x80 {
                ascii_word_byte(b)
            } else {
                char_before(bytes, pos).is_some_and(is_word_char_python)
            }
        }
    };
    let after = if pos < bytes.len() {
        let b = bytes[pos];
        if b < 0x80 {
            ascii_word_byte(b)
        } else {
            is_word_char_python(decode_char(bytes, pos).0)
        }
    } else {
        false
    };
    before != after
}

/// Word-boundary test using .NET's `\w` set. See [`is_word_char_dotnet`].
#[inline]
#[must_use]
pub fn is_boundary_dotnet(bytes: &[u8], pos: usize) -> bool {
    let before = match pos.checked_sub(1) {
        None => false,
        Some(i) => {
            let b = bytes[i];
            if b < 0x80 {
                ascii_word_byte(b)
            } else {
                char_before(bytes, pos).is_some_and(is_word_char_dotnet)
            }
        }
    };
    let after = if pos < bytes.len() {
        let b = bytes[pos];
        if b < 0x80 {
            ascii_word_byte(b)
        } else {
            is_word_char_dotnet(decode_char(bytes, pos).0)
        }
    } else {
        false
    };
    before != after
}

/// Word-boundary test for `java.util.regex`, whose `\b` does not use its `\w`.
///
/// Java's `\w` without `UNICODE_CHARACTER_CLASS` is plain ASCII, and so is the
/// word set `\b` starts from -- but `\b` then adds one rule `\w` does not have:
/// a **non-spacing mark** counts as a word character when some character behind
/// it, skipping any further non-spacing marks, is a Unicode letter or digit.
///
/// The base test is full Unicode even though the direct test is ASCII, which is
/// the asymmetry that makes this its own function rather than a `\w` variant.
/// Measured on JDK 21, `\b` reports these offsets:
///
/// | haystack (UTF-16) | `\b` at | why |
/// |---|---|---|
/// | `e\u{301}` | 0, 2 | the mark is a word char, so offset 1 is inside a word |
/// | `\u{301}` | none | no base character, so the mark is not a word char |
/// | `\u{e9}\u{301}` | 1, 2 | `é` is not a word char, yet it *is* a base |
/// | `a\u{903}` | 0, 1 | `U+0903` is `Mc`, not `Mn`, so the rule misses it |
#[inline]
#[must_use]
pub fn is_boundary_java(bytes: &[u8], pos: usize) -> bool {
    let before = java_word_char_ending_at(bytes, pos);
    let after = pos < bytes.len() && {
        let (c, _) = decode_char(bytes, pos);
        java_word_char(bytes, pos, c)
    };
    before != after
}

/// Is the character that ends at `pos` a word character for Java's `\b`?
#[inline]
fn java_word_char_ending_at(bytes: &[u8], pos: usize) -> bool {
    if pos == 0 {
        return false;
    }
    let start = prev_char_boundary(bytes, pos);
    let (c, _) = decode_char(bytes, start);
    java_word_char(bytes, start, c)
}

/// Is `c`, which starts at `start`, a word character for Java's `\b`?
#[inline]
fn java_word_char(bytes: &[u8], start: usize, c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric() || c == '_';
    }
    is_nonspacing_mark(c) && has_base_character(bytes, start)
}

/// Java's `hasBaseCharacter`: skip back over non-spacing marks and ask whether
/// what they sit on is a letter or a digit.
fn has_base_character(bytes: &[u8], mut start: usize) -> bool {
    while let Some(c) = char_before(bytes, start) {
        if is_nonspacing_mark(c) {
            start -= c.len_utf8();
            continue;
        }
        return is_letter_or_digit(c);
    }
    false
}

/// `Character.getType(c) == NON_SPACING_MARK`, i.e. general category `Mn`.
#[inline]
fn is_nonspacing_mark(c: char) -> bool {
    !c.is_ascii() && get_general_category(c) == GeneralCategory::NonspacingMark
}

/// `Character.isLetterOrDigit`: general category `L*` or `Nd`.
#[inline]
fn is_letter_or_digit(c: char) -> bool {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric();
    }
    use GeneralCategory::{
        DecimalNumber, LowercaseLetter, ModifierLetter, OtherLetter, TitlecaseLetter,
        UppercaseLetter,
    };
    matches!(
        get_general_category(c),
        UppercaseLetter
            | LowercaseLetter
            | TitlecaseLetter
            | ModifierLetter
            | OtherLetter
            | DecimalNumber
    )
}

/// Whether each byte is an ASCII word char `[A-Za-z0-9_]`.
static ASCII_WORD_BYTES: [bool; 256] = {
    let mut table = [false; 256];
    let mut byte = 0;
    while byte < 256 {
        table[byte] = (byte as u8).is_ascii_alphanumeric() || byte == b'_' as usize;
        byte += 1;
    }
    table
};

/// Whether the byte at `i` is the sole byte of an ASCII word char `[A-Za-z0-9_]`.
#[inline]
fn ascii_word_byte(b: u8) -> bool {
    ASCII_WORD_BYTES[usize::from(b)]
}

/// ASCII word-boundary test (`\b` with Unicode disabled). Only `[A-Za-z0-9_]` count
/// as word characters; every non-ASCII byte is treated as a non-word character.
#[inline]
#[must_use]
pub fn is_boundary_ascii(bytes: &[u8], pos: usize) -> bool {
    // No `< 0x80` guard is needed: `ascii_word_byte` is already false for every
    // non-ASCII byte, so testing for ASCII first would be redundant.
    let before = pos
        .checked_sub(1)
        .is_some_and(|i| ascii_word_byte(bytes[i]));
    let after = pos < bytes.len() && ascii_word_byte(bytes[pos]);
    before != after
}

#[cold]
#[inline(never)]
fn word_before_unicode(bytes: &[u8], pos: usize) -> bool {
    char_before(bytes, pos).is_some_and(is_boundary_word_char)
}

#[cold]
#[inline(never)]
fn word_after_unicode(bytes: &[u8], pos: usize) -> bool {
    is_boundary_word_char(decode_char(bytes, pos).0)
}

/// Whether the character before `pos` is a Unicode word character.
#[expect(
    clippy::inline_always,
    reason = "inline the ASCII fast path while keeping the Unicode decoder cold"
)]
#[inline(always)]
fn word_before(bytes: &[u8], pos: usize) -> bool {
    match pos.checked_sub(1) {
        None => false,
        Some(i) => {
            let b = bytes[i];
            if b < 0x80 {
                ascii_word_byte(b)
            } else {
                word_before_unicode(bytes, pos)
            }
        }
    }
}

/// Whether the character at `pos` is a Unicode word character.
#[expect(
    clippy::inline_always,
    reason = "inline the ASCII fast path while keeping the Unicode decoder cold"
)]
#[inline(always)]
fn word_after(bytes: &[u8], pos: usize) -> bool {
    if pos >= bytes.len() {
        return false;
    }
    let b = bytes[pos];
    if b < 0x80 {
        ascii_word_byte(b)
    } else {
        word_after_unicode(bytes, pos)
    }
}

/// Start-of-word test (`\<`): a word character follows and none precedes.
///
/// The `regex` crate's directed word boundary. Unlike `\b` it is not symmetric,
/// so it cannot be expressed as one of the boundary kinds above.
#[inline]
#[must_use]
pub fn is_word_start(bytes: &[u8], pos: usize) -> bool {
    !word_before(bytes, pos) && word_after(bytes, pos)
}

/// End-of-word test (`\>`): a word character precedes and none follows.
#[inline]
#[must_use]
pub fn is_word_end(bytes: &[u8], pos: usize) -> bool {
    word_before(bytes, pos) && !word_after(bytes, pos)
}

/// [`is_word_start`] with Unicode disabled, so only `[A-Za-z0-9_]` are words.
#[inline]
#[must_use]
pub fn is_word_start_ascii(bytes: &[u8], pos: usize) -> bool {
    let before = pos
        .checked_sub(1)
        .is_some_and(|i| ascii_word_byte(bytes[i]));
    !before && pos < bytes.len() && ascii_word_byte(bytes[pos])
}

/// [`is_word_end`] with Unicode disabled, so only `[A-Za-z0-9_]` are words.
#[inline]
#[must_use]
pub fn is_word_end_ascii(bytes: &[u8], pos: usize) -> bool {
    let before = pos
        .checked_sub(1)
        .is_some_and(|i| ascii_word_byte(bytes[i]));
    before && !(pos < bytes.len() && ascii_word_byte(bytes[pos]))
}

/// Decode the UTF-8 character starting at byte `pos`, returning the `char` and
/// its length in bytes. Assumes `bytes` is valid UTF-8 (it comes from a `&str`).
// Deliberate, and measured. This is a tiny leaf called from every scan loop, every
// boundary test and every backtracking retry, and LLVM's own inlining decision for
// it is unstable: adding two instructions elsewhere in a generated matcher was
// enough to outline it and cost 66% on `prefilter/none-hit`. Pinning it removes
// that cliff and is a large net win across the feature suite — `backtrack/lookahead`
// -18.9%, `anchor/end-multi` -20.0%, `set/literal-poor-hit` -29.5% — at the price
// of `class/stop-1..4` growing 2.9-8.2%, where the extra code lands in an already
// vectorized loop.
#[expect(
    clippy::inline_always,
    reason = "measured: see the comment above and the feature Gungraun suite"
)]
#[inline(always)]
#[must_use]
pub fn decode_char(bytes: &[u8], pos: usize) -> (char, usize) {
    let b0 = bytes[pos];
    if b0 < 0x80 {
        return (b0 as char, 1);
    }
    if b0 < 0xE0 {
        let cp = ((u32::from(b0) & 0x1F) << 6) | (byte_at(bytes, pos + 1) & 0x3F);
        // `cp <= 0x07FF` is always below the surrogate range `0xD800..=0xDFFF`.
        return (char::from_u32(cp).unwrap_or('\u{FFFD}'), 2);
    }
    let (cp, len) = if b0 < 0xF0 {
        (
            ((u32::from(b0) & 0x0F) << 12)
                | ((byte_at(bytes, pos + 1) & 0x3F) << 6)
                | (byte_at(bytes, pos + 2) & 0x3F),
            3,
        )
    } else {
        (
            ((u32::from(b0) & 0x07) << 18)
                | ((byte_at(bytes, pos + 1) & 0x3F) << 12)
                | ((byte_at(bytes, pos + 2) & 0x3F) << 6)
                | (byte_at(bytes, pos + 3) & 0x3F),
            4,
        )
    };
    (char::from_u32(cp).unwrap_or('\u{FFFD}'), len)
}

/// Decode one UTF-8 scalar code point and its byte width, skipping the
/// `char::from_u32` surrogate check for callers that only index scalar tables
/// on valid UTF-8 inputs.
#[expect(
    clippy::inline_always,
    reason = "hot generated Unicode projection loops avoid a call per decoded scalar"
)]
#[inline(always)]
#[must_use]
pub fn decode_scalar_code(bytes: &[u8], pos: usize) -> (u32, usize) {
    let b0 = bytes[pos];
    if b0 < 0x80 {
        return (u32::from(b0), 1);
    }
    if b0 < 0xE0 {
        let cp = ((u32::from(b0) & 0x1F) << 6) | (byte_at(bytes, pos + 1) & 0x3F);
        return (cp, 2);
    }
    if b0 < 0xF0 {
        let cp = ((u32::from(b0) & 0x0F) << 12)
            | ((byte_at(bytes, pos + 1) & 0x3F) << 6)
            | (byte_at(bytes, pos + 2) & 0x3F);
        return (cp, 3);
    }
    let cp = ((u32::from(b0) & 0x07) << 18)
        | ((byte_at(bytes, pos + 1) & 0x3F) << 12)
        | ((byte_at(bytes, pos + 2) & 0x3F) << 6)
        | (byte_at(bytes, pos + 3) & 0x3F);
    (cp, 4)
}

/// Classify one UTF-8 character as Unicode general-category `Letter`.
#[expect(
    clippy::inline_always,
    reason = "hot generated Unicode-letter loops avoid a call per decoded character"
)]
#[inline(always)]
#[must_use]
pub fn classify_unicode_letter(bytes: &[u8], pos: usize) -> (bool, usize) {
    let b0 = bytes[pos];
    if b0 < 0x80 {
        return (b0.is_ascii_alphabetic(), 1);
    }

    if b0.wrapping_sub(0xD0) <= 1 || b0 == 0xD3 {
        return (true, 2);
    }
    if b0 == 0xD2 {
        let b1 = bytes[pos + 1];
        return (b1 <= 0x81 || b1 >= 0x8A, 2);
    }
    if b0 == 0xD4 && bytes[pos + 1] <= 0xAF {
        return (true, 2);
    }
    let (c, len) = decode_char(bytes, pos);
    (
        matches!(
            get_general_category(c),
            GeneralCategory::UppercaseLetter
                | GeneralCategory::LowercaseLetter
                | GeneralCategory::TitlecaseLetter
                | GeneralCategory::ModifierLetter
                | GeneralCategory::OtherLetter
        ),
        len,
    )
}

/// Find `(?:\p{L}\p{N}){pairs}suffix` without general-loop bookkeeping.
#[doc(hidden)]
#[must_use]
pub fn find_letter_number_pairs(
    bytes: &[u8],
    from: usize,
    pairs: usize,
    suffix: u8,
) -> Option<(usize, usize)> {
    if pairs == 0 {
        let start = from + memchr::memchr(suffix, bytes.get(from..)?)?;
        return Some((start, start + 1));
    }
    let min_prefix = pairs.saturating_mul(2);
    let mut search = from.saturating_add(min_prefix);
    while search < bytes.len() {
        let rel = memchr::memchr(suffix, &bytes[search..])?;
        let suffix_pos = search + rel;
        let mut pos = suffix_pos;
        let mut matched = true;
        for _ in 0..pairs {
            if pos <= from {
                matched = false;
                break;
            }
            let num_start = prev_char_boundary(bytes, pos);
            if num_start < from {
                matched = false;
                break;
            }
            let (number, _) = decode_char(bytes, num_start);
            if !super::in_category_mask(0x700, number) || num_start <= from {
                matched = false;
                break;
            }
            let letter_start = prev_char_boundary(bytes, num_start);
            if letter_start < from {
                matched = false;
                break;
            }
            let (is_letter, _) = classify_unicode_letter(bytes, letter_start);
            if !is_letter {
                matched = false;
                break;
            }
            pos = letter_start;
        }
        if matched {
            return Some((pos, suffix_pos + 1));
        }
        search = suffix_pos + 1;
    }
    None
}

/// Find `\b(?:\w{width}\W){separators}\w{width}\b`.
#[doc(hidden)]
#[must_use]
pub fn find_word_runs(
    bytes: &[u8],
    from: usize,
    width: usize,
    separators: usize,
) -> Option<(usize, usize)> {
    let mut pos = from;
    let mut previous_word = char_before(bytes, pos).is_some_and(is_word_char);
    while pos < bytes.len() {
        let (c, len) = decode_char(bytes, pos);
        let current_word = is_word_char(c);
        if current_word && !previous_word {
            let mut end = pos;
            let mut matched = true;
            for group in 0..=separators {
                for _ in 0..width {
                    if end >= bytes.len() {
                        matched = false;
                        break;
                    }
                    let (word, word_len) = decode_char(bytes, end);
                    if !is_word_char(word) {
                        matched = false;
                        break;
                    }
                    end += word_len;
                }
                if !matched || group == separators {
                    break;
                }
                if end >= bytes.len() {
                    matched = false;
                    break;
                }
                let (separator, separator_len) = decode_char(bytes, end);
                if is_word_char(separator) {
                    matched = false;
                    break;
                }
                end += separator_len;
            }
            if matched && (end == bytes.len() || !is_word_char(decode_char(bytes, end).0)) {
                return Some((pos, end));
            }
        }
        previous_word = current_word;
        pos += len;
    }
    None
}

/// Find a maximal Unicode word run surrounded by word boundaries.
#[doc(hidden)]
#[must_use]
pub fn find_unicode_word_run(
    bytes: &[u8],
    from: usize,
    min_chars: usize,
) -> Option<(usize, usize)> {
    let mut at = from;
    while at < bytes.len() {
        let (word, width) = if bytes[at].is_ascii() {
            (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_', 1)
        } else {
            let (character, width) = decode_char(bytes, at);
            (is_word_char(character), width)
        };
        if !word {
            at += width;
            continue;
        }
        let start = at;
        let mut chars = 0;
        while at < bytes.len() {
            if bytes[at].is_ascii() {
                if !bytes[at].is_ascii_alphanumeric() && bytes[at] != b'_' {
                    break;
                }
                let start = at;
                while at < bytes.len() && (bytes[at].is_ascii_alphanumeric() || bytes[at] == b'_') {
                    at += 1;
                }
                chars += at - start;
            } else {
                let (character, width) = decode_char(bytes, at);
                if !is_word_char(character) {
                    break;
                }
                chars += 1;
                at += width;
            }
        }
        if chars >= min_chars && is_word_start(bytes, start) {
            return Some((start, at));
        }
    }
    None
}

/// Count non-overlapping maximal Unicode word runs of at least `min_chars`.
#[doc(hidden)]
#[must_use]
pub fn count_unicode_word_runs(bytes: &[u8], min_chars: usize) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some((_, end)) = find_unicode_word_run(bytes, from, min_chars) {
        count += 1;
        from = end;
    }
    count
}

#[inline]
fn byte_at(bytes: &[u8], i: usize) -> u32 {
    u32::from(bytes.get(i).copied().unwrap_or(0))
}

/// The byte offset of the start of the character immediately before `pos`.
#[inline]
#[must_use]
pub fn prev_char_boundary(bytes: &[u8], pos: usize) -> usize {
    if pos == 0 {
        return 0;
    }
    // Walk back over UTF-8 continuation bytes (`0b10xxxxxx`) to the lead byte.
    (0..pos)
        .rev()
        .find(|&p| (bytes[p] & 0xC0) != 0x80)
        .unwrap_or(0)
}

/// Left-to-right search step that is guaranteed to make progress.
///
/// Callers must guarantee `pos < bytes.len()`.
#[inline]
#[must_use]
pub fn step_forward(bytes: &[u8], pos: usize, utf8: bool) -> usize {
    let len = if !utf8 || bytes[pos] < 0x80 {
        1
    } else {
        decode_char(bytes, pos).1
    };
    pos + max(1, len)
}

/// Right-to-left search step that is guaranteed to make progress.
///
/// Callers must guarantee `pos >= 1`.
#[inline]
#[must_use]
pub fn prev_pos(bytes: &[u8], pos: usize, utf8: bool) -> usize {
    if !utf8 {
        return pos - 1;
    }
    min(prev_char_boundary(bytes, pos), pos - 1)
}

/// The character ending immediately before `pos`, if any.
#[expect(
    clippy::inline_always,
    reason = "preserve boundary scanner inlining through the UTF-8 predecessor lookup"
)]
#[inline(always)]
fn char_before(bytes: &[u8], pos: usize) -> Option<char> {
    if pos == 0 {
        None
    } else {
        Some(decode_char(bytes, prev_char_boundary(bytes, pos)).0)
    }
}

#[cfg(test)]
mod tests {
    use super::super::general_category::{
        EXTRA_WORD_RANGES, boolean_property, category_bit, category_code, group_initial,
    };
    use super::{
        ascii_case_folded_any, char_before, classify_unicode_letter, decode_char, find_word_runs,
        get_general_category, in_unicode_category, is_boundary, is_boundary_ascii,
        is_boundary_dotnet, is_boundary_word_char, is_digit, is_space, is_space_python,
        is_word_char, is_word_char_dotnet, is_word_char_python, prev_char_boundary, prev_pos,
    };
    use unicode_general_category::GeneralCategory;

    #[test]
    fn category_code_maps_every_variant() {
        use GeneralCategory::*;
        let cases = [
            (UppercaseLetter, "Lu"),
            (LowercaseLetter, "Ll"),
            (TitlecaseLetter, "Lt"),
            (ModifierLetter, "Lm"),
            (OtherLetter, "Lo"),
            (NonspacingMark, "Mn"),
            (SpacingMark, "Mc"),
            (EnclosingMark, "Me"),
            (DecimalNumber, "Nd"),
            (LetterNumber, "Nl"),
            (OtherNumber, "No"),
            (ConnectorPunctuation, "Pc"),
            (DashPunctuation, "Pd"),
            (OpenPunctuation, "Ps"),
            (ClosePunctuation, "Pe"),
            (InitialPunctuation, "Pi"),
            (FinalPunctuation, "Pf"),
            (OtherPunctuation, "Po"),
            (MathSymbol, "Sm"),
            (CurrencySymbol, "Sc"),
            (ModifierSymbol, "Sk"),
            (OtherSymbol, "So"),
            (SpaceSeparator, "Zs"),
            (LineSeparator, "Zl"),
            (ParagraphSeparator, "Zp"),
            (Control, "Cc"),
            (Format, "Cf"),
            (Surrogate, "Cs"),
            (PrivateUse, "Co"),
            (Unassigned, "Cn"),
        ];
        for (g, code) in cases {
            assert_eq!(category_code(g), code, "category {g:?}");
        }
    }

    /// The bit assignment behind every baked `\p{...}` mask, over every variant.
    ///
    /// The list is regexity's own rather than the upstream discriminant, and its
    /// whole purpose is stability: the numbers are baked into generated code at
    /// build time and read by a possibly-newer runtime, so renumbering one
    /// silently changes what every already-generated mask means. Pinning the
    /// numbers is the only thing that can notice.
    ///
    /// `Surrogate` is the variant no test can otherwise reach: `char` cannot
    /// hold a surrogate, so `get_general_category` never returns it and the arm
    /// exists purely to keep the numbering aligned with the compiler's table.
    /// Its bit is asserted here for exactly that reason.
    #[test]
    fn category_bit_numbers_every_variant_and_never_repeats_one() {
        use GeneralCategory::*;
        // The order is the numbering: index in this list is the expected bit.
        let order = [
            UppercaseLetter,
            LowercaseLetter,
            TitlecaseLetter,
            ModifierLetter,
            OtherLetter,
            NonspacingMark,
            SpacingMark,
            EnclosingMark,
            DecimalNumber,
            LetterNumber,
            OtherNumber,
            ConnectorPunctuation,
            DashPunctuation,
            OpenPunctuation,
            ClosePunctuation,
            InitialPunctuation,
            FinalPunctuation,
            OtherPunctuation,
            MathSymbol,
            CurrencySymbol,
            ModifierSymbol,
            OtherSymbol,
            SpaceSeparator,
            LineSeparator,
            ParagraphSeparator,
            Control,
            Format,
            Surrogate,
            PrivateUse,
            Unassigned,
        ];
        for (bit, g) in (0u32..).zip(order) {
            assert_eq!(category_bit(g), bit, "category {g:?}");
        }
        // `Cs` is 27 in `regexity_macros_impl::unicode_categories`, which this
        // list mirrors and cannot import.
        assert_eq!(category_bit(Surrogate), 27);
        // Every bit fits the `u32` mask, and `Unassigned` is last, so a future
        // upstream variant folded into the catch-all reads as unassigned rather
        // than as some other category.
        assert!(order.into_iter().all(|g| category_bit(g) < 32));
        assert_eq!(category_bit(Unassigned), 29);
    }

    #[test]
    fn is_digit_ascii_and_unicode() {
        assert!(is_digit('5'));
        assert!(!is_digit('a'));
        assert!(is_digit('\u{0660}')); // Arabic-Indic zero (Nd)
        assert!(!is_digit('\u{00BD}')); // ½ is No, not Nd
    }

    #[test]
    fn is_word_char_ascii_and_unicode() {
        assert!(is_word_char('a'));
        assert!(is_word_char('_'));
        assert!(is_word_char('9'));
        assert!(!is_word_char(' '));
        assert!(is_word_char('é')); // Ll
        assert!(is_word_char('\u{0300}')); // Mn
        assert!(!is_word_char('\u{00D7}')); // × (Sm) is not a word char
    }

    #[test]
    fn word_run_scanner_preserves_boundaries_and_character_widths() {
        assert_eq!(find_word_runs(b"!ab-cd?", 0, 2, 1), Some((1, 6)));
        assert_eq!(find_word_runs("!аб-вг?".as_bytes(), 0, 2, 1), Some((1, 10)));
        assert_eq!(find_word_runs(b"!abc-de?", 0, 2, 1), None);
    }

    #[test]
    fn word_run_scanner_respects_nonzero_search_starts() {
        let bytes = b"!ab-cd? ef-gh";
        assert_eq!(find_word_runs(bytes, 2, 2, 1), Some((8, 13)));
        assert_eq!(find_word_runs(bytes, bytes.len(), 2, 1), None);
    }

    /// UTS#18: `\w` is `[\p{Alphabetic} \p{M} \p{Nd} \p{Pc} \p{Join_Control}]`.
    /// Each of these was wrongly reported as a non-word character when `\w`
    /// only tested `L*`, `Mn`, `Nd` and `Pc`.
    #[test]
    fn is_word_char_covers_full_uts18_definition() {
        assert!(is_word_char('\u{2167}'), "Nl: Roman numeral eight");
        assert!(is_word_char('\u{24D0}'), "Other_Alphabetic So: circled a");
        assert!(is_word_char('\u{1F13E}'), "Other_Alphabetic So: squared O");
        assert!(is_word_char('\u{0903}'), "Mc: Devanagari sign visarga");
        assert!(is_word_char('\u{0488}'), "Me: combining cyrillic sign");
        assert!(is_word_char('\u{200C}'), "Join_Control: ZWNJ");
        assert!(is_word_char('\u{200D}'), "Join_Control: ZWJ");

        // Still excluded: No is *not* Alphabetic, and these are symbols.
        assert!(!is_word_char('\u{00BD}'), "No: vulgar fraction one half");
        assert!(!is_word_char('\u{1F600}'), "So: emoji is not Alphabetic");
        assert!(!is_word_char('\u{2192}'), "Sm: rightwards arrow");
    }

    /// `\b` and `\w` must agree on what a word character is. They did not
    /// before: the boundary helper added ZWNJ/ZWJ that `\w` itself lacked.
    #[test]
    fn boundary_word_char_agrees_with_word_char() {
        for c in [
            'a', '_', '9', ' ', 'é', '\u{0300}', '\u{2167}', '\u{24D0}', '\u{0903}', '\u{0488}',
            '\u{200C}', '\u{200D}', '\u{00BD}', '\u{2192}',
        ] {
            assert_eq!(
                is_boundary_word_char(c),
                is_word_char(c),
                "disagreement on U+{:04X}",
                c as u32
            );
        }
    }

    /// The residual table must be sorted and non-overlapping, since
    /// [`is_word_char`] binary-searches it.
    #[test]
    fn extra_word_ranges_are_sorted_and_disjoint() {
        for w in EXTRA_WORD_RANGES.windows(2) {
            assert!(w[0].0 <= w[0].1, "range {:?} is inverted", w[0]);
            assert!(w[0].1 < w[1].0, "ranges {:?} and {:?} overlap", w[0], w[1]);
        }
        let last = EXTRA_WORD_RANGES[EXTRA_WORD_RANGES.len() - 1];
        assert!(last.0 <= last.1);
        assert!(last.1 <= 0x10_FFFF);
    }

    #[test]
    fn python_word_and_space_differ_from_uts18() {
        // Marks are word characters in the Rust `regex` crate but not in Python.
        assert!(is_word_char('\u{0301}'));
        assert!(!is_word_char_python('\u{0301}'));
        // `No` goes the other way.
        assert!(!is_word_char('\u{00BD}')); // ½
        assert!(is_word_char_python('\u{00BD}'));
        // Letters, digits and `_` agree.
        for c in ['a', 'Z', '9', '_', 'é'] {
            assert!(is_word_char(c) && is_word_char_python(c), "{c:?}");
        }
        assert!(!is_word_char_python(' '));

        // The information separators are whitespace only in Python.
        for c in ['\u{1C}', '\u{1D}', '\u{1E}', '\u{1F}'] {
            assert!(is_space_python(c) && !is_space(c), "{c:?}");
        }
        for c in ['\t', '\n', ' ', '\u{85}', '\u{2028}', '\u{3000}'] {
            assert!(is_space_python(c), "{c:?}");
        }
        assert!(!is_space_python('a'));
    }

    #[test]
    fn is_space_ascii_unicode_and_nel() {
        for c in ['\t', '\n', '\u{0B}', '\u{0C}', '\r', ' '] {
            assert!(is_space(c), "{c:?}");
        }
        assert!(!is_space('a'));
        assert!(is_space('\u{85}')); // NEL
        assert!(is_space('\u{2003}')); // em space (Zs)
        assert!(is_space('\u{2028}')); // line separator (Zl)
        assert!(!is_space('\u{00A1}')); // ¡ (Po) is not space
    }

    #[test]
    fn in_unicode_category_blocks_codes_and_groups() {
        // ASCII fast paths.
        assert!(in_unicode_category("Lu", 'A'));
        assert!(in_unicode_category("Ll", 'a'));
        assert!(in_unicode_category("Nd", '5'));
        assert!(!in_unicode_category("Lu", 'a'));
        // One-letter code (group initial of the 2-letter code).
        assert!(in_unicode_category("L", 'A'));
        assert!(in_unicode_category("L", 'é'));
        assert!(!in_unicode_category("L", '5'));
        // Two-letter code for a non-ASCII char (drives category_code).
        assert!(in_unicode_category("Lt", '\u{01C5}')); // ǅ
        assert!(in_unicode_category("Sc", '£'));
        assert!(!in_unicode_category("Sc", 'a'));
        // Full group name.
        assert!(in_unicode_category("Letter", 'A'));
        assert!(in_unicode_category("Number", '5'));
        assert!(in_unicode_category("Punctuation", '\u{00A1}'));
        assert!(!in_unicode_category("Number", 'a'));
    }

    #[test]
    fn boolean_property_recognized_and_unknown() {
        assert_eq!(boolean_property("Alphabetic", 'a'), Some(true));
        assert_eq!(boolean_property("Alpha", '5'), Some(false));
        assert_eq!(boolean_property("White_Space", ' '), Some(true));
        assert_eq!(boolean_property("WSpace", ' '), Some(true));
        assert_eq!(boolean_property("space", 'a'), Some(false));
        assert_eq!(boolean_property("Uppercase", 'A'), Some(true));
        assert_eq!(boolean_property("Upper", 'a'), Some(false));
        assert_eq!(boolean_property("Lowercase", 'a'), Some(true));
        assert_eq!(boolean_property("Lower", 'A'), Some(false));
        assert_eq!(boolean_property("ASCII_Hex_Digit", 'f'), Some(true));
        assert_eq!(boolean_property("AHex", 'g'), Some(false));
        assert_eq!(boolean_property("Alphanumeric", '5'), Some(true));
        assert_eq!(boolean_property("Alnum", '.'), Some(false));
        assert_eq!(boolean_property("NotAProperty", 'a'), None);
    }

    #[test]
    fn group_initial_recognized_and_unknown() {
        assert_eq!(group_initial("Letter"), Some(b'L'));
        assert_eq!(group_initial("Mark"), Some(b'M'));
        assert_eq!(group_initial("Number"), Some(b'N'));
        assert_eq!(group_initial("Punctuation"), Some(b'P'));
        assert_eq!(group_initial("Symbol"), Some(b'S'));
        assert_eq!(group_initial("Separator"), Some(b'Z'));
        assert_eq!(group_initial("Other"), Some(b'C'));
        assert_eq!(group_initial("Nonsense"), None);
    }

    #[test]
    fn is_boundary_unicode() {
        // "a b": boundaries at 0,1,2,3.
        let b = b"a b";
        assert!(is_boundary(b, 0)); // start, before non-word, after word
        assert!(is_boundary(b, 1)); // a|space
        assert!(is_boundary(b, 2)); // space|b
        assert!(is_boundary(b, 3)); // end
        // Inside a word: no boundary.
        let w = b"abc";
        assert!(!is_boundary(w, 1));
        assert!(!is_boundary(w, 2));
        // Non-ASCII word char (é, 2 bytes) adjacent to a space.
        let u = "é x".as_bytes(); // [C3 A9, 20, 78]
        assert!(is_boundary(u, 0)); // start|é
        assert!(is_boundary(u, 2)); // é|space
        // A word char whose final UTF-8 byte is exactly 0x80 (Ā = U+0100 = C4 80),
        // followed by a space: the boundary's preceding byte is 0x80, exercising
        // the non-ASCII branch of the `before`-byte check.
        let a = "Ā x".as_bytes(); // [C4 80, 20, 78]
        assert!(is_boundary(a, 2)); // Ā|space
        assert!(!is_boundary("Āx".as_bytes(), 2)); // Ā|x: both word chars
    }

    #[test]
    fn is_boundary_word_char_includes_zwj() {
        assert!(is_boundary_word_char('a'));
        assert!(is_boundary_word_char('\u{200C}')); // ZWNJ
        assert!(is_boundary_word_char('\u{200D}')); // ZWJ
        assert!(!is_boundary_word_char(' '));
    }

    #[test]
    fn is_boundary_ascii_only() {
        let b = b"a b";
        assert!(is_boundary_ascii(b, 0));
        assert!(is_boundary_ascii(b, 1));
        assert!(is_boundary_ascii(b, 2));
        assert!(is_boundary_ascii(b, 3));
        assert!(!is_boundary_ascii(b"abc", 1));
        // Non-ASCII bytes are non-word in ASCII mode, so a boundary appears at the
        // ASCII/non-ASCII transition.
        let u = "aé".as_bytes(); // [61, C3, A9]
        assert!(is_boundary_ascii(u, 0)); // start|a
        assert!(is_boundary_ascii(u, 1)); // a|é (é is non-word here)
        assert!(!is_boundary_ascii(u, 2)); // both non-word (continuation byte + ...)
    }

    /// The set was derived by classifying every scalar value with
    /// `Regex.IsMatch(s, @"^\w$")` on .NET 8, which produced exactly
    /// `[\p{L}\p{Mn}\p{Nd}\p{Pc}]`. Restating that as a category test and
    /// checking it over every scalar value keeps the predicate honest as the
    /// Unicode tables are regenerated, which a baked range list would not.
    #[test]
    fn dotnet_word_chars_are_l_mn_nd_pc() {
        use GeneralCategory::{
            ConnectorPunctuation, DecimalNumber, LowercaseLetter, ModifierLetter, NonspacingMark,
            OtherLetter, TitlecaseLetter, UppercaseLetter,
        };

        for cp in 0..=0x0010_FFFF_u32 {
            let Some(c) = char::from_u32(cp) else {
                continue;
            };
            let expected = matches!(
                get_general_category(c),
                UppercaseLetter
                    | LowercaseLetter
                    | TitlecaseLetter
                    | ModifierLetter
                    | OtherLetter
                    | NonspacingMark
                    | DecimalNumber
                    | ConnectorPunctuation
            );
            assert_eq!(is_word_char_dotnet(c), expected, "U+{cp:04X}");
        }
    }

    /// The three ways .NET's `\w` differs from UTS#18 and from Python's, each
    /// pinned to a code point the oracle sweeps disagreed on.
    #[test]
    fn dotnet_word_chars_sit_between_python_and_uts18() {
        // `Mn`: .NET and UTS#18 yes, Python no.
        assert!(is_word_char_dotnet('\u{0301}'));
        assert!(is_word_char('\u{0301}'));
        assert!(!is_word_char_python('\u{0301}'));
        // `Mc` and `Me`: only UTS#18.
        assert!(!is_word_char_dotnet('\u{0903}'));
        assert!(is_word_char('\u{0903}'));
        assert!(!is_word_char_dotnet('\u{20DD}'));
        assert!(is_word_char('\u{20DD}'));
        // `Nl`: UTS#18 and Python yes, .NET no.
        assert!(!is_word_char_dotnet('\u{2160}'));
        assert!(is_word_char('\u{2160}'));
        assert!(is_word_char_python('\u{2160}'));
        // `No`: only Python.
        assert!(!is_word_char_dotnet('\u{00BD}'));
        assert!(!is_word_char('\u{00BD}'));
        assert!(is_word_char_python('\u{00BD}'));
        // Join controls: only UTS#18.
        assert!(!is_word_char_dotnet('\u{200C}'));
        assert!(is_word_char('\u{200C}'));
        // `Pc` beyond `_`: .NET and UTS#18 yes, Python no.
        assert!(is_word_char_dotnet('\u{203F}'));
        assert!(is_word_char('\u{203F}'));
        assert!(!is_word_char_python('\u{203F}'));
    }

    #[test]
    fn is_boundary_dotnet_uses_the_dotnet_word_set() {
        // U+2160 (`Nl`) is a word character under UTS#18 but not under .NET,
        // so `a` ends a word before it only in the .NET set.
        let b = "a\u{2160}".as_bytes();
        assert!(is_boundary_dotnet(b, 1));
        assert!(!is_boundary(b, 1));
        // U+0301 (`Mn`) is a word character in both.
        let m = "a\u{0301}".as_bytes();
        assert!(!is_boundary_dotnet(m, 1));
        assert!(!is_boundary(m, 1));
    }

    #[test]
    fn decode_char_all_lengths() {
        // 1-byte ASCII.
        assert_eq!(decode_char(b"A", 0), ('A', 1));
        // 2-byte: é U+00E9.
        assert_eq!(decode_char("é".as_bytes(), 0), ('é', 2));
        // 3-byte: € U+20AC.
        assert_eq!(decode_char("€".as_bytes(), 0), ('€', 3));
        // 4-byte: 😀 U+1F600.
        assert_eq!(decode_char("😀".as_bytes(), 0), ('😀', 4));
        // 4-byte at the top of the range, whose leading byte (F4) has non-zero
        // low bits, exercising the high `<< 18` shift in the 4-byte path.
        assert_eq!(decode_char("\u{10FFFF}".as_bytes(), 0), ('\u{10FFFF}', 4));
        // At a non-zero offset.
        assert_eq!(decode_char("xé".as_bytes(), 1), ('é', 2));
    }

    #[test]
    fn utf8_letter_classifier_agrees_on_every_scalar() {
        let mut encoded = [0u8; 4];
        for c in (0..=0x10_FFFF).filter_map(char::from_u32) {
            let bytes = c.encode_utf8(&mut encoded).as_bytes();
            let (is_letter, len) = classify_unicode_letter(bytes, 0);
            assert_eq!(len, bytes.len(), "length for U+{:04X}", c as u32);
            assert_eq!(
                is_letter,
                matches!(
                    get_general_category(c),
                    GeneralCategory::UppercaseLetter
                        | GeneralCategory::LowercaseLetter
                        | GeneralCategory::TitlecaseLetter
                        | GeneralCategory::ModifierLetter
                        | GeneralCategory::OtherLetter
                ),
                "category for U+{:04X}",
                c as u32
            );
        }
    }

    #[test]
    fn prev_char_boundary_steps_over_multibyte() {
        // "aéb": bytes [61, C3, A9, 62]. Boundaries: 0,1,3,4.
        let b = "aéb".as_bytes();
        assert_eq!(prev_char_boundary(b, 4), 3); // before 'b'
        assert_eq!(prev_char_boundary(b, 3), 1); // before 'é' (skip continuation)
        assert_eq!(prev_char_boundary(b, 1), 0); // before 'a'
        assert_eq!(prev_char_boundary(b, 0), 0); // clamped at start
    }

    #[test]
    fn char_before_returns_preceding_char() {
        let b = "aéb".as_bytes();
        assert_eq!(char_before(b, 0), None);
        assert_eq!(char_before(b, 1), Some('a'));
        assert_eq!(char_before(b, 3), Some('é'));
        assert_eq!(char_before(b, 4), Some('b'));
    }

    #[test]
    fn ascii_case_folded_any_tries_only_the_ascii_counterpart() {
        // The character itself is always tried first, so a predicate that already
        // accepts it short-circuits before any folding.
        assert!(ascii_case_folded_any('a', |c| c == 'a'));
        // Both ASCII directions are folded.
        assert!(ascii_case_folded_any('a', |c| c == 'A'));
        assert!(ascii_case_folded_any('A', |c| c == 'a'));
        // A non-matching ASCII letter exhausts both candidates.
        assert!(!ascii_case_folded_any('a', |c| c == 'z'));
        // Non-alphabetic and non-ASCII characters have no ASCII counterpart, so
        // nothing beyond the character itself is ever tried.
        assert!(!ascii_case_folded_any('1', |c| c == 'a'));
        assert!(!ascii_case_folded_any('\u{00E9}', |c| c == '\u{00C9}'));
        assert!(ascii_case_folded_any('1', |c| c == '1'));
    }

    #[test]
    fn in_unicode_category_dispatches_boolean_then_code() {
        // Boolean property names are answered before the general-category lookup.
        assert!(in_unicode_category("Alphabetic", 'a'));
        assert!(!in_unicode_category("Alphabetic", '1'));
        // Everything else falls through to the category code.
        assert!(in_unicode_category("Nd", '7'));
        assert!(in_unicode_category("Lu", 'A'));
    }

    #[test]
    fn prev_pos_steps_one_byte_when_not_utf8() {
        // Byte mode has no character boundaries: the previous position is always
        // exactly one byte back, even in the middle of a UTF-8 sequence.
        assert_eq!(prev_pos(b"\xc3\xa9", 2, false), 1);
        assert_eq!(prev_pos(b"\xc3\xa9", 1, false), 0);
        // UTF-8 mode instead snaps back to the start of the character.
        assert_eq!(prev_pos(b"\xc3\xa9", 2, true), 0);
    }
}
