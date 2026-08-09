use super::{CommonPrefixClassSuffix, Substring};
use crate::helpers::{ByteClass, RangeScanner};
use alloc::vec;
/// One fixed ASCII prefix followed by fixed-width ASCII class atoms.
#[doc(hidden)]
#[derive(Debug)]
pub struct BoundaryFixedClassBranch<'a> {
    /// Fixed prefix used to locate and identify the branch.
    pub prefix: &'a [u8],
    /// One ASCII membership mask per remaining byte.
    pub suffix_masks: &'a [u128],
}

#[inline(never)]
pub(super) fn contains_byte_parallel(bytes: &[u8], needle: u8) -> bool {
    crate::helpers::simd::memchr(needle, bytes).is_some()
}

/// Count whitespace-prefixed folded keywords followed by folded suffix sets.
///
/// The caller must use a semantics-preserving fallback for non-ASCII haystacks.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_folded_keyword_suffixes(
    bytes: &[u8],
    keyword_finder: &super::super::simd::CiSubstring,
    keyword_len: usize,
    suffixes: &[&[u8]],
) -> usize {
    debug_assert!(bytes.is_ascii());
    let mut count = 0;
    let mut from = 0;
    loop {
        let floor = from;
        let Some(keyword_start) = keyword_finder.find_where(bytes, from, |start| {
            start != floor && (bytes[start - 1] as char).is_whitespace()
        }) else {
            break;
        };
        let mut suffix_start = keyword_start + keyword_len;
        let whitespace_start = suffix_start;
        while let Some(&byte) = bytes.get(suffix_start)
            && (byte as char).is_whitespace()
        {
            suffix_start += 1;
        }
        if suffix_start == whitespace_start {
            from = keyword_start + 1;
            continue;
        }

        let mut matched_end = None;
        for suffix in suffixes {
            let end = suffix_start + suffix.len();
            if bytes
                .get(suffix_start..end)
                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(suffix))
                && bytes
                    .get(end)
                    .is_none_or(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
            {
                matched_end = Some(end);
                break;
            }
        }
        if let Some(end) = matched_end {
            count += 1;
            from = end;
        } else {
            from = keyword_start + 1;
        }
    }
    count
}

/// Count newline-prefixed bounded byte runs followed by one Unicode class atom.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_newline_bounded_class<F>(
    bytes: &[u8],
    repeated: u8,
    min: usize,
    max: usize,
    class: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    if crate::helpers::simd::memchr(repeated, bytes).is_none() {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let start = if bytes[from] == b'\n' {
            from
        } else {
            let Some(relative) = crate::helpers::simd::memchr(b'\n', &bytes[from..]) else {
                break;
            };
            from + relative
        };
        let mut at = start + 1;
        let run_start = at;
        while at < bytes.len() && at - run_start < max && bytes[at] == repeated {
            at += 1;
        }
        if at - run_start < min || at >= bytes.len() {
            from = start + 1;
            continue;
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if !class(character) {
            from = start + 1;
            continue;
        }
        count += 1;
        from = at + width;
    }
    count
}

/// Validate an anchored sequence of class runs separated or terminated by
/// ASCII punctuation.
#[doc(hidden)]
#[inline]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_anchored_class_segments(
    bytes: &[u8],
    first_mask: u128,
    tail_class: &ByteClass,
    separator_mask: u128,
    trailing_mask: u128,
    end_z: bool,
    terminator: u8,
    first: fn(char) -> bool,
    tail: fn(char) -> bool,
) -> usize {
    let validates = |body_end: usize| {
        let mut at = 0usize;
        loop {
            if at >= body_end {
                return false;
            }
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if if character.is_ascii() {
                (first_mask >> character as u8) & 1 == 0
            } else {
                !first(character)
            } {
                return false;
            }
            at += width;
            loop {
                at = tail_class.run_end(bytes, at, body_end);
                if at == body_end || bytes[at] < 0x80 {
                    break;
                }
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !tail(character) {
                    break;
                }
                at += width;
            }
            if at == body_end {
                return true;
            }
            let byte = bytes[at];
            if at + 1 == body_end && byte < 0x80 && (trailing_mask >> byte) & 1 != 0 {
                return true;
            }
            if byte >= 0x80 || (separator_mask >> byte) & 1 == 0 {
                return false;
            }
            at += 1;
        }
    };
    usize::from(
        validates(bytes.len())
            || (end_z && bytes.last() == Some(&terminator) && validates(bytes.len() - 1)),
    )
}

/// Count fixed prefix/class/final-literal records by probing the final literal.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_suffix_class_fields<FIELD>(
    bytes: &[u8],
    prefix: &[u8],
    suffix: &[u8],
    suffix_finder: &Substring,
    field_ascii_mask: u128,
    field: FIELD,
) -> usize
where
    FIELD: Fn(char) -> bool,
{
    if suffix.is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    let mut match_floor = 0;
    while let Some(suffix_start) = suffix_finder.find(bytes, from) {
        let suffix_end = suffix_start + suffix.len();
        let mut field_start = suffix_start;
        while field_start > match_floor {
            let byte = bytes[field_start - 1];
            if byte < 0x80 {
                if (field_ascii_mask >> byte) & 1 == 0 {
                    break;
                }
                field_start -= 1;
                continue;
            }
            let previous = crate::helpers::prev_char_boundary(bytes, field_start);
            let character = crate::helpers::decode_char(bytes, previous).0;
            if !field(character) {
                break;
            }
            field_start = previous;
        }
        let matched = field_start < suffix_start
            && field_start
                .checked_sub(prefix.len())
                .filter(|&start| start >= match_floor)
                .and_then(|start| bytes.get(start..field_start))
                .is_some_and(|candidate| candidate == prefix);
        if matched {
            count += 1;
            from = suffix_end;
            match_floor = suffix_end;
        } else {
            // A rejected suffix can overlap the next complete candidate.
            from = suffix_start + 1;
        }
    }
    count
}

/// Count folded one-class tokens between dialect-specific boundaries.
///
/// Both classes hold only ASCII bytes, so every token starts and ends on a
/// character boundary of any UTF-8 haystack, and the boundary tests decode the
/// neighbors they read.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_folded_boundary_class_tokens(
    bytes: &[u8],
    first_bytes: &[u8],
    first_mask: u128,
    second_mask: u128,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let in_mask = |mask: u128, byte: u8| byte < 0x80 && (mask >> byte) & 1 != 0;
    let mut state = super::super::count_kernel::ForwardCount::new();
    while state.from() < bytes.len() {
        let relative = match first_bytes {
            [first] => crate::helpers::simd::memchr(*first, &bytes[state.from()..]),
            [first, second] => {
                crate::helpers::simd::memchr2(*first, *second, &bytes[state.from()..])
            }
            [first, second, third] => {
                crate::helpers::simd::memchr3(*first, *second, *third, &bytes[state.from()..])
            }
            _ => bytes[state.from()..]
                .iter()
                .position(|byte| in_mask(first_mask, *byte)),
        };
        let Some(start) = relative.map(|relative| state.from() + relative) else {
            break;
        };
        let end = start + 2;
        if bytes
            .get(start + 1)
            .is_some_and(|byte| in_mask(second_mask, *byte))
            && start_boundary(bytes, start)
            && end_boundary(bytes, end)
        {
            state.accept_nonempty(start, end);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count greedy boundary-wrapped class runs with a distinct first class.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_boundary_class_runs(
    bytes: &[u8],
    first_mask: u128,
    tail_mask: u128,
    tail_all_word: bool,
    first: fn(char) -> bool,
    tail: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0usize;
    let mut from = 0usize;
    let ascii = bytes.is_ascii();
    while from < bytes.len() {
        let start = if ascii {
            bytes[from..]
                .iter()
                .position(|byte| (first_mask >> *byte) & 1 != 0)
                .map(|relative| from + relative)
        } else {
            let mut at = from;
            let mut found = None;
            while at < bytes.len() {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if first(character) {
                    found = Some(at);
                    break;
                }
                at += width;
            }
            found
        };
        let Some(start) = start else {
            break;
        };
        let first_width = if bytes[start].is_ascii() {
            1
        } else {
            crate::helpers::decode_char(bytes, start).1
        };
        if !start_boundary(bytes, start) {
            from = start + first_width;
            if tail_all_word && ascii {
                while bytes
                    .get(from)
                    .is_some_and(|byte| (tail_mask >> *byte) & 1 != 0)
                {
                    from += 1;
                }
            } else if tail_all_word {
                while from < bytes.len() {
                    let (character, width) = crate::helpers::decode_char(bytes, from);
                    if !tail(character) {
                        break;
                    }
                    from += width;
                }
            }
            continue;
        }
        let mut end = start + first_width;
        let mut boundary_end = (!tail_all_word && end_boundary(bytes, end)).then_some(end);
        if ascii {
            while bytes
                .get(end)
                .is_some_and(|byte| (tail_mask >> *byte) & 1 != 0)
            {
                end += 1;
                if !tail_all_word && end_boundary(bytes, end) {
                    boundary_end = Some(end);
                }
            }
        } else {
            while end < bytes.len() {
                let (character, width) = crate::helpers::decode_char(bytes, end);
                if !tail(character) {
                    break;
                }
                end += width;
                if !tail_all_word && end_boundary(bytes, end) {
                    boundary_end = Some(end);
                }
            }
        }
        if !tail_all_word && let Some(valid_end) = boundary_end {
            count += 1;
            from = valid_end;
        } else if end_boundary(bytes, end) {
            count += 1;
            from = end;
        } else {
            from = start + first_width;
        }
    }
    count
}

/// Count boundary-wrapped class runs whose classes hold only ASCII word bytes.
///
/// `table[byte]` sets bit 0 for an ASCII word byte, bit 1 for a first-class
/// byte, and bit 2 for a tail-class byte. No position inside an ASCII word run
/// is a boundary, so a match is a whole ASCII word whose bytes all belong to
/// the classes. The boundary tests run only beside non-ASCII bytes.
/// `scanners` holds the word, first, and tail classes for an ASCII text.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_ascii_word_class_runs(
    bytes: &[u8],
    table: &[u8; 256],
    scanners: [&RangeScanner; 3],
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    const WORD: u8 = 1;
    const FIRST: u8 = 2;
    const TAIL: u8 = 4;
    if bytes.is_ascii() {
        let [word, first, tail] = scanners;
        return word.count_qualified_runs(first, tail, bytes);
    }
    let len = bytes.len();
    let mut count = 0;
    let mut at = 0;
    while at < len {
        let class = table[usize::from(bytes[at])];
        if class & WORD == 0 {
            at += 1;
            continue;
        }
        // The byte before `start` is never an ASCII word byte.
        let start = at;
        at += 1;
        let whole = class & FIRST != 0
            && (start == 0 || bytes[start - 1].is_ascii() || start_boundary(bytes, start));
        if whole {
            while at < len && table[usize::from(bytes[at])] & TAIL != 0 {
                at += 1;
            }
        }
        let tail_end = at;
        while at < len && table[usize::from(bytes[at])] & WORD != 0 {
            at += 1;
        }
        if whole && at == tail_end && (at == len || bytes[at].is_ascii() || end_boundary(bytes, at))
        {
            count += 1;
        }
    }
    count
}

/// Count the positions where a word-boundary assertion holds.
///
/// Bit `2 * before + after` of `edges` says whether the assertion holds
/// between neighbors with those ASCII word flags. A text edge is a non-word
/// neighbor. `test` decides each position beside a non-ASCII byte and the
/// position in an empty text. With `utf8`, positions inside a character are
/// skipped, as empty-match iteration skips them.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_word_boundary_positions(
    bytes: &[u8],
    utf8: bool,
    word: &crate::helpers::RangeScanner,
    edges: u8,
    test: fn(&[u8], usize) -> bool,
) -> usize {
    let holds =
        |before: bool, after: bool| (edges >> (2 * u8::from(before) + u8::from(after))) & 1 != 0;
    let ascii_word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    if bytes.is_empty() {
        return usize::from(test(bytes, 0));
    }
    let same_edges = (holds(false, false), holds(true, true));
    if same_edges.0 == same_edges.1 && bytes.is_ascii() {
        // Each maximal word run has one rising and one falling edge, and every
        // other position has equal neighbors.
        let runs = word.count_runs(bytes, 1);
        let mut count = 0;
        if holds(false, true) {
            count += runs;
        }
        if holds(true, false) {
            count += runs;
        }
        if same_edges.0 {
            count += bytes.len() + 1 - 2 * runs;
        }
        return count;
    }
    let mut count = 0;
    for at in 0..=bytes.len() {
        let after = match bytes.get(at) {
            None => Some(false),
            Some(&byte) if byte.is_ascii() => Some(ascii_word(byte)),
            Some(&byte) if utf8 && byte & 0xC0 == 0x80 => continue,
            Some(_) => None,
        };
        let before = match at.checked_sub(1) {
            None => Some(false),
            Some(previous) if bytes[previous].is_ascii() => Some(ascii_word(bytes[previous])),
            Some(_) => None,
        };
        let hit = match (before, after) {
            (Some(before), Some(after)) => holds(before, after),
            _ => test(bytes, at),
        };
        count += usize::from(hit);
    }
    count
}

/// Find a maximal ASCII word run with the pattern's exact boundary semantics.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn find_ascii_boundary_word_run(
    bytes: &[u8],
    mut from: usize,
    first: &crate::helpers::RangeScanner,
    min_chars: usize,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> Option<(usize, usize)> {
    while let Some((start, end)) = if min_chars >= 12 {
        crate::helpers::find_ascii_long_word(bytes, from, first)
    } else {
        first
            .find(bytes, from)
            .map(|start| (start, crate::helpers::find_ascii_word_end(bytes, start)))
    } {
        if end - start >= min_chars && start_boundary(bytes, start) && end_boundary(bytes, end) {
            return Some((start, end));
        }
        from = end;
    }
    None
}

/// Count greedy ASCII class runs with a positive minimum and exact boundaries.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_ascii_boundary_class_runs(
    bytes: &[u8],
    class: &RangeScanner,
    min: usize,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    assert!(min > 0, "class run minimum must be positive");
    let mut count = 0;
    let mut from = 0;
    while let Some(mut start) = class.find_run(bytes, from, min.min(32)) {
        let run_end = class
            .find_complement(bytes, start + min.min(32))
            .unwrap_or(bytes.len());
        from = run_end;
        if run_end - start < min {
            continue;
        }
        while run_end - start >= min && !start_boundary(bytes, start) {
            start += 1;
        }
        if run_end - start < min {
            continue;
        }
        let mut end = run_end;
        while end - start >= min && !end_boundary(bytes, end) {
            end -= 1;
        }
        // No later match can end in this run after its last valid boundary.
        count += usize::from(end - start >= min);
    }
    count
}

/// Count maximal ASCII word runs with the pattern's exact boundary semantics.
#[doc(hidden)]
#[must_use]
pub fn count_ascii_boundary_word_runs(
    bytes: &[u8],
    first: &crate::helpers::RangeScanner,
    min_chars: usize,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some((_, end)) =
        find_ascii_boundary_word_run(bytes, from, first, min_chars, start_boundary, end_boundary)
    {
        count += 1;
        from = end;
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Find the first greedy boundary-wrapped class run.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn find_boundary_class_run(
    bytes: &[u8],
    from: usize,
    first: &crate::helpers::RangeScanner,
    tail_mask: u128,
    tail_all_word: bool,
    tail_contains_all_word: bool,
    tail: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> Option<(usize, usize)> {
    #[inline]
    fn scan_word_tail(bytes: &[u8], mut from: usize, tail: fn(char) -> bool) -> usize {
        loop {
            let stop = crate::helpers::find_ascii_word_end(bytes, from);
            if stop == bytes.len() {
                return stop;
            }
            if bytes[stop].is_ascii() {
                return stop;
            }
            let (character, width) = crate::helpers::decode_char(bytes, stop);
            if !tail(character) {
                return stop;
            }
            from = stop + width;
        }
    }

    let mut from = from;
    while let Some(start) = first.find(bytes, from) {
        if !start_boundary(bytes, start) {
            from = start + 1;
            if tail_all_word {
                from = scan_word_tail(bytes, from, tail);
            }
            continue;
        }
        let mut end = start + 1;
        let mut boundary_end = (!tail_all_word && end_boundary(bytes, end)).then_some(end);
        if tail_all_word {
            end = scan_word_tail(bytes, end, tail);
        } else {
            if tail_contains_all_word {
                end = scan_word_tail(bytes, end, tail);
                if end_boundary(bytes, end) {
                    boundary_end = Some(end);
                }
            }
            while end < bytes.len() {
                let (matches, width) = if bytes[end].is_ascii() {
                    ((tail_mask >> bytes[end]) & 1 != 0, 1)
                } else {
                    let (character, width) = crate::helpers::decode_char(bytes, end);
                    (tail(character), width)
                };
                if !matches {
                    break;
                }
                end += width;
                if !tail_all_word && end_boundary(bytes, end) {
                    boundary_end = Some(end);
                }
            }
        }
        if !tail_all_word {
            if let Some(end) = boundary_end {
                return Some((start, end));
            }
        } else if end_boundary(bytes, end) {
            return Some((start, end));
        }
        from = start + 1;
    }
    None
}

/// Test whether a boundary-wrapped class run can start at or after `from`.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn contains_boundary_class_run(
    bytes: &[u8],
    mut from: usize,
    first: &crate::helpers::RangeScanner,
    tail: &crate::helpers::RangeScanner,
    start_boundary: fn(&[u8], usize) -> bool,
) -> bool {
    while let Some(start) = first.find(bytes, from) {
        if start_boundary(bytes, start) {
            return true;
        }
        from = tail
            .find_complement(bytes, start + 1)
            .unwrap_or(bytes.len());
    }
    false
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count greedy boundary-wrapped class runs from a fixed candidate stream.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_boundary_class_runs_scanned(
    bytes: &[u8],
    first: &crate::helpers::RangeScanner,
    tail_mask: u128,
    tail_all_word: bool,
    tail_contains_all_word: bool,
    tail: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some((_, end)) = find_boundary_class_run(
        bytes,
        from,
        first,
        tail_mask,
        tail_all_word,
        tail_contains_all_word,
        tail,
        start_boundary,
        end_boundary,
    ) {
        count += 1;
        from = end;
    }
    count
}

/// Search a required suffix, then recover the immediately preceding word and
/// whitespace runs without restarting the matcher at every word boundary.
#[doc(hidden)]
#[must_use]
pub fn find_word_space_literal(
    bytes: &[u8],
    from: usize,
    literal: &Substring,
    literal_len: usize,
    word: fn(char) -> bool,
    space: fn(char) -> bool,
) -> Option<(usize, usize)> {
    let mut search = from;
    while let Some(suffix_start) = literal.find(bytes, search) {
        let mut word_end = suffix_start;
        while word_end > from {
            let previous = crate::helpers::prev_char_boundary(bytes, word_end);
            if previous < from || !space(crate::helpers::decode_char(bytes, previous).0) {
                break;
            }
            word_end = previous;
        }
        if word_end < suffix_start {
            let mut start = word_end;
            while start > from {
                let previous = crate::helpers::prev_char_boundary(bytes, start);
                if previous < from || !word(crate::helpers::decode_char(bytes, previous).0) {
                    break;
                }
                start = previous;
            }
            if start < word_end {
                return Some((start, suffix_start + literal_len));
            }
        }
        search = suffix_start + 1;
    }
    None
}

/// Search a word/space/literal/space/word sequence from its fixed marker.
#[doc(hidden)]
#[must_use]
pub fn find_word_space_literal_between(
    bytes: &[u8],
    from: usize,
    literal: &Substring,
    literal_len: usize,
    word: fn(char) -> bool,
    space: fn(char) -> bool,
) -> Option<(usize, usize)> {
    let mut search = from;
    while let Some(marker_start) = literal.find(bytes, search) {
        let mut left_end = marker_start;
        while left_end > from {
            let previous = crate::helpers::prev_char_boundary(bytes, left_end);
            if previous < from || !space(crate::helpers::decode_char(bytes, previous).0) {
                break;
            }
            left_end = previous;
        }
        if left_end < marker_start {
            let mut start = left_end;
            while start > from {
                let previous = crate::helpers::prev_char_boundary(bytes, start);
                if previous < from || !word(crate::helpers::decode_char(bytes, previous).0) {
                    break;
                }
                start = previous;
            }
            if start < left_end {
                let marker_end = marker_start + literal_len;
                let mut right_word = marker_end;
                while right_word < bytes.len() {
                    let (character, width) = crate::helpers::decode_char(bytes, right_word);
                    if !space(character) {
                        break;
                    }
                    right_word += width;
                }
                if right_word > marker_end {
                    let mut end = right_word;
                    while end < bytes.len() {
                        let (character, width) = crate::helpers::decode_char(bytes, end);
                        if !word(character) {
                            break;
                        }
                        end += width;
                    }
                    if end > right_word {
                        return Some((start, end));
                    }
                }
            }
        }
        search = marker_start + 1;
    }
    None
}

/// Find the last fixed suffix in a greedy class run, recovering its start.
#[doc(hidden)]
#[must_use]
pub fn find_class_run_suffix(
    bytes: &[u8],
    from: usize,
    suffix: &Substring,
    suffix_len: usize,
    class_mask: u128,
    class: fn(char) -> bool,
) -> Option<(usize, usize)> {
    let contains = |index: usize| {
        let (character, width) = crate::helpers::decode_char(bytes, index);
        (
            if character.is_ascii() {
                class_mask & (1u128 << character as u8) != 0
            } else {
                class(character)
            },
            width,
        )
    };
    let mut search = from;
    while let Some(candidate) = suffix.find(bytes, search) {
        let mut start = candidate;
        while start > from {
            let previous = crate::helpers::prev_char_boundary(bytes, start);
            if previous < from || !contains(previous).0 {
                break;
            }
            start = previous;
        }
        if start < candidate {
            let first_end = candidate + suffix_len;
            let mut run_end = first_end;
            while run_end < bytes.len() {
                let (matches, width) = contains(run_end);
                if !matches {
                    break;
                }
                run_end += width;
            }
            let mut last_end = first_end;
            let mut next_search = candidate + 1;
            while let Some(next) = suffix.find(bytes, next_search) {
                let Some(end) = next.checked_add(suffix_len) else {
                    break;
                };
                if end > run_end {
                    break;
                }
                last_end = end;
                next_search = next + 1;
            }
            return Some((start, last_end));
        }
        search = candidate + 1;
    }
    None
}

/// Find a boundary-delimited Unicode word whose final ASCII character is
/// fixed, without restarting a word matcher at each position in the haystack.
#[doc(hidden)]
#[must_use]
pub fn find_word_ending_literal(bytes: &[u8], from: usize, suffix: u8) -> Option<(usize, usize)> {
    let mut search = from;
    while let Some(relative) = crate::helpers::simd::memchr(suffix, bytes.get(search..)?) {
        let suffix_start = search + relative;
        let end = suffix_start + 1;
        let next_is_word = bytes.get(end).is_some_and(|byte| {
            if byte.is_ascii() {
                byte.is_ascii_alphanumeric() || *byte == b'_'
            } else {
                crate::helpers::is_word_char(crate::helpers::decode_char(bytes, end).0)
            }
        });
        if !next_is_word {
            let mut start = suffix_start;
            while start > from {
                let previous = crate::helpers::prev_char_boundary(bytes, start);
                let byte = bytes[previous];
                let is_word = if byte.is_ascii() {
                    byte.is_ascii_alphanumeric() || byte == b'_'
                } else {
                    crate::helpers::is_word_char(crate::helpers::decode_char(bytes, previous).0)
                };
                if previous < from || !is_word {
                    break;
                }
                start = previous;
            }
            if start < suffix_start && crate::helpers::is_boundary(bytes, start) {
                return Some((start, end));
            }
        }
        search = end;
    }
    None
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Match a captured word run followed by a fixed marker and an optional
/// delimiter, word run, and fixed suffix at the end of the input.
#[doc(hidden)]
#[must_use]
pub fn find_end_captured_word_record(
    bytes: &[u8],
    from: usize,
    marker: &[u8],
    delimiter: &[u8],
    suffix: &[u8],
    first: fn(char) -> bool,
    second: fn(char) -> bool,
    end_z: bool,
    terminator: u8,
) -> Option<(usize, usize, usize, usize)> {
    let end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    let body = &bytes[..end];
    let marker_end = if body.ends_with(marker) {
        end
    } else {
        let suffix_start = end.checked_sub(suffix.len())?;
        if !body.ends_with(suffix) {
            return None;
        }
        let mut at = suffix_start;
        while at > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, at);
            let character = crate::helpers::decode_char(bytes, previous).0;
            if !second(character) {
                break;
            }
            at = previous;
        }
        if at == suffix_start || !body[..at].ends_with(delimiter) {
            return None;
        }
        let marker_end = at - delimiter.len();
        if !body[..marker_end].ends_with(marker) {
            return None;
        }
        marker_end
    };
    let field_end = marker_end - marker.len();
    let mut start = field_end;
    while start > from {
        let previous = crate::helpers::prev_char_boundary(bytes, start);
        if previous < from || !first(crate::helpers::decode_char(bytes, previous).0) {
            break;
        }
        start = previous;
    }
    (start < field_end).then_some((start, end, start, field_end))
}

#[inline]
fn is_ascii_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

#[inline]
fn is_ascii_space_byte(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\x0B' | b'\x0C' | b'\r')
}

/// Match `(?s)(\s*)(\w+)(\s+)(.*)$` without backtracking across leading
/// whitespace or non-word bytes.
#[doc(hidden)]
#[must_use]
pub fn find_end_description_record(
    bytes: &[u8],
    from: usize,
    is_space: fn(char) -> bool,
    is_word: fn(char) -> bool,
) -> Option<(usize, usize, usize, usize, usize)> {
    let mut pos = from;
    while pos < bytes.len() {
        let byte = bytes[pos];
        let (matched_word, char_len) = if byte < 0x80 {
            (is_ascii_word_byte(byte), 1)
        } else {
            let (ch, len) = crate::helpers::decode_char(bytes, pos);
            (is_word(ch), len)
        };
        if !matched_word {
            pos += char_len;
            continue;
        }
        let word_start = pos;
        let mut word_end = pos + char_len;
        while word_end < bytes.len() {
            let b = bytes[word_end];
            if b < 0x80 {
                if !is_ascii_word_byte(b) {
                    break;
                }
                word_end += 1;
            } else {
                let (ch, len) = crate::helpers::decode_char(bytes, word_end);
                if !is_word(ch) {
                    break;
                }
                word_end += len;
            }
        }
        let mut desc_start = word_end;
        while desc_start < bytes.len() {
            let b = bytes[desc_start];
            if b < 0x80 {
                if !is_ascii_space_byte(b) {
                    break;
                }
                desc_start += 1;
            } else {
                let (ch, len) = crate::helpers::decode_char(bytes, desc_start);
                if !is_space(ch) {
                    break;
                }
                desc_start += len;
            }
        }
        if desc_start > word_end {
            let mut start = word_start;
            while start > from {
                let prev = bytes[start - 1];
                if prev < 0x80 {
                    if !is_ascii_space_byte(prev) {
                        break;
                    }
                    start -= 1;
                } else {
                    let previous = crate::helpers::prev_char_boundary(bytes, start);
                    if previous < from || !is_space(crate::helpers::decode_char(bytes, previous).0)
                    {
                        break;
                    }
                    start = previous;
                }
            }
            return Some((start, bytes.len(), word_start, word_end, desc_start));
        }
        if word_end >= bytes.len() {
            return None;
        }
        let b = bytes[word_end];
        pos = if b < 0x80 {
            word_end + 1
        } else {
            word_end + crate::helpers::decode_char(bytes, word_end).1
        };
    }
    None
}

/// Match `(?i)(~|\b[a-z]:|[\w.*-]+)?[/\\][/\\\w.*-]*` by jumping straight to
/// the required slash separator and scanning the optional prefix backward.
#[doc(hidden)]
#[must_use]
#[expect(
    clippy::type_complexity,
    reason = "generated runtime helper returns (start, end, optional capture) directly"
)]
pub fn find_optional_path(
    bytes: &[u8],
    from: usize,
    is_drive: fn(char) -> bool,
    is_word: fn(char) -> bool,
) -> Option<(usize, usize, Option<(usize, usize)>)> {
    let rel = crate::helpers::simd::memchr2(b'/', b'\\', bytes.get(from..)?)?;
    let slash = from + rel;
    let (start, cap1) = if slash > from {
        let prev = bytes[slash - 1];
        if prev == b'~' {
            (slash - 1, Some((slash - 1, slash)))
        } else if prev == b':' && slash - 1 > from {
            let drive = crate::helpers::prev_char_boundary(bytes, slash - 1);
            let drive_ok = drive >= from && {
                let b = bytes[drive];
                if b < 0x80 {
                    is_drive(b as char)
                } else {
                    is_drive(crate::helpers::decode_char(bytes, drive).0)
                }
            };
            if drive_ok {
                let at_boundary = drive == 0 || {
                    let previous = crate::helpers::prev_char_boundary(bytes, drive);
                    let b = bytes[previous];
                    if b < 0x80 {
                        !is_ascii_word_byte(b)
                    } else {
                        !is_word(crate::helpers::decode_char(bytes, previous).0)
                    }
                };
                if at_boundary {
                    (drive, Some((drive, slash)))
                } else {
                    (slash, None)
                }
            } else {
                (slash, None)
            }
        } else {
            let mut cur = slash;
            while cur > from {
                let b = bytes[cur - 1];
                if b < 0x80 {
                    if !(is_ascii_word_byte(b) || matches!(b, b'.' | b'*' | b'-')) {
                        break;
                    }
                    cur -= 1;
                } else {
                    let previous = crate::helpers::prev_char_boundary(bytes, cur);
                    if previous < from || !is_word(crate::helpers::decode_char(bytes, previous).0) {
                        break;
                    }
                    cur = previous;
                }
            }
            if cur < slash {
                (cur, Some((cur, slash)))
            } else {
                (slash, None)
            }
        }
    } else {
        (slash, None)
    };
    let mut end = slash + 1;
    while end < bytes.len() {
        let b = bytes[end];
        if b < 0x80 {
            if !(is_ascii_word_byte(b) || matches!(b, b'/' | b'\\' | b'.' | b'*' | b'-')) {
                break;
            }
            end += 1;
        } else {
            let (ch, len) = crate::helpers::decode_char(bytes, end);
            if !is_word(ch) {
                break;
            }
            end += len;
        }
    }
    Some((start, end, cap1))
}

/// Find the final occurrence of a required byte at or after `from`.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn last_byte_from(bytes: &[u8], from: usize, byte: u8) -> Option<usize> {
    crate::helpers::simd::memrchr(byte, bytes.get(from..)?).map(|offset| from + offset)
}

/// Match an anchored run of disjoint ASCII word-prefix literals followed by
/// one captured Unicode word run.
#[doc(hidden)]
#[must_use]
pub fn find_anchored_prefix_word(
    bytes: &[u8],
    from: usize,
    prefixes: &[&[u8]],
    word: fn(char) -> bool,
) -> Option<(usize, usize, usize)> {
    let scan_word = |start| {
        let mut at = crate::helpers::find_ascii_word_end(bytes, start);
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !word(character) {
                break;
            }
            at += width;
            at = crate::helpers::find_ascii_word_end(bytes, at);
        }
        at
    };
    if from != 0 {
        return None;
    }
    let mut at = 0;
    let mut previous = None;
    while let Some(prefix) = prefixes
        .iter()
        .find(|prefix| bytes[at..].starts_with(prefix))
    {
        previous = Some(at);
        at += prefix.len();
    }
    let mut end = scan_word(at);
    if end == at {
        at = previous?;
        end = scan_word(at);
    }
    (end > at).then_some((0, end, at))
}

/// Find the next greedy Unicode word or non-word, non-space run.
#[doc(hidden)]
#[must_use]
pub fn find_word_or_punctuation_run(
    bytes: &[u8],
    from: usize,
    punctuation_mask: u128,
    word: fn(char) -> bool,
    punctuation: fn(char) -> bool,
) -> Option<(usize, usize)> {
    let mut at = from;
    while at < bytes.len() {
        if matches!(bytes[at], b' ' | b'\n') {
            let whitespace = bytes[at];
            while at < bytes.len() && bytes[at] == whitespace {
                at += 1;
            }
            continue;
        }
        let start = at;
        let (is_word, is_punctuation, width) = if bytes[at].is_ascii() {
            let byte = bytes[at];
            (
                byte.is_ascii_alphanumeric() || byte == b'_',
                (punctuation_mask >> byte) & 1 != 0,
                1,
            )
        } else {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            (word(character), punctuation(character), width)
        };
        if is_word {
            at = crate::helpers::find_ascii_word_end(bytes, at);
            while at < bytes.len() {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !word(character) {
                    break;
                }
                at += width;
                at = crate::helpers::find_ascii_word_end(bytes, at);
            }
            return Some((start, at));
        }
        if is_punctuation {
            at += width;
            while at < bytes.len() {
                let (matches, width) = if bytes[at].is_ascii() {
                    ((punctuation_mask >> bytes[at]) & 1 != 0, 1)
                } else {
                    let (character, width) = crate::helpers::decode_char(bytes, at);
                    (punctuation(character), width)
                };
                if !matches {
                    break;
                }
                at += width;
            }
            return Some((start, at));
        }
        at += width;
    }
    None
}

/// Validate an anchored sequence of word fields with a fixed separator.
#[doc(hidden)]
#[must_use]
pub fn matches_anchored_segmented_word(
    bytes: &[u8],
    from: usize,
    first_mask: u128,
    separator: &[u8],
    word: fn(char) -> bool,
) -> bool {
    if from != 0 {
        return false;
    }
    let mut at = 0;
    loop {
        let Some(&byte) = bytes.get(at) else {
            return false;
        };
        if !byte.is_ascii() || (first_mask >> byte) & 1 == 0 {
            return false;
        }
        at += 1;
        at = crate::helpers::find_ascii_word_end(bytes, at);
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !word(character) {
                break;
            }
            at += width;
            at = crate::helpers::find_ascii_word_end(bytes, at);
        }
        if at == bytes.len() {
            return true;
        }
        if !bytes[at..].starts_with(separator) {
            return false;
        }
        at += separator.len();
    }
}

/// Count greedy runs with a distinct first class and tail class.
///
/// `first_skip` holds the bytes that cannot start a run and `tail_class` the
/// bytes that continue one, so both scans move a vector at a time. Either set
/// may hold bytes at or above `0x80` only when `bytes` is valid UTF-8: both
/// scans start at a character boundary and stop at every lead byte left for
/// `first` or `tail` to decide.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_class_runs(
    bytes: &[u8],
    first_skip: &ByteClass,
    tail_class: &ByteClass,
    first: fn(char) -> bool,
    tail: fn(char) -> bool,
) -> usize {
    let mut count = 0usize;
    let mut from = 0usize;
    loop {
        let start = first_skip.run_end(bytes, from, bytes.len());
        if start == bytes.len() {
            return count;
        }
        let mut end = start + 1;
        if bytes[start] >= 0x80 {
            let (character, width) = crate::helpers::decode_char(bytes, start);
            end = start + width;
            if !first(character) {
                from = end;
                continue;
            }
        }
        loop {
            end = tail_class.run_end(bytes, end, bytes.len());
            if end == bytes.len() || bytes[end] < 0x80 {
                break;
            }
            let (character, width) = crate::helpers::decode_char(bytes, end);
            if !tail(character) {
                break;
            }
            end += width;
        }
        count += 1;
        from = end;
    }
}

/// Find the first greedy run with a distinct first class and tail class.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn find_class_run(
    bytes: &[u8],
    from: usize,
    first_mask: u128,
    tail_mask: u128,
    first: fn(char) -> bool,
    tail: fn(char) -> bool,
) -> Option<(usize, usize)> {
    let mut at = from;
    let start = loop {
        let byte = *bytes.get(at)?;
        if byte.is_ascii() {
            if (first_mask >> byte) & 1 != 0 {
                break at;
            }
            at += 1;
        } else {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if first(character) {
                break at;
            }
            at += width;
        }
    };
    let mut end = start
        + if bytes[start].is_ascii() {
            1
        } else {
            crate::helpers::decode_char(bytes, start).1
        };
    while let Some(&byte) = bytes.get(end) {
        if byte.is_ascii() {
            if (tail_mask >> byte) & 1 == 0 {
                break;
            }
            end += 1;
        } else {
            let (character, width) = crate::helpers::decode_char(bytes, end);
            if !tail(character) {
                break;
            }
            end += width;
        }
    }
    Some((start, end))
}

/// Test whether a class run can start at or after `from`.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn contains_class_run(
    bytes: &[u8],
    from: usize,
    first_mask: u128,
    first: fn(char) -> bool,
) -> bool {
    let mut at = from;
    while let Some(&byte) = bytes.get(at) {
        if byte.is_ascii() {
            if (first_mask >> byte) & 1 != 0 {
                return true;
            }
            at += 1;
        } else {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if first(character) {
                return true;
            }
            at += width;
        }
    }
    false
}

/// Count class runs joined by separators when each separator is followed by
/// another nonempty run.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_class_segments(
    bytes: &[u8],
    class_mask: u128,
    separator_mask: u128,
    class: fn(char) -> bool,
    separator: fn(char) -> bool,
) -> usize {
    let mut count = 0usize;
    let mut from = 0usize;
    while from < bytes.len() {
        let mut start = from;
        while start < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, start);
            let matches = if character.is_ascii() {
                (class_mask >> character as u8) & 1 != 0
            } else {
                class(character)
            };
            if matches {
                break;
            }
            start += width;
        }
        if start == bytes.len() {
            break;
        }
        let mut end = start;
        loop {
            while end < bytes.len() {
                let (character, width) = crate::helpers::decode_char(bytes, end);
                let matches = if character.is_ascii() {
                    (class_mask >> character as u8) & 1 != 0
                } else {
                    class(character)
                };
                if !matches {
                    break;
                }
                end += width;
            }
            if end == bytes.len() {
                break;
            }
            let (character, separator_width) = crate::helpers::decode_char(bytes, end);
            let is_separator = if character.is_ascii() {
                (separator_mask >> character as u8) & 1 != 0
            } else {
                separator(character)
            };
            if !is_separator {
                break;
            }
            let next = end + separator_width;
            if next == bytes.len() {
                break;
            }
            let (character, _) = crate::helpers::decode_char(bytes, next);
            let starts_run = if character.is_ascii() {
                (class_mask >> character as u8) & 1 != 0
            } else {
                class(character)
            };
            if !starts_run {
                break;
            }
            end = next;
        }
        count += 1;
        from = end;
    }
    count
}

/// Find the first greedy class run joined by valid separators.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn find_class_segments(
    bytes: &[u8],
    from: usize,
    class_mask: u128,
    separator_mask: u128,
    class: fn(char) -> bool,
    separator: fn(char) -> bool,
) -> Option<(usize, usize)> {
    let mut start = from;
    while start < bytes.len() {
        let (character, width) = crate::helpers::decode_char(bytes, start);
        let matches = if character.is_ascii() {
            (class_mask >> character as u8) & 1 != 0
        } else {
            class(character)
        };
        if matches {
            break;
        }
        start += width;
    }
    if start == bytes.len() {
        return None;
    }
    let mut end = start;
    loop {
        while end < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, end);
            let matches = if character.is_ascii() {
                (class_mask >> character as u8) & 1 != 0
            } else {
                class(character)
            };
            if !matches {
                break;
            }
            end += width;
        }
        if end == bytes.len() {
            break;
        }
        let (character, separator_width) = crate::helpers::decode_char(bytes, end);
        let is_separator = if character.is_ascii() {
            (separator_mask >> character as u8) & 1 != 0
        } else {
            separator(character)
        };
        if !is_separator {
            break;
        }
        let next = end + separator_width;
        if next == bytes.len() {
            break;
        }
        let (character, _) = crate::helpers::decode_char(bytes, next);
        let starts_run = if character.is_ascii() {
            (class_mask >> character as u8) & 1 != 0
        } else {
            class(character)
        };
        if !starts_run {
            break;
        }
        end = next;
    }
    Some((start, end))
}

/// Count alternatives consisting of a fixed prefix and a maximal ASCII class run.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_alternate_prefix_class_runs(
    bytes: &[u8],
    prefixes: &[&[u8]],
    finders: &[&Substring],
    class_mask: u128,
) -> usize {
    debug_assert_eq!(prefixes.len(), finders.len());
    if bytes.is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut inline = [None; 4];
    let mut overflow;
    let next = if finders.len() <= inline.len() {
        &mut inline[..finders.len()]
    } else {
        overflow = vec![None; finders.len()];
        overflow.as_mut_slice()
    };
    for (finder, candidate) in finders.iter().zip(next.iter_mut()) {
        *candidate = finder.find(bytes, 0);
    }
    while let Some((branch, start)) = next
        .iter()
        .enumerate()
        .filter_map(|(branch, &start)| start.map(|start| (branch, start)))
        .min_by_key(|&(branch, start)| (start, branch))
    {
        if start == bytes.len() {
            break;
        }
        let prefix = prefixes[branch];
        let mut end = start + prefix.len();
        let field_start = end;
        while bytes
            .get(end)
            .is_some_and(|byte| *byte < 0x80 && (class_mask >> *byte) & 1 != 0)
        {
            end += 1;
        }
        if end > field_start {
            count += 1;
            for (finder, candidate) in finders.iter().zip(next.iter_mut()) {
                // Future hits remain valid, and exhausted streams stay exhausted.
                if candidate.is_some_and(|start| start < end) {
                    *candidate = finder.find(bytes, end);
                }
            }
        } else {
            // Other alternatives can still accept this same start.
            next[branch] = finders[branch].find(bytes, start + 1);
        }
    }
    count
}

/// Count finite literals that share a fixed prefix and one-byte class position.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_common_prefix_class_suffixes(
    bytes: &[u8],
    prefix: &[u8],
    finder: &Substring,
    branches: &[CommonPrefixClassSuffix<'_>],
) -> usize {
    if prefix.is_empty() || branches.is_empty() {
        return 0;
    }
    let mut state = super::super::count_kernel::ForwardCount::new();
    let mut cursor = super::literal_set::LiteralCursor::new(finder.probe);
    while let Some(start) = cursor.find(&finder.finder, bytes, state.from()) {
        let branch_start = start + prefix.len();
        let matched_end = branches.iter().find_map(|branch| {
            (bytes.get(branch_start) == Some(&branch.separator)
                && super::literal_set::short_prefix_matches(
                    &bytes[branch_start + 1..],
                    branch.suffix,
                ))
            .then_some(branch_start + 1 + branch.suffix.len())
        });
        if let Some(end) = matched_end {
            state.accept_nonempty(start, end);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}

/// Count occurrences of `marker` at multiline line starts.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_line_start_byte(bytes: &[u8], marker: u8, terminator: u8) -> usize {
    memchr::memchr_iter(marker, bytes)
        .filter(|&index| index == 0 || bytes[index - 1] == terminator)
        .count()
}

/// Count non-overlapping bounded sequences of ASCII capitalized tokens.
///
/// Each token is `[A-Z][a-z]+\s*`. The classes are disjoint, so the greedy
/// token and repetition boundaries are deterministic and failed short
/// sequences can be skipped without retrying their suffixes.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_capitalized_token_sequences(
    bytes: &[u8],
    min: usize,
    max: usize,
    uppercase: &crate::helpers::RangeScanner,
    lowercase: &crate::helpers::RangeScanner,
) -> usize {
    count_capitalized_token_sequences_impl::<false>(bytes, min, max, uppercase, lowercase, |_| {
        false
    })
}

/// Count bounded ASCII capitalized tokens separated by Unicode whitespace.
///
/// ASCII whitespace is fixed to `\t..=\r` and space. The predicate classifies
/// non-ASCII characters according to the pattern's dialect.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_capitalized_token_sequences_with_whitespace(
    bytes: &[u8],
    min: usize,
    max: usize,
    uppercase: &crate::helpers::RangeScanner,
    lowercase: &crate::helpers::RangeScanner,
    whitespace: fn(char) -> bool,
) -> usize {
    count_capitalized_token_sequences_impl::<true>(
        bytes, min, max, uppercase, lowercase, whitespace,
    )
}

#[inline]
fn count_capitalized_token_sequences_impl<const UNICODE: bool>(
    bytes: &[u8],
    min: usize,
    max: usize,
    uppercase: &crate::helpers::RangeScanner,
    lowercase: &crate::helpers::RangeScanner,
    whitespace: fn(char) -> bool,
) -> usize {
    assert!(
        min > 0 && min <= max,
        "capitalized-token repetition bounds must be nonempty and ordered"
    );

    let mut matches = 0usize;
    let mut from = 0usize;
    while let Some(start) = uppercase.find_pair(lowercase, bytes, from) {
        let mut at = start;
        let mut repetitions = 0usize;
        while repetitions < max
            && bytes.get(at).is_some_and(u8::is_ascii_uppercase)
            && bytes.get(at + 1).is_some_and(u8::is_ascii_lowercase)
        {
            at += 2;
            while bytes.get(at).is_some_and(u8::is_ascii_lowercase) {
                at += 1;
            }
            while let Some(&byte) = bytes.get(at) {
                if byte.is_ascii() {
                    if !matches!(byte, b'\t'..=b'\r' | b' ') {
                        break;
                    }
                    at += 1;
                } else if UNICODE {
                    let (character, width) = crate::helpers::decode_char(bytes, at);
                    if !whitespace(character) {
                        break;
                    }
                    at += width;
                } else {
                    break;
                }
            }
            repetitions += 1;
        }

        if repetitions >= min {
            matches += 1;
        }
        from = at.max(start + 1);
    }
    matches
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Whether `byte` occurs in `bytes` at or after `from`.
#[inline(always)]
#[must_use]
pub fn contains_byte(bytes: &[u8], from: usize, byte: u8) -> bool {
    crate::helpers::simd::memchr(byte, &bytes[from.min(bytes.len())..]).is_some()
}

#[cfg(test)]
mod tests {
    use super::{
        contains_byte, count_alternate_prefix_class_runs, count_capitalized_token_sequences,
    };
    use crate::helpers::RangeScanner;
    use crate::helpers::literal::Substring;
    #[test]
    fn alternate_prefix_streams_preserve_misses_and_future_hits() {
        let prefixes: &[&[u8]] = &[b"alpha", b"omega"];
        let alpha = Substring::new(b"alpha");
        let omega = Substring::new(b"omega");
        let digits = (b'0'..=b'9').fold(0u128, |mask, byte| mask | (1u128 << byte));
        let reference = regex::Regex::new(r"(?:alpha|omega)[0-9]+")
            .expect("test fixture must compile or produce the expected match");
        for repetitions in [0, 1, 16, 256, 4_096] {
            let haystack = format!("{}omega2 alpha omega alpha3", "alpha1".repeat(repetitions));
            assert_eq!(
                count_alternate_prefix_class_runs(
                    haystack.as_bytes(),
                    prefixes,
                    &[&alpha, &omega],
                    digits,
                ),
                reference.find_iter(&haystack).count(),
            );
        }
        for haystack in [
            "",
            "missing",
            "alpha",
            "omega",
            "éalpha1ωomega22",
            "alphaωomega3",
        ] {
            assert_eq!(
                count_alternate_prefix_class_runs(
                    haystack.as_bytes(),
                    prefixes,
                    &[&alpha, &omega],
                    digits,
                ),
                reference.find_iter(haystack).count(),
            );
        }
    }

    #[test]
    fn alternate_prefix_streams_preserve_overlap_and_priority() {
        let digits = (b'0'..=b'9').fold(0u128, |mask, byte| mask | (1u128 << byte));
        for (prefixes, pattern) in [
            ([b"a".as_slice(), b"aa"], r"(?:a|aa)[0-9]+"),
            ([b"a1a".as_slice(), b"a"], r"(?:a1a|a)[0-9]+"),
            ([b"a".as_slice(), b"a1a"], r"(?:a|a1a)[0-9]+"),
            ([b"aa".as_slice(), b"a"], r"(?:aa|a)[0-9]+"),
        ] {
            let first = Substring::new(prefixes[0]);
            let second = Substring::new(prefixes[1]);
            let reference = regex::Regex::new(pattern)
                .expect("test fixture must compile or produce the expected match");
            for haystack in ["", "aa1", "aaa1aa2", "a1a1a1", "a1aaa2a", "éaaa1"] {
                assert_eq!(
                    count_alternate_prefix_class_runs(
                        haystack.as_bytes(),
                        &prefixes,
                        &[&first, &second],
                        digits,
                    ),
                    reference.find_iter(haystack).count(),
                    "{pattern}: {haystack}",
                );
            }
        }
        let empty = Substring::new(b"");
        assert_eq!(
            count_alternate_prefix_class_runs(b"12x34", &[b""], &[&empty], digits),
            2,
        );
        let prefixes: &[&[u8]] = &[b"alpha", b"omega", b"delta", b"gamma", b"theta"];
        let finders = [
            Substring::new(b"alpha"),
            Substring::new(b"omega"),
            Substring::new(b"delta"),
            Substring::new(b"gamma"),
            Substring::new(b"theta"),
        ];
        assert_eq!(
            count_alternate_prefix_class_runs(
                b"alpha1omega2delta3gamma4",
                prefixes,
                &finders.each_ref(),
                digits,
            ),
            4,
        );
    }

    #[test]
    fn capitalized_token_sequences_preserve_bounded_greedy_counts() {
        let uppercase = RangeScanner::new(&[(b'A', b'Z')], false);
        let lowercase = RangeScanner::new(&[(b'a', b'z')], false);
        let count = |bytes: &[u8], min, max| {
            count_capitalized_token_sequences(bytes, min, max, &uppercase, &lowercase)
        };
        let tokens = |n: usize| "Aa".repeat(n);

        assert_eq!(count(tokens(10).as_bytes(), 10, 100), 1);
        assert_eq!(count(format!("{} \n\t", tokens(10)).as_bytes(), 10, 100), 1);
        assert_eq!(count(tokens(19).as_bytes(), 10, 10), 1);
        assert_eq!(count(tokens(20).as_bytes(), 10, 10), 2);
        assert_eq!(
            count(format!("{}!{} ", tokens(9), tokens(10)).as_bytes(), 10, 100),
            1
        );
        assert_eq!(
            count(
                format!("Broken X! {}é{}", tokens(10), tokens(9)).as_bytes(),
                10,
                100
            ),
            1
        );
    }

    #[test]
    fn contains_byte_finds_presence_and_absence() {
        assert!(contains_byte(b"abc", 0, b'b'));
        assert!(!contains_byte(b"abc", 2, b'b'));
        assert!(!contains_byte(b"abc", 0, b'x'));
    }
}
