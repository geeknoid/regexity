use super::prefix_candidates::PrefixCandidates;
use super::substring::ShortCompare;
use super::{BoundaryFixedClassBranch, Substring, find_literal};
use crate::helpers::simd::{
    ClassProbeScanner, FixedByteSetMatches, FixedByteSetScanner, ascii_mask_prefix_len,
};
use alloc::vec;
use core::cell::OnceCell;

/// Count a fixed prefix followed by an optional byte, suffix, and nonempty tail.
///
/// With `suffix_finder`, the scan searches for the suffix instead, which is
/// the better plan when the suffix is the rarer literal.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_fixed_prefix_tails(
    bytes: &[u8],
    finder: &Substring,
    prefix_len: usize,
    optional: Option<u8>,
    suffix: &[u8],
    suffix_finder: Option<&Substring>,
    whitespace: Option<fn(char) -> bool>,
    excluded: u8,
) -> usize {
    let tail_end = |mut at: usize| {
        if let Some(is_whitespace) = whitespace {
            while at < bytes.len() {
                let byte = bytes[at];
                if byte < 0x80 {
                    if is_whitespace(byte as char) {
                        break;
                    }
                    at += 1;
                } else {
                    let (character, width) = crate::helpers::decode_char(bytes, at);
                    if is_whitespace(character) {
                        break;
                    }
                    at += width;
                }
            }
            at
        } else {
            crate::helpers::simd::memchr(excluded, &bytes[at..])
                .map_or(bytes.len(), |found| at + found)
        }
    };
    if let Some(suffix_finder) = suffix_finder {
        return tails_after_suffixes(
            bytes,
            finder.needle(),
            optional,
            suffix.len(),
            suffix_finder,
            tail_end,
        );
    }
    let mut count = 0;
    let mut from = 0;
    let mut candidates = PrefixCandidates::with_finder(bytes, finder);
    while let Some(start) = candidates.find(from) {
        let mut at = start + prefix_len;
        if optional.is_some_and(|byte| bytes.get(at) == Some(&byte)) {
            at += 1;
        }
        if !bytes[at..].starts_with_short(suffix) {
            from = start + 1;
            continue;
        }
        at += suffix.len();
        let end = tail_end(at);
        if end == at {
            from = start + 1;
            continue;
        }
        count += 1;
        from = end;
    }
    count
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// [`count_fixed_prefix_tails`] by a search for its nonempty suffix, reading
/// the prefix back from each occurrence.
///
/// The optional byte differs from the suffix's first byte, so a match's
/// suffix begins right after the optional byte when that byte is there, and
/// right after the prefix otherwise. A suffix occurrence thus has at most two
/// starts, which are tried leftmost first, and a later start never has an
/// earlier suffix, so the occurrences come in the order of the starts.
#[inline(always)]
fn tails_after_suffixes(
    bytes: &[u8],
    prefix: &[u8],
    optional: Option<u8>,
    suffix_len: usize,
    suffix_finder: &Substring,
    tail_end: impl Fn(usize) -> usize,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    let mut search = prefix.len();
    while let Some(at) = suffix_finder.find(bytes, search) {
        search = at + 1;
        let prefix_ends_at =
            |end: usize| end >= from + prefix.len() && bytes[end - prefix.len()..end] == *prefix;
        let after_optional = optional.is_some_and(|byte| {
            at > prefix.len() && bytes[at - 1] == byte && prefix_ends_at(at - 1)
        });
        if !after_optional && !prefix_ends_at(at) {
            continue;
        }
        let tail = at + suffix_len;
        let end = tail_end(tail);
        if end == tail {
            continue;
        }
        count += 1;
        from = end;
        search = end + prefix.len();
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
#[expect(
    clippy::type_complexity,
    reason = "this private tuple bundles the dependent components of one generated plan or scanner"
)]
/// Count fixed routes with either an optional byte or one maximal class field.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_routes(
    bytes: &[u8],
    finder: &Substring,
    prefix_len: usize,
    optional: Option<u8>,
    optional_dot_tail: Option<(u8, Option<u8>)>,
    field: Option<(u128, fn(char) -> bool)>,
    endings: &[(u8, &[u8])],
    terminator: u8,
) -> usize {
    let ending_at = |at: usize| {
        if endings.is_empty() {
            Some(at)
        } else {
            endings.iter().find_map(|(kind, suffix)| match kind {
                0 => bytes[at..]
                    .starts_with_short(suffix)
                    .then_some(at + suffix.len()),
                1 => (at == bytes.len()).then_some(at),
                2 => crate::helpers::is_end_z(bytes, at, terminator).then_some(at),
                _ => None,
            })
        }
    };
    let mut count = 0usize;
    let mut from = 0usize;
    let mut candidates = PrefixCandidates::with_finder(bytes, finder);
    while let Some(start) = candidates.find(from) {
        let mut at = start + prefix_len;
        if let Some(optional) = optional {
            if bytes.get(at) == Some(&optional) {
                at += 1;
            }
        } else if let Some((opener, excluded)) = optional_dot_tail {
            let present = (bytes.get(at) == Some(&opener)).then(|| {
                let body_start = at + 1;
                excluded.map_or(bytes.len(), |excluded| {
                    crate::helpers::simd::memchr(excluded, &bytes[body_start..])
                        .map_or(bytes.len(), |offset| body_start + offset)
                })
            });
            let end = present.and_then(&ending_at).or_else(|| ending_at(at));
            if let Some(end) = end {
                count += 1;
                from = end;
            } else {
                from = start + 1;
            }
            continue;
        } else if let Some((ascii_mask, predicate)) = field {
            let field_start = at;
            while at < bytes.len() {
                let byte = bytes[at];
                if byte < 0x80 {
                    if (ascii_mask >> byte) & 1 == 0 {
                        break;
                    }
                    at += 1;
                } else {
                    let (character, width) = crate::helpers::decode_char(bytes, at);
                    if !predicate(character) {
                        break;
                    }
                    at += width;
                }
            }
            if at == field_start {
                from = start + 1;
                continue;
            }
        }

        let end = ending_at(at);
        if let Some(end) = end {
            count += 1;
            from = end;
        } else {
            from = start + 1;
        }
    }
    count
}

/// Count two maximal Unicode fields separated and followed by fixed literals.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_two_fixed_unicode_fields<F>(
    bytes: &[u8],
    finder: &Substring,
    opener_len: usize,
    middle: &[u8],
    suffix: &[u8],
    accepts: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    fn consume<F>(bytes: &[u8], mut at: usize, accepts: &F) -> usize
    where
        F: Fn(char) -> bool,
    {
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !accepts(character) {
                break;
            }
            at += width;
        }
        at
    }

    let mut count = 0;
    let mut from = 0;
    while let Some(start) = finder.find_with_probe(bytes, from) {
        let first_start = start + opener_len;
        let first_end = consume(bytes, first_start, &accepts);
        if first_end == first_start || !bytes[first_end..].starts_with_short(middle) {
            from = start + 1;
            continue;
        }
        let second_start = first_end + middle.len();
        let second_end = consume(bytes, second_start, &accepts);
        if second_end == second_start || !bytes[second_end..].starts_with_short(suffix) {
            from = start + 1;
            continue;
        }
        count += 1;
        from = second_end + suffix.len();
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count fixed-width class branches surrounded by dialect-specific boundaries.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_boundary_fixed_class_branches(
    bytes: &[u8],
    first: &crate::helpers::RangeScanner,
    second: &crate::helpers::RangeScanner,
    branches: &[BoundaryFixedClassBranch<'_>],
    width: usize,
    start_boundary: impl Fn(&[u8], usize) -> bool,
    end_boundary: impl Fn(&[u8], usize) -> bool,
    skip_word: bool,
    ascii_word_mask: u128,
    word: fn(char) -> bool,
    utf8: bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some(start) = first.find_pair(second, bytes, from) {
        let at_start_boundary = start_boundary(bytes, start);
        if at_start_boundary {
            let end = start + width;
            if end <= bytes.len()
                && end_boundary(bytes, end)
                && branches.iter().any(|branch| {
                    bytes[start..].starts_with_short(branch.prefix)
                        && branch
                            .suffix_masks
                            .iter()
                            .enumerate()
                            .all(|(offset, mask)| {
                                let byte = bytes[start + branch.prefix.len() + offset];
                                byte < 0x80 && (mask >> byte) & 1 != 0
                            })
                })
            {
                count += 1;
                from = end;
                continue;
            }
        }
        if at_start_boundary && skip_word {
            let mut next = start + 1;
            while next < bytes.len() {
                let byte = bytes[next];
                if byte < 0x80 {
                    if (ascii_word_mask >> byte) & 1 == 0 {
                        break;
                    }
                    next += 1;
                } else {
                    if !utf8 {
                        break;
                    }
                    let (character, width) = crate::helpers::decode_char(bytes, next);
                    if !word(character) {
                        break;
                    }
                    next += width;
                }
            }
            from = next;
        } else {
            from = start + 1;
        }
    }
    count
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count a fixed-command record made from whitespace-separated token fields,
/// quoted and parenthesized delimiter-excluding fields, and an optional final
/// bracketed field.
#[doc(hidden)]
#[inline]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_fixed_command_record(
    bytes: &[u8],
    command: &[u8],
    finder: &Substring,
    token_prefix: &[u8],
    whitespace_bounds: &[(u32, u32); 5],
    quote: u8,
    group_open: u8,
    group_separator: u8,
    group_close: u8,
    optional_open: u8,
    optional_close: u8,
    is_whitespace: impl Fn(char) -> bool,
    dot_matches: impl Fn(char) -> bool,
    is_end: impl Fn(usize) -> bool,
) -> usize {
    #[inline]
    fn scalar(bytes: &[u8], at: usize) -> Option<(char, usize)> {
        (at < bytes.len()).then(|| {
            if bytes[at] < 0x80 {
                (bytes[at] as char, at + 1)
            } else {
                let (character, width) = super::super::unicode::decode_char(bytes, at);
                (character, at + width)
            }
        })
    }

    #[inline]
    fn consume(
        bytes: &[u8],
        mut at: usize,
        bounds: (u32, u32),
        predicate: &impl Fn(char) -> bool,
    ) -> Option<usize> {
        let mut count = 0u32;
        while count < bounds.1 {
            let Some((character, next)) = scalar(bytes, at) else {
                break;
            };
            if !predicate(character) {
                break;
            }
            at = next;
            count += 1;
        }
        (count >= bounds.0).then_some(at)
    }

    let Some(&first) = command.first() else {
        return 0;
    };
    let mut from = 0usize;
    let mut dense = false;
    let mut misses = 0usize;
    while from < bytes.len() {
        let start = if dense {
            let mut candidate = from;
            while candidate < bytes.len()
                && (bytes[candidate] != first || !bytes[candidate..].starts_with_short(command))
            {
                candidate += 1;
            }
            candidate
        } else {
            finder.find(bytes, from).unwrap_or(bytes.len())
        };
        if start == bytes.len() {
            return 0;
        }
        dense = start - from < 64;
        let mut at = start + command.len();

        let Some(next) = consume(bytes, at, whitespace_bounds[0], &is_whitespace) else {
            misses += 1;
            if misses == 4 && bytes.len().saturating_sub(at) >= 256 {
                let tail = &bytes[at..];
                if crate::helpers::simd::memchr(quote, tail).is_none()
                    || crate::helpers::simd::memchr(group_open, tail).is_none()
                    || crate::helpers::simd::memchr(group_close, tail).is_none()
                {
                    return 0;
                }
            }
            from = start + 1;
            continue;
        };
        at = next;
        if !bytes
            .get(at..)
            .is_some_and(|tail| tail.starts_with_short(token_prefix))
        {
            from = start + 1;
            continue;
        }
        at += token_prefix.len();
        let Some(next) = consume(bytes, at, (1, u32::MAX), &|ch| !is_whitespace(ch)) else {
            from = start + 1;
            continue;
        };
        let Some(next) = consume(bytes, next, whitespace_bounds[1], &is_whitespace) else {
            from = start + 1;
            continue;
        };
        at = next;

        if bytes.get(at) != Some(&quote) {
            from = start + 1;
            continue;
        }
        let body = at + 1;
        let Some(offset) = crate::helpers::simd::memchr(quote, &bytes[body..]) else {
            return 0;
        };
        let close = body + offset;
        if close == body {
            from = start + 1;
            continue;
        }
        let Some(next) = consume(bytes, close + 1, whitespace_bounds[2], &is_whitespace) else {
            from = start + 1;
            continue;
        };
        at = next;

        if bytes.get(at) != Some(&group_open) {
            from = start + 1;
            continue;
        }
        let Some(next) = consume(bytes, at + 1, (1, u32::MAX), &|ch| !is_whitespace(ch)) else {
            from = start + 1;
            continue;
        };
        let Some(next) = consume(bytes, next, whitespace_bounds[3], &is_whitespace) else {
            from = start + 1;
            continue;
        };
        let Some(separator_offset) = crate::helpers::simd::memchr(group_separator, &bytes[next..])
        else {
            return 0;
        };
        let separator = next + separator_offset;
        if separator == next {
            from = start + 1;
            continue;
        }
        let right = separator + 1;
        let Some(close_offset) = crate::helpers::simd::memchr(group_close, &bytes[right..]) else {
            return 0;
        };
        let close = right + close_offset;
        if close == right {
            from = start + 1;
            continue;
        }
        let Some(next) = consume(bytes, close + 1, whitespace_bounds[4], &is_whitespace) else {
            from = start + 1;
            continue;
        };
        let Some(mut tail) = consume(bytes, next, (1, u32::MAX), &|ch| !is_whitespace(ch)) else {
            from = start + 1;
            continue;
        };
        while tail < bytes.len() && bytes[tail] != optional_open {
            tail = scalar(bytes, tail).map_or(bytes.len(), |(_, next)| next);
        }
        if is_end(tail) {
            return 1;
        }
        if bytes.get(tail) != Some(&optional_open) {
            from = start + 1;
            continue;
        }
        let content = tail + 1;
        let Some(close) = crate::helpers::simd::memrchr(optional_close, &bytes[content..])
            .map(|offset| content + offset)
        else {
            return 0;
        };
        if close == content || !is_end(close + 1) {
            from = start + 1;
            continue;
        }
        let mut content_at = content;
        let mut valid = true;
        while content_at < close {
            let Some((character, next)) = scalar(bytes, content_at) else {
                valid = false;
                break;
            };
            if !dot_matches(character) {
                valid = false;
                break;
            }
            content_at = next;
        }
        if valid {
            return 1;
        }
        from = start + 1;
    }
    0
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count a fixed-marker record with ASCII fields, an optional bracketed field,
/// and a required nonempty tail ending at a final anchor.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_fixed_marker_record(
    bytes: &[u8],
    finder: &Substring,
    mut marker: usize,
    marker_len: usize,
    opener: u8,
    type_mask: u128,
    field_separator: u8,
    optional_open: u8,
    optional_mask: u128,
    optional_close: u8,
    identifier_first_mask: u128,
    identifier_rest_mask: u128,
    message_separator: u8,
    tail_floor: usize,
    anchor_end: usize,
    is_whitespace: impl Fn(char) -> bool,
) -> usize {
    #[inline]
    fn in_mask(byte: u8, mask: u128) -> bool {
        byte < 0x80 && ((mask >> byte) & 1) != 0
    }

    #[inline]
    fn scalar(bytes: &[u8], at: usize) -> Option<(char, usize)> {
        (at < bytes.len()).then(|| {
            if bytes[at] < 0x80 {
                (bytes[at] as char, at + 1)
            } else {
                let (character, width) = super::super::unicode::decode_char(bytes, at);
                (character, at + width)
            }
        })
    }

    #[inline]
    fn consume_whitespace(
        bytes: &[u8],
        mut at: usize,
        is_whitespace: &impl Fn(char) -> bool,
    ) -> usize {
        while let Some((character, next)) = scalar(bytes, at) {
            if !is_whitespace(character) {
                break;
            }
            at = next;
        }
        at
    }

    loop {
        let mut record_start = marker;
        while record_start > 0 {
            let previous = super::super::unicode::prev_pos(bytes, record_start, true);
            let (character, _) = super::super::unicode::decode_char(bytes, previous);
            if !is_whitespace(character) {
                break;
            }
            record_start = previous;
        }
        if record_start == 0 || bytes[record_start - 1] != opener {
            let Some(next) = finder.find(bytes, marker + 1) else {
                return 0;
            };
            marker = next;
            continue;
        }

        let mut at = marker + marker_len;
        let type_start = at;
        while bytes.get(at).is_some_and(|byte| in_mask(*byte, type_mask)) {
            at += 1;
        }
        if at == type_start || bytes.get(at) != Some(&field_separator) {
            let Some(next) = finder.find(bytes, marker + 1) else {
                return 0;
            };
            marker = next;
            continue;
        }
        at = consume_whitespace(bytes, at + 1, &is_whitespace);

        if bytes.get(at) == Some(&optional_open) {
            let field = at + 1;
            at = field;
            while bytes
                .get(at)
                .is_some_and(|byte| in_mask(*byte, optional_mask))
            {
                at += 1;
            }
            if at == field || bytes.get(at) != Some(&optional_close) {
                let Some(next) = finder.find(bytes, marker + 1) else {
                    return 0;
                };
                marker = next;
                continue;
            }
            at = consume_whitespace(bytes, at + 1, &is_whitespace);
        }

        let Some(&first) = bytes.get(at) else {
            return 0;
        };
        if !in_mask(first, identifier_first_mask) {
            let Some(next) = finder.find(bytes, marker + 1) else {
                return 0;
            };
            marker = next;
            continue;
        }
        at += 1;
        let rest = at;
        while bytes
            .get(at)
            .is_some_and(|byte| in_mask(*byte, identifier_rest_mask))
        {
            at += 1;
        }
        if at == rest || bytes.get(at) != Some(&message_separator) {
            let Some(next) = finder.find(bytes, marker + 1) else {
                return 0;
            };
            marker = next;
            continue;
        }

        let whitespace_start = at + 1;
        let whitespace_end = consume_whitespace(bytes, whitespace_start, &is_whitespace);
        let valid = if whitespace_end < anchor_end {
            whitespace_end >= tail_floor
        } else {
            whitespace_start.max(tail_floor) < anchor_end
        };
        if valid {
            return 1;
        }
        let Some(next) = finder.find(bytes, marker + 1) else {
            return 0;
        };
        marker = next;
    }
}

/// One literal-prefix plus ASCII-class-tail branch for structural counting.
#[doc(hidden)]
#[derive(Debug)]
pub struct PrefixedClassTail {
    /// Literal bytes required at the candidate start.
    pub prefix: &'static [u8],
    /// ASCII membership mask for each tail byte.
    pub class_mask: u128,
    /// Minimum tail width.
    pub min: usize,
    /// Maximum tail width.
    pub max: usize,
    /// Literal required after the greedy class tail.
    pub terminator: &'static [u8],
    /// ASCII membership mask for the byte after the first prefix byte, or
    /// every bit when any byte or the end of the input can follow.
    pub follow: u128,
}

/// One deterministic piece after a fixed opener.
#[doc(hidden)]
#[derive(Debug)]
pub enum FixedFieldPiece {
    /// Exact literal bytes.
    Literal(&'static [u8]),
    /// Greedy Unicode character-class run with an ASCII fast path.
    Run {
        /// Membership mask for ASCII bytes.
        ascii_mask: u128,
        /// Whether every matching scalar is ASCII.
        ascii_only: bool,
        /// Minimum width.
        min: usize,
        /// Maximum width.
        max: usize,
        /// Full scalar predicate.
        predicate: fn(char) -> bool,
    },
}

/// One ordered fixed-opener deterministic field branch.
#[doc(hidden)]
#[derive(Debug)]
pub struct FixedFieldBranch {
    /// Pieces in forward matching order.
    pub pieces: &'static [FixedFieldPiece],
    /// Literal piece used to find candidates.
    pub anchor_piece: usize,
}

/// One piece in an ASCII-only deterministic field sequence.
#[doc(hidden)]
#[derive(Debug)]
pub enum FixedAsciiFieldPiece {
    /// Exact literal bytes.
    Literal(&'static [u8]),
    /// Greedy ASCII class run.
    Run {
        /// Membership mask for matching bytes.
        mask: u128,
        /// Minimum width.
        min: usize,
        /// Maximum width.
        max: usize,
    },
}

#[inline]
pub(super) fn find_fixed_prefix(
    bytes: &[u8],
    from: usize,
    prefix: &'static [u8],
    finder: &crate::OnceLock<Substring>,
) -> Option<usize> {
    match prefix {
        [byte] => {
            crate::helpers::simd::memchr(*byte, bytes.get(from..)?).map(|offset| from + offset)
        }
        _ => finder
            .get_or_init(|| Substring::new_fixed_prefix(prefix))
            .find_with_probe(bytes, from),
    }
}

#[expect(
    clippy::inline_always,
    reason = "short fixed-literal scan must inline into the field-sequence loop"
)]
#[inline(always)]
fn fixed_literal_find(bytes: &[u8], from: usize, literal: &[u8]) -> Option<usize> {
    let tail = bytes.get(from..)?;
    if let &[byte] = literal {
        return crate::helpers::simd::memchr(byte, tail).map(|rel| from + rel);
    }
    if tail.len() <= 128 {
        let max_rel = tail.len().checked_sub(literal.len())?;
        let first = literal[0];
        if tail.len() < 16 {
            for pos in 0..=max_rel {
                if tail[pos] == first && tail[pos..].starts_with_short(literal) {
                    return Some(from + pos);
                }
            }
            return None;
        }
        if max_rel < 64 {
            let mut mask = crate::helpers::simd::byte_set_window([first], tail, 0);
            if max_rel < 63 {
                mask &= (1u64 << (max_rel + 1)) - 1;
            }
            while mask != 0 {
                let hit = mask.trailing_zeros() as usize;
                mask &= mask - 1;
                if tail[hit..].starts_with_short(literal) {
                    return Some(from + hit);
                }
            }
            return None;
        }
        let mut chunk_start = 0usize;
        while chunk_start <= max_rel {
            let mut mask = crate::helpers::simd::byte_set_window([first], tail, chunk_start);
            let remaining = max_rel - chunk_start;
            if remaining < 63 {
                mask &= (1u64 << (remaining + 1)) - 1;
            }
            while mask != 0 {
                let hit = chunk_start + mask.trailing_zeros() as usize;
                mask &= mask - 1;
                if tail[hit..].starts_with_short(literal) {
                    return Some(from + hit);
                }
            }
            chunk_start += 64;
        }
        return None;
    }
    find_literal(tail, literal).map(|rel| from + rel)
}

#[expect(
    clippy::inline_always,
    reason = "tiny wrapper over fixed_literal_find used in short-haystack absence checks"
)]
#[inline(always)]
fn fixed_literal_present(bytes: &[u8], from: usize, literal: &[u8]) -> bool {
    fixed_literal_find(bytes, from, literal).is_some()
}

/// Count deterministic ASCII field sequences after a fixed opener.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_ascii_field_sequences(
    bytes: &[u8],
    prefix: &'static [u8],
    pieces: &[FixedAsciiFieldPiece],
    finder: &crate::OnceLock<Substring>,
) -> usize {
    if bytes.len() < prefix.len() {
        return 0;
    }
    let Some(mut start) = find_fixed_prefix(bytes, 0, prefix, finder) else {
        return 0;
    };
    // Absence guards pay for themselves only over a long tail. A short tail
    // is cheaper to try candidate by candidate.
    if bytes.len() - start >= 64
        && let Some(required) = pieces
            .iter()
            .filter_map(|piece| match piece {
                FixedAsciiFieldPiece::Literal(literal) => Some(*literal),
                FixedAsciiFieldPiece::Run { .. } => None,
            })
            .max_by_key(|literal| literal.len())
        && !fixed_literal_present(bytes, start + prefix.len(), required)
    {
        return 0;
    }
    let mut count = 0usize;
    let mut from: usize;
    loop {
        let mut at = start + prefix.len();
        let mut matched = true;
        for piece in pieces {
            match piece {
                FixedAsciiFieldPiece::Literal(literal) => {
                    if !bytes
                        .get(at..)
                        .is_some_and(|tail| tail.starts_with_short(literal))
                    {
                        matched = false;
                        break;
                    }
                    at += literal.len();
                }
                FixedAsciiFieldPiece::Run { mask, min, max } => {
                    let begin = at;
                    while at < bytes.len()
                        && at - begin < *max
                        && bytes[at] < 0x80
                        && (mask >> bytes[at]) & 1 != 0
                    {
                        at += 1;
                    }
                    if at - begin < *min {
                        matched = false;
                        break;
                    }
                }
            }
        }
        if matched {
            count += 1;
            from = at;
        } else {
            from = start + 1;
        }
        let Some(next) = find_fixed_prefix(bytes, from, prefix, finder) else {
            break;
        };
        start = next;
    }
    count
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count greedy Unicode field sequences after a fixed opener.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_field_sequence(
    bytes: &[u8],
    prefix: &'static [u8],
    pieces: &[FixedFieldPiece],
    finder: &crate::OnceLock<Substring>,
) -> usize {
    fn sequence_end(bytes: &[u8], mut at: usize, mut pieces: &[FixedFieldPiece]) -> Option<usize> {
        fn run_disjoint_from_rest(
            ascii_mask: u128,
            ascii_only: bool,
            rest: &[FixedFieldPiece],
        ) -> bool {
            for piece in rest {
                match piece {
                    FixedFieldPiece::Literal(literal) => {
                        let Some(&first) = literal.first() else {
                            continue;
                        };
                        return if first < 0x80 {
                            (ascii_mask >> first) & 1 == 0
                        } else {
                            ascii_only
                        };
                    }
                    FixedFieldPiece::Run {
                        ascii_mask: next_mask,
                        ascii_only: next_ascii_only,
                        min: next_min,
                        ..
                    } => {
                        if (ascii_mask & next_mask) != 0 || (!ascii_only && !next_ascii_only) {
                            return false;
                        }
                        if *next_min > 0 {
                            return true;
                        }
                    }
                }
            }
            false
        }
        loop {
            let Some((piece, rest)) = pieces.split_first() else {
                return Some(at);
            };
            match piece {
                FixedFieldPiece::Literal(literal) => {
                    let tail = bytes.get(at..)?;
                    if !tail.starts_with_short(literal) {
                        return None;
                    }
                    at += literal.len();
                    pieces = rest;
                }
                FixedFieldPiece::Run {
                    ascii_mask: u128::MAX,
                    ..
                } => return any_ascii_run_end(bytes, at, pieces),
                FixedFieldPiece::Run {
                    ascii_mask,
                    ascii_only,
                    min: 1,
                    max: 1,
                    predicate,
                } => {
                    let byte = *bytes.get(at)?;
                    if byte < 0x80 {
                        if !super::super::count_kernel::in_ascii_mask(*ascii_mask, byte) {
                            return None;
                        }
                        at += 1;
                    } else {
                        if *ascii_only {
                            return None;
                        }
                        let (character, width) = super::super::unicode::decode_char(bytes, at);
                        if !predicate(character) {
                            return None;
                        }
                        at += width;
                    }
                    pieces = rest;
                }
                FixedFieldPiece::Run {
                    ascii_mask,
                    ascii_only,
                    min,
                    max,
                    predicate,
                } => {
                    if at >= bytes.len() {
                        if *min > 0 {
                            return None;
                        }
                        pieces = rest;
                        continue;
                    }
                    let first_byte = bytes[at];
                    if first_byte < 0x80
                        && !super::super::count_kernel::in_ascii_mask(*ascii_mask, first_byte)
                    {
                        if *min > 0 {
                            return None;
                        }
                        pieces = rest;
                        continue;
                    }
                    let (end, count) = super::super::count_kernel::forward_field_end(
                        bytes,
                        at,
                        super::super::count_kernel::FieldDescriptor {
                            ascii_mask: *ascii_mask,
                            ascii_only: *ascii_only,
                            min: *min,
                            max: *max,
                            predicate: *predicate,
                        },
                    )?;
                    if count == *min
                        || rest.is_empty()
                        || run_disjoint_from_rest(*ascii_mask, *ascii_only, rest)
                    {
                        at = end;
                        pieces = rest;
                        continue;
                    }
                    let rest_needs_byte = rest.iter().any(|p| match p {
                        FixedFieldPiece::Literal(l) => !l.is_empty(),
                        FixedFieldPiece::Run { min, .. } => *min > 0,
                    });
                    let skip_full = match rest {
                        [FixedFieldPiece::Literal(lit), ..] if !lit.is_empty() => !bytes
                            .get(end..)
                            .is_some_and(|tail| tail.starts_with_short(lit)),
                        [
                            FixedFieldPiece::Run {
                                ascii_mask: b_mask,
                                min,
                                ..
                            },
                            ..,
                        ] if *min > 0 => bytes.get(end).is_none_or(|&b| {
                            b < 0x80 && !super::super::count_kernel::in_ascii_mask(*b_mask, b)
                        }),
                        [
                            FixedFieldPiece::Run {
                                ascii_mask: b_mask,
                                min: 0,
                                ..
                            },
                            FixedFieldPiece::Literal(lit),
                            ..,
                        ] if !lit.is_empty() => bytes.get(end..).is_none_or(|tail| {
                            tail.first().is_none_or(|&b| {
                                b < 0x80
                                    && !super::super::count_kernel::in_ascii_mask(*b_mask, b)
                                    && !tail.starts_with_short(lit)
                            })
                        }),
                        _ => false,
                    };
                    if !skip_full
                        && (end < bytes.len() || !rest_needs_byte)
                        && let Some(matched_end) = sequence_end(bytes, end, rest)
                    {
                        return Some(matched_end);
                    }
                    // When a short greedy run can only shorten across a few
                    // ASCII bytes, reject impossible follow-ups inline instead
                    // of entering the outlined backtracker.
                    let byte_counted = *ascii_only || count == end - at;
                    if byte_counted && end - at <= 32 {
                        let min_pos = at + *min;
                        let cant_backtrack = match rest {
                            [FixedFieldPiece::Literal(lit), ..]
                                if !lit.is_empty() && end - at <= 8 =>
                            {
                                let first = lit[0];
                                !bytes[min_pos..end].contains(&first)
                            }
                            [
                                FixedFieldPiece::Run {
                                    ascii_mask: b_mask,
                                    min: b_min,
                                    max: b_max,
                                    ..
                                },
                                FixedFieldPiece::Literal(lit),
                                after @ ..,
                            ] if *b_min <= 1 && !lit.is_empty() => {
                                let first = lit[0];
                                if *b_min == 0 {
                                    end - at <= 8
                                        && if *b_max == usize::MAX {
                                            !bytes[min_pos..end].contains(&first)
                                        } else {
                                            !bytes[min_pos..end].iter().any(|&b| {
                                                b == first
                                                    || b >= 0x80
                                                    || super::super::count_kernel::in_ascii_mask(
                                                        *b_mask, b,
                                                    )
                                            })
                                        }
                                } else {
                                    let b_extends_past = bytes.get(end).is_some_and(|&b| {
                                        b >= 0x80
                                            || super::super::count_kernel::in_ascii_mask(*b_mask, b)
                                    });
                                    if b_extends_past {
                                        end - at <= 8
                                            && !bytes[min_pos..end].iter().any(|&b| {
                                                b >= 0x80
                                                    || super::super::count_kernel::in_ascii_mask(
                                                        *b_mask, b,
                                                    )
                                            })
                                    } else {
                                        let lo = min_pos + 1;
                                        let max_p = end.min(bytes.len().saturating_sub(lit.len()));
                                        if lo <= max_p {
                                            let mut mask = super::super::simd::byte_mask_short(
                                                first,
                                                &bytes[lo..=max_p],
                                            );
                                            let mut any_candidate = false;
                                            while mask != 0 {
                                                let rel = mask.trailing_zeros() as usize;
                                                mask &= mask - 1;
                                                let p = lo + rel;
                                                if (lit.len() == 1
                                                    || bytes[p..].starts_with_short(lit))
                                                    && !unit_fields_reject(
                                                        bytes,
                                                        p + lit.len(),
                                                        after,
                                                    )
                                                {
                                                    any_candidate = true;
                                                    break;
                                                }
                                            }
                                            !any_candidate
                                        } else {
                                            true
                                        }
                                    }
                                }
                            }
                            _ => false,
                        };
                        if cant_backtrack {
                            return None;
                        }
                    }
                    return backtrack(bytes, at, end, count, pieces);
                }
            }
        }
    }

    /// Matches a leading run that accepts every ASCII byte. It is separate so
    /// that the common run path does not spill its field before the check.
    #[inline(never)]
    fn any_ascii_run_end(bytes: &[u8], at: usize, pieces: &[FixedFieldPiece]) -> Option<usize> {
        let [
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only,
                min,
                max,
                predicate,
            },
            rest @ ..,
        ] = pieces
        else {
            return None;
        };
        let (end, count) = super::super::count_kernel::forward_any_ascii_field_end(
            bytes,
            at,
            super::super::count_kernel::FieldDescriptor {
                ascii_mask: *ascii_mask,
                ascii_only: *ascii_only,
                min: *min,
                max: *max,
                predicate: *predicate,
            },
        )?;
        if let Some(matched_end) = sequence_end(bytes, end, rest) {
            return Some(matched_end);
        }
        if count == *min {
            return None;
        }
        backtrack(bytes, at, end, count, pieces)
    }

    /// Shortens the greedy run that starts `pieces` until the rest matches.
    /// When a literal follows the run, it can start only at its first byte,
    /// so the search jumps between those bytes instead of trying every
    /// shorter run.
    #[inline(never)]
    fn backtrack(
        bytes: &[u8],
        at: usize,
        mut end: usize,
        mut count: usize,
        pieces: &[FixedFieldPiece],
    ) -> Option<usize> {
        let [
            FixedFieldPiece::Run {
                min, ascii_only, ..
            },
            rest @ ..,
        ] = pieces
        else {
            return None;
        };
        #[inline]
        fn rfind_byte(bytes: &[u8], at: usize, limit: usize, needle: u8) -> Option<usize> {
            crate::helpers::simd::memrchr(needle, &bytes[at..limit]).map(|rel| at + rel)
        }
        let (min, byte_counted) = (*min, *ascii_only || count == end - at);
        if let [FixedFieldPiece::Literal(literal), after @ ..] = rest
            && let Some(&first) = literal.first()
        {
            let mut limit = end.min(bytes.len().checked_sub(literal.len())? + 1);
            if limit > at && limit - at <= 64 {
                let mut mask = crate::helpers::simd::byte_set_window([first], &bytes[at..limit], 0);
                let len = limit - at;
                if len < 64 {
                    mask &= (1u64 << len) - 1;
                }
                while mask != 0 {
                    let rel = 63 - mask.leading_zeros() as usize;
                    mask ^= 1u64 << rel;
                    let start = at + rel;
                    let removed = if byte_counted {
                        end - start
                    } else {
                        bytes[start..end]
                            .iter()
                            .filter(|&&byte| byte & 0xc0 != 0x80)
                            .count()
                    };
                    count = count.checked_sub(removed).filter(|&left| left >= min)?;
                    end = start;
                    if bytes[start..].starts_with_short(literal)
                        && !unit_fields_reject(bytes, start + literal.len(), after)
                        && let Some(matched_end) = sequence_end(bytes, start + literal.len(), after)
                    {
                        return Some(matched_end);
                    }
                }
                return None;
            }
            while limit > at {
                let start = rfind_byte(bytes, at, limit, first)?;
                let removed = if byte_counted {
                    end - start
                } else {
                    bytes[start..end]
                        .iter()
                        .filter(|&&byte| byte & 0xc0 != 0x80)
                        .count()
                };
                count = count.checked_sub(removed).filter(|&left| left >= min)?;
                end = start;
                if bytes[start..].starts_with_short(literal)
                    && !unit_fields_reject(bytes, start + literal.len(), after)
                    && let Some(matched_end) = sequence_end(bytes, start + literal.len(), after)
                {
                    return Some(matched_end);
                }
                limit = start;
            }
            return None;
        }
        if let [
            FixedFieldPiece::Run {
                ascii_mask: b_mask,
                ascii_only: b_ascii,
                min: b_min,
                max: b_max,
                predicate: b_pred,
            },
            FixedFieldPiece::Literal(literal),
            after @ ..,
        ] = rest
            && *b_min <= 1
            && let Some(&first) = literal.first()
        {
            let max_start = bytes.len().checked_sub(literal.len())?;
            let b_end = if end < bytes.len()
                && (bytes[end] >= 0x80
                    || super::super::count_kernel::in_ascii_mask(*b_mask, bytes[end]))
            {
                super::super::count_kernel::forward_field_end(
                    bytes,
                    end,
                    super::super::count_kernel::FieldDescriptor {
                        ascii_mask: *b_mask,
                        ascii_only: *b_ascii,
                        min: 0,
                        max: *b_max,
                        predicate: *b_pred,
                    },
                )
                .map_or(end, |(b_end, _)| b_end)
            } else {
                end
            };
            let mut scan_limit = b_end.min(max_start) + 1;
            let mut cur_end = end;
            let mut cur_count = count;
            let mut win_base = 0usize;
            let mut win_mask = 0u64;
            loop {
                let lit_pos = if win_mask != 0 {
                    let rel = 63 - win_mask.leading_zeros() as usize;
                    win_mask ^= 1u64 << rel;
                    win_base + rel
                } else if scan_limit <= at {
                    return None;
                } else if scan_limit - at < 32 {
                    let mut p = scan_limit;
                    let mut found = None;
                    while p > at {
                        p -= 1;
                        if bytes[p] == first {
                            found = Some(p);
                            break;
                        }
                    }
                    let pos = found?;
                    scan_limit = pos;
                    pos
                } else if scan_limit - at <= 256 {
                    let mut next_pos = None;
                    while scan_limit > at {
                        let chunk_start = scan_limit.saturating_sub(64).max(at);
                        let chunk_len = scan_limit - chunk_start;
                        let mut m = crate::helpers::simd::byte_set_window(
                            [first],
                            &bytes[chunk_start..scan_limit],
                            0,
                        );
                        if chunk_len < 64 {
                            m &= (1u64 << chunk_len) - 1;
                        }
                        scan_limit = chunk_start;
                        if m != 0 {
                            let rel = 63 - m.leading_zeros() as usize;
                            win_base = chunk_start;
                            win_mask = m ^ (1u64 << rel);
                            next_pos = Some(chunk_start + rel);
                            break;
                        }
                    }
                    next_pos?
                } else {
                    let hit = rfind_byte(bytes, at, scan_limit, first)?;
                    let chunk_start = hit.saturating_sub(64).max(at);
                    let chunk_len = hit - chunk_start;
                    if chunk_len >= 16 {
                        let mut m = crate::helpers::simd::byte_set_window(
                            [first],
                            &bytes[chunk_start..hit],
                            0,
                        );
                        if chunk_len < 64 {
                            m &= (1u64 << chunk_len) - 1;
                        }
                        win_base = chunk_start;
                        win_mask = m;
                        scan_limit = chunk_start;
                    } else {
                        scan_limit = hit;
                    }
                    hit
                };
                if literal.len() > 1 && !bytes[lit_pos..].starts_with_short(literal) {
                    continue;
                }
                if unit_fields_reject(bytes, lit_pos + literal.len(), after) {
                    continue;
                }
                let split = if lit_pos < end {
                    if *b_min == 0 {
                        lit_pos
                    } else {
                        if lit_pos <= at {
                            continue;
                        }
                        let prev_byte = bytes[lit_pos - 1];
                        if prev_byte < 0x80 {
                            if !super::super::count_kernel::in_ascii_mask(*b_mask, prev_byte) {
                                continue;
                            }
                            lit_pos - 1
                        } else {
                            if *b_ascii {
                                continue;
                            }
                            let prev = super::super::unicode::prev_char_boundary(bytes, lit_pos);
                            if prev < at {
                                continue;
                            }
                            let (ch, _) = super::super::unicode::decode_char(bytes, prev);
                            if !b_pred(ch) {
                                continue;
                            }
                            prev
                        }
                    }
                } else {
                    let ext_chars = if *b_ascii {
                        lit_pos - end
                    } else {
                        bytes[end..lit_pos]
                            .iter()
                            .filter(|&&byte| byte & 0xc0 != 0x80)
                            .count()
                    };
                    if ext_chars >= *b_max {
                        continue;
                    }
                    if end <= at {
                        continue;
                    }
                    let prev_byte = bytes[end - 1];
                    if prev_byte < 0x80 {
                        if !super::super::count_kernel::in_ascii_mask(*b_mask, prev_byte) {
                            continue;
                        }
                        end - 1
                    } else {
                        if *b_ascii {
                            continue;
                        }
                        let prev = super::super::unicode::prev_char_boundary(bytes, end);
                        if prev < at {
                            continue;
                        }
                        let (ch, _) = super::super::unicode::decode_char(bytes, prev);
                        if !b_pred(ch) {
                            continue;
                        }
                        prev
                    }
                };
                if min > 0 && split < cur_end {
                    let removed = if byte_counted {
                        cur_end - split
                    } else {
                        bytes[split..cur_end]
                            .iter()
                            .filter(|&&byte| byte & 0xc0 != 0x80)
                            .count()
                    };
                    cur_count = cur_count.checked_sub(removed).filter(|&left| left >= min)?;
                    cur_end = split;
                }
                if let Some(matched_end) = sequence_end(bytes, lit_pos + literal.len(), after) {
                    return Some(matched_end);
                }
            }
        }
        if let [
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only: true,
                min: 1,
                ..
            },
        ] = rest
            && byte_counted
        {
            let mut pos = end;
            while pos > at + min {
                pos -= 1;
                let byte = bytes[pos];
                if byte < 128 && (ascii_mask >> byte) & 1 != 0 {
                    return Some(pos + 1);
                }
            }
            return None;
        }
        loop {
            end -= 1;
            while end > at && bytes[end] & 0xc0 == 0x80 {
                end -= 1;
            }
            count -= 1;
            if let Some(matched_end) = sequence_end(bytes, end, rest) {
                return Some(matched_end);
            }
            if count == min {
                return None;
            }
        }
    }

    fn count_by_first_run(
        bytes: &[u8],
        prefix: &[u8],
        pieces: &[FixedFieldPiece],
        mut at: usize,
    ) -> usize {
        let Some(FixedFieldPiece::Run {
            ascii_mask,
            ascii_only,
            predicate,
            ..
        }) = pieces.first()
        else {
            return 0;
        };
        let mut count = 0usize;
        if bytes.get(at..).is_some_and(<[u8]>::is_ascii) && ascii_mask.count_ones() <= 16 {
            let mut candidates = [0u8; 16];
            let mut candidate_count = 0usize;
            for byte in 0u8..=127 {
                if (ascii_mask >> byte) & 1 != 0 {
                    candidates[candidate_count] = byte;
                    candidate_count += 1;
                }
            }
            while at < bytes.len() {
                let tail = &bytes[at..];
                let mut relative = None;
                for chunk in candidates[..candidate_count].chunks(3) {
                    let found = match chunk {
                        [first] => crate::helpers::simd::memchr(*first, tail),
                        [first, second] => crate::helpers::simd::memchr2(*first, *second, tail),
                        [first, second, third] => {
                            crate::helpers::simd::memchr3(*first, *second, *third, tail)
                        }
                        _ => unreachable!(),
                    };
                    if let Some(found) = found {
                        relative =
                            Some(relative.map_or(found, |current: usize| current.min(found)));
                    }
                }
                let Some(relative) = relative else {
                    break;
                };
                at += relative;
                if at >= prefix.len()
                    && bytes.equal_at(at - prefix.len(), at, prefix)
                    && let Some(end) = sequence_end(bytes, at, pieces)
                {
                    count += 1;
                    at = end;
                } else {
                    at += 1;
                }
            }
            return count;
        }
        while at < bytes.len() {
            let byte = bytes[at];
            let (matches, width) = if byte < 0x80 {
                ((ascii_mask >> byte) & 1 != 0, 1)
            } else {
                let (character, width) = super::super::unicode::decode_char(bytes, at);
                (!*ascii_only && predicate(character), width)
            };
            if matches
                && at >= prefix.len()
                && bytes.equal_at(at - prefix.len(), at, prefix)
                && let Some(end) = sequence_end(bytes, at, pieces)
            {
                count += 1;
                at = end;
            } else {
                at += width;
            }
        }
        count
    }

    /// Counts from `from` through the starts that pass `filter`, which tests
    /// a few prefix bytes and one narrow field together.
    fn count_by_filter(
        bytes: &[u8],
        prefix: &[u8],
        pieces: &[FixedFieldPiece],
        filter: &ClassProbeScanner,
        mut from: usize,
    ) -> usize {
        let mut count = 0usize;
        while let Some(start) = filter.find(bytes, from) {
            let at = start + prefix.len();
            if bytes.equal_at(start, at, prefix)
                && !unit_fields_reject(bytes, at, pieces)
                && let Some(end) = sequence_end(bytes, at, pieces)
            {
                count += 1;
                from = end;
            } else {
                from = start + 1;
            }
        }
        count
    }

    if bytes.len() < prefix.len() {
        return 0;
    }
    // On short haystacks (< 64 bytes), avoid OnceLock/Substring setup and
    // verify all required literals and narrow ASCII classes monotonically.
    if bytes.len() < 64 {
        let Some(max_start) = bytes.len().checked_sub(prefix.len()) else {
            return 0;
        };
        let mut prefix_mask = crate::helpers::simd::byte_set_window([prefix[0]], bytes, 0);
        if max_start < 63 {
            prefix_mask &= (1u64 << (max_start + 1)) - 1;
        }
        #[expect(
            clippy::inline_always,
            reason = "bitmask cursor helper must inline into the short-haystack counting loop"
        )]
        #[inline(always)]
        fn next_short_prefix(
            bytes: &[u8],
            prefix: &[u8],
            mask: &mut u64,
            min_from: usize,
        ) -> Option<usize> {
            if min_from >= 64 {
                return None;
            }
            *mask &= !((1u64 << min_from) - 1);
            if prefix.len() == 1 {
                if *mask == 0 {
                    return None;
                }
                let hit = mask.trailing_zeros() as usize;
                *mask &= *mask - 1;
                return Some(hit);
            }
            while *mask != 0 {
                let hit = mask.trailing_zeros() as usize;
                *mask &= *mask - 1;
                if bytes[hit..].starts_with_short(prefix) {
                    return Some(hit);
                }
            }
            None
        }
        let Some(mut start) = next_short_prefix(bytes, prefix, &mut prefix_mask, 0) else {
            return 0;
        };
        // Only run a pre-pass over later pieces when multiple prefix candidates
        // remain; with 1-3 candidates trying them directly is faster.
        if prefix_mask.count_ones() >= 3 {
            let mut min_pos = start + prefix.len();
            for piece in pieces {
                match piece {
                    FixedFieldPiece::Literal(lit) if !lit.is_empty() => {
                        let Some(found) = fixed_literal_find(bytes, min_pos, lit) else {
                            return 0;
                        };
                        min_pos = found + lit.len();
                    }
                    FixedFieldPiece::Run {
                        ascii_mask,
                        ascii_only,
                        min,
                        ..
                    } if *min > 0 => {
                        if bytes.len().saturating_sub(min_pos) < *min {
                            return 0;
                        }
                        let ones = ascii_mask.count_ones();
                        if *ascii_only && (1..=3).contains(&ones) {
                            let mut targets = [0u8; 3];
                            let mut n = 0usize;
                            let mut bits = *ascii_mask;
                            while bits != 0 {
                                targets[n] = bits.trailing_zeros() as u8;
                                n += 1;
                                bits &= bits - 1;
                            }
                            let tail = &bytes[min_pos..];
                            let hit_mask = match n {
                                1 => crate::helpers::simd::byte_set_window([targets[0]], tail, 0),
                                2 => crate::helpers::simd::byte_set_window(
                                    [targets[0], targets[1]],
                                    tail,
                                    0,
                                ),
                                _ => crate::helpers::simd::byte_set_window(targets, tail, 0),
                            };
                            let valid_mask = if tail.len() < 64 {
                                hit_mask & ((1u64 << tail.len()) - 1)
                            } else {
                                hit_mask
                            };
                            if valid_mask == 0 {
                                return 0;
                            }
                            min_pos += valid_mask.trailing_zeros() as usize + 1;
                        } else if (1..=16).contains(&ones) {
                            let Some(rel) = bytes[min_pos..].iter().position(|&b| {
                                if b < 0x80 {
                                    (*ascii_mask >> b) & 1 != 0
                                } else {
                                    !*ascii_only
                                }
                            }) else {
                                return 0;
                            };
                            min_pos += rel + 1;
                        } else {
                            min_pos += *min;
                        }
                    }
                    _ => {}
                }
            }
        }
        let mut count = 0usize;
        loop {
            let from = if !unit_fields_reject(bytes, start + prefix.len(), pieces)
                && let Some(end) = sequence_end(bytes, start + prefix.len(), pieces)
            {
                count += 1;
                end
            } else {
                start + 1
            };
            let Some(next) = next_short_prefix(bytes, prefix, &mut prefix_mask, from) else {
                break;
            };
            start = next;
        }
        return count;
    }
    let mut candidates = PrefixCandidates::new(bytes, prefix, finder);
    let Some(mut start) = candidates.find(0) else {
        return 0;
    };
    let guarded = bytes.len() - start >= 64;
    {
        let mut min_pos = start + prefix.len();
        for piece in pieces {
            if let FixedFieldPiece::Literal(required) = piece
                && !required.is_empty()
            {
                let Some(found) = fixed_literal_find(bytes, min_pos, required) else {
                    return 0;
                };
                min_pos = found + required.len();
            }
        }
    }
    let mut count = 0usize;
    let mut from: usize;
    // A mandatory small ASCII field is necessary even when the neighboring
    // greedy fields overlap. Reject its absence before exploring those splits.
    if guarded
        && let Some(mut mask) = pieces
            .iter()
            .filter_map(|piece| match piece {
                FixedFieldPiece::Run {
                    ascii_mask,
                    ascii_only: true,
                    min,
                    ..
                } if *min > 0 && ascii_mask.count_ones() <= 3 => Some(*ascii_mask),
                _ => None,
            })
            .min_by_key(|mask| mask.count_ones())
    {
        let mut candidates = [0u8; 3];
        let mut len = 0;
        while mask != 0 {
            candidates[len] =
                u8::try_from(mask.trailing_zeros()).expect("a u128 bit index fits in u8");
            len += 1;
            mask &= mask - 1;
        }
        let tail = &bytes[start + prefix.len()..];
        let found = match &candidates[..len] {
            [first] => crate::helpers::simd::memchr(*first, tail),
            [first, second] => crate::helpers::simd::memchr2(*first, *second, tail),
            [first, second, third] => crate::helpers::simd::memchr3(*first, *second, *third, tail),
            _ => None,
        };
        if found.is_none() {
            return 0;
        }
    }
    let mut failed_candidates = 0usize;
    let mut first_failure = 0usize;
    let mut filter_tried = false;
    loop {
        if !unit_fields_reject(bytes, start + prefix.len(), pieces)
            && let Some(end) = sequence_end(bytes, start + prefix.len(), pieces)
        {
            count += 1;
            from = end;
            failed_candidates = 0;
        } else {
            if failed_candidates == 0 {
                first_failure = start;
            }
            failed_candidates += 1;
            let dense = failed_candidates >= 8
                && start.saturating_sub(first_failure) <= prefix.len().saturating_mul(16);
            // Scanning by the first field pays only when its class is rare
            // enough to search for. A wide class matches nearly every byte.
            if dense
                && matches!(
                    pieces.first(),
                    Some(FixedFieldPiece::Run { min, ascii_mask, .. })
                        if *min > 0 && ascii_mask.count_ones() <= 16
                )
            {
                let mut next_start = start + 1;
                while next_start < bytes.len() && bytes[next_start] & 0xc0 == 0x80 {
                    next_start += 1;
                }
                return count
                    + count_by_first_run(
                        bytes,
                        prefix,
                        pieces,
                        next_start.saturating_add(prefix.len()),
                    );
            }
            // Otherwise a narrow field at a fixed distance from the prefix
            // rejects the dense prefixes a vector at a time.
            if dense && !filter_tried {
                filter_tried = true;
                if let Some(filter) = unit_field_filter(prefix, pieces) {
                    return count + count_by_filter(bytes, prefix, pieces, &filter, start + 1);
                }
            }
            from = start + 1;
        }
        let Some(next) = candidates.find(from) else {
            break;
        };
        start = next;
    }
    count
}

/// A filter for the starts of `prefix` from its first and last bytes and the
/// narrowest single-byte test among the leading literals and single-character
/// fields, or `None` when no test is narrow.
///
/// A field that accepts non-ASCII characters can be wider than one byte and
/// so moves every later test. The filter passes a start whose byte at that
/// field is not ASCII, so it supports one such field before the test.
fn unit_field_filter(prefix: &[u8], pieces: &[FixedFieldPiece]) -> Option<ClassProbeScanner> {
    /// The widest class worth a filter.
    const MAX_MEMBERS: u32 = 16;
    let (&first, &last) = (prefix.first()?, prefix.last()?);
    let mut offset = prefix.len();
    let mut escape = None;
    // (members, offset, ascii, high, escape)
    let mut best: Option<(u32, usize, u128, bool, Option<usize>)> = None;
    let mut consider = |members: u32, at: usize, ascii: u128, high: bool, escape: Option<usize>| {
        if members <= MAX_MEMBERS && best.is_none_or(|(fewest, ..)| members < fewest) {
            best = Some((members, at, ascii, high, escape));
        }
    };
    for piece in pieces {
        match piece {
            FixedFieldPiece::Literal(literal) => {
                for (index, &byte) in literal.iter().enumerate() {
                    if byte < 0x80 {
                        consider(1, offset + index, 1u128 << byte, false, escape);
                    }
                }
                offset += literal.len();
            }
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only,
                min: 1,
                max: 1,
                ..
            } => {
                consider(
                    ascii_mask.count_ones(),
                    offset,
                    *ascii_mask,
                    !*ascii_only,
                    escape,
                );
                if !*ascii_only {
                    if escape.is_some() {
                        break;
                    }
                    escape = Some(offset);
                }
                offset += 1;
            }
            FixedFieldPiece::Run { .. } => break,
        }
    }
    let (_, at, ascii, high, escape) = best?;
    Some(ClassProbeScanner::new(
        [(0, first), (prefix.len() - 1, last)],
        at,
        ascii,
        high,
        escape,
    ))
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Whether the leading literals and fields at `at` already rule a candidate
/// out, judged from ASCII bytes alone. A `false` proves nothing, so the full
/// sequence match must still run.
#[inline(always)]
fn unit_fields_reject(bytes: &[u8], mut at: usize, pieces: &[FixedFieldPiece]) -> bool {
    for piece in pieces {
        match piece {
            FixedFieldPiece::Literal(literal) => {
                if !bytes
                    .get(at..)
                    .is_some_and(|tail| tail.starts_with_short(literal))
                {
                    return true;
                }
                at += literal.len();
            }
            FixedFieldPiece::Run {
                ascii_mask,
                min,
                max,
                ..
            } => {
                let Some(&byte) = bytes.get(at) else {
                    return *min > 0;
                };
                if byte >= 0x80 {
                    return false;
                }
                if !ascii_mask_has(*ascii_mask, byte) {
                    if *min > 0 {
                        return true;
                    }
                    continue;
                }
                if *min != 1 || *max != 1 {
                    return false;
                }
                at += 1;
            }
        }
    }
    false
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count one greedy field between fixed literals.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_single_fields(
    bytes: &[u8],
    prefix: &'static [u8],
    suffix: &'static [u8],
    ascii_mask: u128,
    ascii_only: bool,
    min: usize,
    max: usize,
    predicate: fn(char) -> bool,
    finder: &crate::OnceLock<Substring>,
) -> usize {
    if bytes.len()
        < prefix
            .len()
            .saturating_add(suffix.len())
            .saturating_add(min)
    {
        return 0;
    }
    if bytes.len() < 64
        && !prefix.is_empty()
        && let [delimiter] = suffix
        && delimiter.is_ascii()
        && ascii_mask == u128::MAX ^ (1u128 << delimiter)
        && bytes.is_ascii()
    {
        if crate::helpers::simd::memchr(*delimiter, &bytes[prefix.len() + min..]).is_none() {
            return 0;
        }
        let finder = finder.get_or_init(|| Substring::new(prefix));
        let mut count = 0;
        let mut from = 0;
        while let Some(start) = finder.find(bytes, from) {
            let field_start = start + prefix.len();
            if let Some(width) = crate::helpers::simd::memchr(*delimiter, &bytes[field_start..])
                && width >= min
                && width <= max
            {
                count += 1;
                from = field_start + width + 1;
            } else {
                // The input bound caps rescans after a rejected prefix.
                from = start + 1;
            }
        }
        return count;
    }
    let pieces = [
        FixedFieldPiece::Run {
            ascii_mask,
            ascii_only,
            min,
            max,
            predicate,
        },
        FixedFieldPiece::Literal(suffix),
    ];
    count_fixed_field_sequence(bytes, prefix, &pieces, finder)
}

/// Count one greedy field by scanning its fixed suffix and parsing backward.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_fixed_single_fields_reverse(
    bytes: &[u8],
    prefix: &[u8],
    suffix: &'static [u8],
    ascii_mask: u128,
    ascii_only: bool,
    min: usize,
    max: usize,
    predicate: fn(char) -> bool,
    finder: &crate::OnceLock<Substring>,
) -> usize {
    let finder = finder.get_or_init(|| Substring::new(suffix));
    let mut count = 0;
    let mut from = 0;
    while let Some(suffix_start) = finder.find(bytes, from) {
        let (mut begin, mut run_count) = super::super::count_kernel::reverse_field_start(
            bytes,
            suffix_start,
            super::super::count_kernel::FieldDescriptor {
                ascii_mask,
                ascii_only,
                min,
                max,
                predicate,
            },
        );
        let mut matched = false;
        while run_count >= min {
            if begin >= prefix.len()
                && bytes.equal_at(begin - prefix.len(), begin, prefix)
                && begin - prefix.len() >= from
            {
                count += 1;
                from = suffix_start + suffix.len();
                matched = true;
                break;
            }
            if run_count == min {
                break;
            }
            begin += super::super::unicode::decode_char(bytes, begin).1;
            run_count -= 1;
        }
        if !matched {
            from = suffix_start + 1;
        }
    }
    count
}

/// Count two greedy fields separated and terminated by fixed literals.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_fixed_two_fields(
    bytes: &[u8],
    prefix: &'static [u8],
    first_ascii_mask: u128,
    first_ascii_only: bool,
    first_min: usize,
    first_max: usize,
    first_predicate: fn(char) -> bool,
    middle: &'static [u8],
    second_ascii_mask: u128,
    second_ascii_only: bool,
    second_min: usize,
    second_max: usize,
    second_predicate: fn(char) -> bool,
    suffix: &'static [u8],
    finder: &crate::OnceLock<Substring>,
) -> usize {
    let pieces = [
        FixedFieldPiece::Run {
            ascii_mask: first_ascii_mask,
            ascii_only: first_ascii_only,
            min: first_min,
            max: first_max,
            predicate: first_predicate,
        },
        FixedFieldPiece::Literal(middle),
        FixedFieldPiece::Run {
            ascii_mask: second_ascii_mask,
            ascii_only: second_ascii_only,
            min: second_min,
            max: second_max,
            predicate: second_predicate,
        },
        FixedFieldPiece::Literal(suffix),
    ];
    count_fixed_field_sequence(bytes, prefix, &pieces, finder)
}

/// The bytes that can sit next to a match of `pieces` at one end: the ASCII
/// bytes as a mask, and whether a byte of a non-ASCII scalar can. `None` when
/// `pieces` can match empty, so that any neighbor can.
///
/// `first` picks the leading end, and otherwise the trailing end.
fn edge_bytes<'a>(
    pieces: impl Iterator<Item = &'a FixedFieldPiece>,
    first: bool,
) -> Option<(u128, bool)> {
    let mut ascii = 0u128;
    let mut non_ascii = false;
    for piece in pieces {
        match piece {
            FixedFieldPiece::Literal(literal) => {
                let edge = if first {
                    literal.first()
                } else {
                    literal.last()
                };
                if let Some(&byte) = edge {
                    if byte < 0x80 {
                        ascii |= 1 << byte;
                    } else {
                        non_ascii = true;
                    }
                    return Some((ascii, non_ascii));
                }
            }
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only,
                min,
                max,
                ..
            } => {
                if *max > 0 {
                    ascii |= ascii_mask;
                    non_ascii |= !ascii_only;
                }
                if *min > 0 {
                    return Some((ascii, non_ascii));
                }
            }
        }
    }
    None
}

/// Whether `byte` can be an edge byte described by [`edge_bytes`].
#[inline]
fn edge_admits(edge: Option<(u128, bool)>, byte: Option<u8>) -> bool {
    match (edge, byte) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some((ascii, _)), Some(byte)) if byte < 0x80 => (ascii >> byte) & 1 != 0,
        (Some((_, non_ascii)), Some(_)) => non_ascii,
    }
}

/// Whether a byte of a scalar from a run with `ascii_mask` and `ascii_only`
/// can be an edge byte described by [`edge_bytes`].
#[inline]
const fn run_meets_edge(edge: Option<(u128, bool)>, ascii_mask: u128, ascii_only: bool) -> bool {
    match edge {
        None => true,
        Some((ascii, non_ascii)) => ascii & ascii_mask != 0 || (non_ascii && !ascii_only),
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn fixed_field_branch_end(
    bytes: &[u8],
    mut at: usize,
    mut pieces: &[FixedFieldPiece],
) -> Option<usize> {
    loop {
        let Some((piece, rest)) = pieces.split_first() else {
            return Some(at);
        };
        match piece {
            FixedFieldPiece::Literal(literal) => {
                let tail = bytes.get(at..)?;
                if !tail.starts_with_short(literal) {
                    return None;
                }
                at += literal.len();
                pieces = rest;
            }
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only,
                min: 1,
                max: 1,
                predicate,
            } => {
                let byte = *bytes.get(at)?;
                if byte < 0x80 {
                    if !super::super::count_kernel::in_ascii_mask(*ascii_mask, byte) {
                        return None;
                    }
                    at += 1;
                } else {
                    if *ascii_only {
                        return None;
                    }
                    let (character, width) = super::super::unicode::decode_char(bytes, at);
                    if !predicate(character) {
                        return None;
                    }
                    at += width;
                }
                pieces = rest;
            }
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only,
                min,
                max,
                predicate,
            } => {
                if *min == 0
                    && *max == usize::MAX
                    && !*ascii_only
                    && let [FixedFieldPiece::Literal([delim]), tail @ ..] = rest
                    && *delim < 0x80
                    && *ascii_mask == (u128::MAX ^ (1u128 << *delim))
                {
                    let rel = crate::helpers::simd::memchr(*delim, bytes.get(at..)?)?;
                    at += rel + 1;
                    pieces = tail;
                    continue;
                }
                let (mut end, mut count) = super::super::count_kernel::forward_field_end(
                    bytes,
                    at,
                    super::super::count_kernel::FieldDescriptor {
                        ascii_mask: *ascii_mask,
                        ascii_only: *ascii_only,
                        min: *min,
                        max: *max,
                        predicate: *predicate,
                    },
                )?;
                if count == *min || rest.is_empty() {
                    at = end;
                    pieces = rest;
                    continue;
                }
                if let Some(matched_end) = fixed_field_branch_end(bytes, end, rest) {
                    return Some(matched_end);
                }
                // A shorter run hands `rest` a consumed scalar's lead byte, so skip
                // the splits whose byte `rest` cannot start with.
                let edge = edge_bytes(rest.iter(), true);
                if !run_meets_edge(edge, *ascii_mask, *ascii_only) {
                    return None;
                }
                while count > *min {
                    end -= 1;
                    while end > at && bytes[end] & 0xc0 == 0x80 {
                        end -= 1;
                    }
                    count -= 1;
                    if edge_admits(edge, bytes.get(end).copied())
                        && let Some(matched_end) = fixed_field_branch_end(bytes, end, rest)
                    {
                        return Some(matched_end);
                    }
                }
                return None;
            }
        }
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[expect(
    clippy::too_many_lines,
    reason = "backward branch-start matcher keeps every piece variant inline in one loop"
)]
#[inline(always)]
fn fixed_field_branch_start(
    bytes: &[u8],
    mut end: usize,
    mut pieces: &[FixedFieldPiece],
) -> Option<usize> {
    loop {
        let Some((piece, rest)) = pieces.split_last() else {
            return Some(end);
        };
        match piece {
            FixedFieldPiece::Literal(literal) => {
                let start = end.checked_sub(literal.len())?;
                if !bytes.equal_at(start, end, literal) {
                    return None;
                }
                end = start;
                pieces = rest;
            }
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only,
                min: 1,
                max: 1,
                predicate,
            } => {
                if end == 0 {
                    return None;
                }
                let prev_byte = bytes[end - 1];
                if prev_byte < 0x80 {
                    if !super::super::count_kernel::in_ascii_mask(*ascii_mask, prev_byte) {
                        return None;
                    }
                    end -= 1;
                } else {
                    if *ascii_only {
                        return None;
                    }
                    let prev = super::super::unicode::prev_char_boundary(bytes, end);
                    let (character, _) = super::super::unicode::decode_char(bytes, prev);
                    if !predicate(character) {
                        return None;
                    }
                    end = prev;
                }
                pieces = rest;
            }
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only,
                min,
                max,
                predicate,
            } => {
                let (mut begin, mut count) = super::super::count_kernel::reverse_field_start(
                    bytes,
                    end,
                    super::super::count_kernel::FieldDescriptor {
                        ascii_mask: *ascii_mask,
                        ascii_only: *ascii_only,
                        min: *min,
                        max: *max,
                        predicate: *predicate,
                    },
                );
                if count < *min {
                    return None;
                }
                if rest.is_empty() {
                    return Some(begin);
                }
                if let [before @ .., FixedFieldPiece::Literal(literal)] = rest
                    && let Some(&first) = literal.first()
                {
                    // Find the leftmost occurrence of `literal` whose end falls in
                    // `[begin..=end]` with at least `*min` scalars remaining before `end`.
                    let min_lit_start = begin.saturating_sub(literal.len());
                    let max_lit_end = if *min == 0 {
                        end
                    } else if *ascii_only || count == end - begin {
                        end.checked_sub(*min)?
                    } else {
                        end
                    };
                    let max_lit_start = max_lit_end.checked_sub(literal.len())?;
                    if min_lit_start > max_lit_start {
                        return None;
                    }
                    let mut search = min_lit_start;
                    while search <= max_lit_start {
                        let rel =
                            crate::helpers::simd::memchr(first, &bytes[search..=max_lit_start])?;
                        let lit_start = search + rel;
                        let lit_end = lit_start + literal.len();
                        if lit_end >= begin && bytes[lit_start..].starts_with_short(literal) {
                            let rem = if *ascii_only || count == end - begin {
                                end - lit_end
                            } else {
                                bytes[lit_end..end]
                                    .iter()
                                    .filter(|&&b| b & 0xc0 != 0x80)
                                    .count()
                            };
                            if rem >= *min && rem <= *max {
                                if before.is_empty() {
                                    return Some(lit_start);
                                }
                                if let Some(start) =
                                    fixed_field_branch_start(bytes, lit_start, before)
                                {
                                    return Some(start);
                                }
                            }
                        }
                        search = lit_start + 1;
                    }
                    return None;
                }
                if let Some(start) = fixed_field_branch_start(bytes, begin, rest) {
                    return Some(start);
                }
                if count == *min {
                    return None;
                }
                // A shorter run hands `rest` a consumed scalar's last byte, so skip
                // the splits whose byte `rest` cannot end with.
                let edge = edge_bytes(rest.iter().rev(), false);
                if !run_meets_edge(edge, *ascii_mask, *ascii_only) {
                    return None;
                }
                while count > *min {
                    if bytes[begin] < 0x80 {
                        begin += 1;
                    } else {
                        begin += super::super::unicode::decode_char(bytes, begin).1;
                    }
                    count -= 1;
                    if edge_admits(edge, Some(bytes[begin - 1]))
                        && let Some(start) = fixed_field_branch_start(bytes, begin, rest)
                    {
                        return Some(start);
                    }
                }
                return None;
            }
        }
    }
}

/// Count ordered fixed-opener branches made from literals and deterministic
/// greedy character-class runs.
///
/// `before_anchor` holds every byte that can end the pieces in front of some
/// branch's anchor, in the form of [`edge_bytes`], or `None` when one of
/// those spans can be empty.
#[doc(hidden)]
#[expect(
    clippy::too_many_lines,
    reason = "keeps short-haystack and general fixed-field sequence counters in one non-inlined entry point"
)]
#[inline(never)]
#[must_use]
pub fn count_fixed_field_sequences(
    bytes: &[u8],
    finder: &super::LiteralSet,
    branches: &[FixedFieldBranch],
    before_anchor: Option<(u128, bool)>,
) -> usize {
    if bytes.len() < 64
        && let Some((needle, probe)) = finder.single_needle()
        && !needle.is_empty()
    {
        let Some(max_start) = bytes.len().checked_sub(needle.len()) else {
            return 0;
        };
        let (offset, probe_byte) = probe.unwrap_or((0, needle[0]));
        let mut mask = crate::helpers::simd::byte_set_window([probe_byte], bytes, offset);
        if max_start < 63 {
            mask &= (1u64 << (max_start + 1)) - 1;
        }
        let mut count = 0usize;
        let mut match_from = 0usize;
        while mask != 0 {
            let start = mask.trailing_zeros() as usize;
            mask &= mask - 1;
            if needle.len() > 1 && !bytes[start..].starts_with_short(needle) {
                continue;
            }
            if !edge_admits(before_anchor, start.checked_sub(1).map(|at| bytes[at])) {
                continue;
            }
            let mut matched_end = None;
            for branch in branches {
                let Some(FixedFieldPiece::Literal(anchor)) = branch.pieces.get(branch.anchor_piece)
                else {
                    continue;
                };
                if (anchor.len() != needle.len() || !needle.starts_with_short(anchor))
                    && !bytes[start..].starts_with_short(anchor)
                {
                    continue;
                }
                let end = if branch.anchor_piece == 0 {
                    fixed_field_branch_end(bytes, start + anchor.len(), &branch.pieces[1..])
                } else {
                    if let Some(FixedFieldPiece::Literal(first)) = branch.pieces.first()
                        && !first.is_empty()
                        && !fixed_literal_present(&bytes[..start], match_from, first)
                    {
                        continue;
                    }
                    let Some(match_start) = fixed_field_branch_start(
                        bytes,
                        start,
                        &branch.pieces[..branch.anchor_piece],
                    ) else {
                        continue;
                    };
                    if match_start < match_from {
                        continue;
                    }
                    fixed_field_branch_end(bytes, match_start, branch.pieces)
                };
                if let Some(end) = end {
                    matched_end = Some(end);
                    break;
                }
            }
            if let Some(end) = matched_end {
                count += 1;
                match_from = end;
                if end >= 64 {
                    break;
                }
                mask &= !((1u64 << end) - 1);
            }
        }
        return count;
    }
    let Some((first_start, _)) = finder.find(bytes, 0) else {
        return 0;
    };
    if let [branch] = branches
        && let Some(FixedFieldPiece::Literal(anchor)) = branch.pieces.get(branch.anchor_piece)
    {
        for (idx, piece) in branch.pieces.iter().enumerate() {
            if idx == branch.anchor_piece {
                continue;
            }
            let FixedFieldPiece::Literal(required) = piece else {
                continue;
            };
            if required.is_empty() {
                continue;
            }
            let search_start = if idx > branch.anchor_piece {
                first_start + anchor.len()
            } else {
                0
            };
            if !fixed_literal_present(bytes, search_start, required) {
                return 0;
            }
        }
    }
    let mut count = 0usize;
    let mut match_from = 0usize;
    let mut search_from = first_start;
    let mut pending = Some(first_start);
    let mut misses = 0u32;
    let mut checked_viability = false;
    while search_from < bytes.len() {
        let start = if let Some(hit) = pending.take() {
            hit
        } else {
            let Some((hit, _)) = finder.find(bytes, search_from) else {
                break;
            };
            hit
        };
        if !edge_admits(before_anchor, start.checked_sub(1).map(|at| bytes[at])) {
            search_from = start + 1;
            continue;
        }
        let mut matched_end = None;
        for branch in branches {
            let Some(FixedFieldPiece::Literal(anchor)) = branch.pieces.get(branch.anchor_piece)
            else {
                continue;
            };
            if !bytes[start..].starts_with_short(anchor) {
                continue;
            }
            let end = if branch.anchor_piece == 0 {
                fixed_field_branch_end(bytes, start + anchor.len(), &branch.pieces[1..])
            } else {
                if let Some(FixedFieldPiece::Literal(first)) = branch.pieces.first()
                    && !first.is_empty()
                    && !fixed_literal_present(&bytes[..start], match_from, first)
                {
                    continue;
                }
                let Some(match_start) =
                    fixed_field_branch_start(bytes, start, &branch.pieces[..branch.anchor_piece])
                else {
                    continue;
                };
                if match_start < match_from {
                    continue;
                }
                fixed_field_branch_end(bytes, match_start, branch.pieces)
            };
            if let Some(end) = end {
                matched_end = Some(end);
                break;
            }
        }
        if let Some(end) = matched_end {
            count += 1;
            match_from = end;
            search_from = end;
            misses = 0;
        } else {
            misses = misses.saturating_add(1);
            if !checked_viability
                && misses == 4
                && branches.len() > 1
                && branches.len() <= 8
                && bytes.len() - start >= 128
            {
                checked_viability = true;
                let any_viable = branches.iter().any(|branch| {
                    let Some(FixedFieldPiece::Literal(anchor)) =
                        branch.pieces.get(branch.anchor_piece)
                    else {
                        return true;
                    };
                    branch.pieces.iter().enumerate().all(|(idx, piece)| {
                        if idx == branch.anchor_piece {
                            return true;
                        }
                        let FixedFieldPiece::Literal(required) = piece else {
                            return true;
                        };
                        if required.is_empty() {
                            return true;
                        }
                        let lit_from = if idx > branch.anchor_piece {
                            start + anchor.len()
                        } else {
                            match_from
                        };
                        fixed_literal_present(bytes, lit_from, required)
                    })
                });
                if !any_viable {
                    return count;
                }
            }
            search_from = start + 1;
        }
    }
    count
}

/// Count deterministic branches by merging their independently stable anchor streams.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_merged_fixed_field_sequences(
    bytes: &[u8],
    finders: &[Substring],
    branches: &[FixedFieldBranch],
) -> usize {
    if finders.len() != branches.len() || branches.is_empty() {
        return 0;
    }
    let mut search_from = vec![0usize; branches.len()];
    let mut cached = vec![None; branches.len()];
    let mut from = 0usize;
    let mut count = 0usize;
    loop {
        for (index, (finder, branch)) in finders.iter().zip(branches).enumerate() {
            if cached[index].is_some_and(|(start, _)| start < from) {
                cached[index] = None;
            }
            while cached[index].is_none() {
                let Some(anchor_start) = finder.find(bytes, search_from[index]) else {
                    search_from[index] = usize::MAX;
                    break;
                };
                search_from[index] = anchor_start + 1;
                let Some(match_start) = fixed_field_branch_start(
                    bytes,
                    anchor_start,
                    &branch.pieces[..branch.anchor_piece],
                ) else {
                    continue;
                };
                if match_start < from {
                    continue;
                }
                let Some(end) = fixed_field_branch_end(bytes, match_start, branch.pieces) else {
                    continue;
                };
                cached[index] = Some((match_start, end));
            }
        }
        let Some((chosen, (_, end))) = cached
            .iter()
            .enumerate()
            .filter_map(|(index, matched)| matched.map(|matched| (index, matched)))
            .min_by_key(|(index, (start, _))| (*start, *index))
        else {
            break;
        };
        count += 1;
        from = end;
        cached[chosen] = None;
    }
    count
}

fn fixed_field_required_byte(branches: &[FixedFieldBranch]) -> Option<u8> {
    let branch = branches.iter().find(|branch| branch.anchor_piece == 0)?;
    let required = branch.pieces.iter().skip(1).find_map(|piece| match piece {
        FixedFieldPiece::Literal(literal) => literal.first().copied(),
        FixedFieldPiece::Run { .. } => None,
    })?;
    branches
        .iter()
        .filter(|branch| branch.anchor_piece == 0)
        .all(|branch| {
            branch.pieces.iter().skip(1).any(|piece| {
                matches!(piece, FixedFieldPiece::Literal(literal) if literal.contains(&required))
            })
        })
        .then_some(required)
}

/// Count ordered branches that share one fixed opener.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "shared leading ASCII run hoisting keeps the multi-branch loop inline"
)]
pub fn count_fixed_opener_field_sequences(
    bytes: &[u8],
    opener: &'static [u8],
    branches: &[FixedFieldBranch],
    finder: &crate::OnceLock<Substring>,
) -> usize {
    // Hoist a shared non-backtracking leading ASCII run (`pieces[1]`) across
    // all branches so multi-branch patterns like `Version/\d+(\.\d+|\s...)`
    // scan the leading run once and reject non-matching follow bytes via a
    // single union edge mask instead of re-scanning the run per branch.
    let shared_ascii_run = (branches.len() >= 2)
        .then(|| {
            let first = branches.first()?;
            if first.anchor_piece != 0 || first.pieces.len() < 3 {
                return None;
            }
            let FixedFieldPiece::Run {
                ascii_mask,
                ascii_only: true,
                min,
                max,
                ..
            } = first.pieces[1]
            else {
                return None;
            };
            let mut combined_ascii = 0u128;
            let mut combined_non_ascii = false;
            for branch in branches {
                if branch.anchor_piece != 0 || branch.pieces.len() < 3 {
                    return None;
                }
                let FixedFieldPiece::Run {
                    ascii_mask: b_mask,
                    ascii_only: true,
                    min: b_min,
                    max: b_max,
                    ..
                } = branch.pieces[1]
                else {
                    return None;
                };
                if b_mask != ascii_mask || b_min != min || b_max != max {
                    return None;
                }
                let edge = edge_bytes(branch.pieces[2..].iter(), true);
                if run_meets_edge(edge, ascii_mask, true) {
                    return None;
                }
                let (edge_ascii, edge_non_ascii) = edge?;
                combined_ascii |= edge_ascii;
                combined_non_ascii |= edge_non_ascii;
            }
            Some((
                ascii_mask,
                min,
                max,
                Some((combined_ascii, combined_non_ascii)),
            ))
        })
        .flatten();

    let mut count = 0usize;
    let mut checked_required = false;
    let Some(mut start) = find_fixed_prefix(bytes, 0, opener, finder) else {
        return 0;
    };
    loop {
        let field_start = start + opener.len();
        let matched_end = if let Some((ascii_mask, min, max, combined_edge)) = shared_ascii_run {
            let limit = field_start.saturating_add(max).min(bytes.len());
            let mut run_end = field_start;
            while run_end < limit
                && super::super::count_kernel::in_ascii_mask(ascii_mask, bytes[run_end])
            {
                run_end += 1;
            }
            let next_byte = bytes.get(run_end).copied();
            if run_end - field_start >= min && edge_admits(combined_edge, next_byte) {
                branches.iter().find_map(|branch| {
                    let tail = &branch.pieces[2..];
                    edge_admits(edge_bytes(tail.iter(), true), next_byte)
                        .then(|| fixed_field_branch_end(bytes, run_end, tail))
                        .flatten()
                })
            } else {
                None
            }
        } else {
            branches.iter().find_map(|branch| {
                (branch.anchor_piece == 0)
                    .then(|| fixed_field_branch_end(bytes, field_start, &branch.pieces[1..]))
                    .flatten()
            })
        };
        if let Some(end) = matched_end {
            count += 1;
            let Some(next) = find_fixed_prefix(bytes, end, opener, finder) else {
                break;
            };
            start = next;
        } else {
            if !checked_required {
                checked_required = true;
                if bytes.len() - field_start >= 64
                    && let Some(required) = fixed_field_required_byte(branches)
                    && crate::helpers::simd::memchr(required, &bytes[field_start..]).is_none()
                {
                    break;
                }
            }
            let Some(next) = find_fixed_prefix(bytes, start + 1, opener, finder) else {
                break;
            };
            start = next;
        }
    }
    count
}

/// Count a fixed opener, a greedy repeated ASCII byte, and a final byte class.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_byte_run_class(
    bytes: &[u8],
    prefix: &'static [u8],
    run: u8,
    min: usize,
    max: usize,
    final_mask: u128,
    finder: &crate::OnceLock<Substring>,
) -> usize {
    if prefix.is_empty() || final_mask == 0 {
        return 0;
    }
    let mut state = super::super::count_kernel::ForwardCount::new();
    loop {
        let start = match prefix {
            [byte] => crate::helpers::simd::memchr(*byte, &bytes[state.from()..])
                .map(|offset| state.from() + offset),
            _ => find_fixed_prefix(bytes, state.from(), prefix, finder),
        };
        let Some(start) = start else {
            break;
        };
        if !bytes[start..].starts_with_short(prefix) {
            state.reject_byte(start);
            continue;
        }
        let mut end = start + prefix.len();
        let mut run_len = 0usize;
        while run_len < max && bytes.get(end) == Some(&run) {
            end += 1;
            run_len += 1;
        }
        if run_len >= min
            && bytes
                .get(end)
                .is_some_and(|byte| *byte < 0x80 && (final_mask >> byte) & 1 != 0)
        {
            state.accept_nonempty(start, end + 1);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}

/// One case-insensitive literal prefix and ASCII class-tail branch.
#[doc(hidden)]
#[derive(Debug)]
pub struct FoldedPrefixedAsciiTail {
    /// Literal bytes required at the candidate start.
    pub prefix: &'static [u8],
    /// Whether Unicode whitespace is required between the prefix and tail.
    pub whitespace: bool,
    /// ASCII membership mask for each tail byte.
    pub class_mask: u128,
    /// Non-ASCII tail policy: reject, accept non-whitespace, or accept all.
    pub non_ascii_tail: u8,
    /// Minimum tail width.
    pub min: usize,
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count case-insensitive literal-prefix branches with ASCII class tails.
///
/// The caller must use a semantics-preserving fallback for non-ASCII haystacks.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_folded_prefixed_ascii_tails(
    bytes: &[u8],
    finder: &super::super::simd::CiTeddy,
    lead_bytes: &[u8],
    branches: &[FoldedPrefixedAsciiTail],
) -> usize {
    if branches.len() >= 4
        && branches.iter().all(|branch| {
            branch.prefix.last() == branches[0].prefix.last()
                && branch.whitespace == branches[0].whitespace
                && branch.class_mask == branches[0].class_mask
                && branch.non_ascii_tail == branches[0].non_ascii_tail
                && branch.min == branches[0].min
        })
        && let Some(&separator) = branches[0].prefix.last()
        && !separator.is_ascii_alphanumeric()
    {
        let branch = &branches[0];
        let mut count = 0;
        let mut from = 0;
        while let Some(relative) = crate::helpers::simd::memchr(separator, &bytes[from..]) {
            let separator_at = from + relative;
            let mut matched_start = None;
            for candidate in branches {
                let Some(start) = (separator_at + 1).checked_sub(candidate.prefix.len()) else {
                    continue;
                };
                if start < from {
                    continue;
                }
                if bytes[start..=separator_at].eq_ignore_ascii_case(candidate.prefix) {
                    matched_start = Some(start);
                    break;
                }
            }
            let Some(_) = matched_start else {
                from = separator_at + 1;
                continue;
            };
            let tail_start = separator_at + 1;
            let mut end = tail_start;
            while let Some(&byte) = bytes.get(end) {
                if byte < 128 {
                    if (branch.class_mask >> byte) & 1 == 0 {
                        break;
                    }
                    end += 1;
                } else {
                    let (character, width) = crate::helpers::decode_char(bytes, end);
                    if branch.non_ascii_tail == 0
                        || (branch.non_ascii_tail == 1 && character.is_whitespace())
                    {
                        break;
                    }
                    end += width;
                }
            }
            if end - tail_start >= branch.min {
                count += 1;
                from = end;
            } else {
                from = separator_at + 1;
            }
        }
        return count;
    }
    if !lead_bytes.chunks(3).any(|chunk| match chunk {
        [first] => crate::helpers::simd::memchr(*first, bytes).is_some(),
        [first, second] => crate::helpers::simd::memchr2(*first, *second, bytes).is_some(),
        [first, second, third] => {
            crate::helpers::simd::memchr3(*first, *second, *third, bytes).is_some()
        }
        _ => unreachable!("chunks contain at most three lead bytes"),
    }) {
        return 0;
    }
    let lead_mask = branches.iter().fold(0u128, |mask, branch| {
        mask | (1u128 << branch.prefix[0].to_ascii_lowercase())
    });
    let streamable = !lead_bytes.is_empty() && lead_bytes.len() <= 8 && branches.len() <= 32;
    // Dense candidates come from a vector scan of the lead bytes, and each
    // tries only the branches that its folded lead selects. Both are built on
    // the first dense candidate, so sparse inputs never pay for them.
    let lead_scanner = OnceCell::new();
    let mut lead_stream: Option<FixedByteSetMatches<'_, 8>> = None;
    let mut dense_leads: Option<DenseFoldedLeads> = None;
    let mut count = 0;
    let mut from = 0;
    'sparse: while from < bytes.len() {
        let Some((start, _)) = finder.find(bytes, from) else {
            break;
        };
        let dense = start - from < 64;
        let folded_lead = bytes[start].to_ascii_lowercase();
        let matched_end = branches
            .iter()
            .filter(|branch| branch.prefix[0].to_ascii_lowercase() == folded_lead)
            .find_map(|branch| folded_prefixed_ascii_tail_end(bytes, start, branch));
        if let Some(end) = matched_end {
            count += 1;
            from = end;
        } else {
            from = start + 1;
        }
        if !dense {
            continue;
        }
        if streamable {
            let stream = lead_stream.get_or_insert_with(|| {
                lead_scanner
                    .get_or_init(|| {
                        let mut needles = [lead_bytes[0]; 8];
                        needles[..lead_bytes.len()].copy_from_slice(lead_bytes);
                        FixedByteSetScanner::new(needles)
                    })
                    .matches(bytes)
            });
            let leads = dense_leads.get_or_insert_with(|| DenseFoldedLeads::new(branches));
            stream.advance_to(from);
            match dense_folded_leads_count(bytes, stream, leads, branches, &mut count, from) {
                Some(next) => {
                    from = next;
                    continue 'sparse;
                }
                None => break,
            }
        }
        loop {
            let mut start = from;
            while start < bytes.len()
                && (bytes[start] >= 128
                    || (lead_mask >> bytes[start].to_ascii_lowercase()) & 1 == 0)
            {
                start += 1;
            }
            if start == bytes.len() {
                break 'sparse;
            }
            let dense = start - from < 64;
            let folded_lead = bytes[start].to_ascii_lowercase();
            let matched_end = branches
                .iter()
                .filter(|branch| branch.prefix[0].to_ascii_lowercase() == folded_lead)
                .find_map(|branch| folded_prefixed_ascii_tail_end(bytes, start, branch));
            if let Some(end) = matched_end {
                count += 1;
                from = end;
            } else {
                from = start + 1;
            }
            if !dense {
                continue 'sparse;
            }
        }
    }
    count
}

/// Branch selection for the dense candidates of
/// `count_folded_prefixed_ascii_tails`, which has at most 32 branches.
struct DenseFoldedLeads {
    /// Bits of the branches whose prefix starts with each byte.
    by_lead: [u32; 256],
    /// Prefix length of each branch.
    prefix_len: [usize; 32],
    /// Bytes that may follow the prefix of each branch. Every byte above
    /// ASCII is included, which leaves it to full verification.
    next: [[u64; 4]; 32],
}

impl DenseFoldedLeads {
    fn new(branches: &[FoldedPrefixedAsciiTail]) -> Self {
        const ASCII_WHITESPACE: u128 = 0x1_0000_3e00;
        let mut leads = Self {
            by_lead: [0; 256],
            prefix_len: [0; 32],
            next: [[0, 0, u64::MAX, u64::MAX]; 32],
        };
        for (index, branch) in branches.iter().enumerate() {
            let lead = branch.prefix[0];
            leads.by_lead[usize::from(lead.to_ascii_lowercase())] |= 1 << index;
            leads.by_lead[usize::from(lead.to_ascii_uppercase())] |= 1 << index;
            leads.prefix_len[index] = branch.prefix.len();
            let next = if branch.whitespace {
                ASCII_WHITESPACE
            } else {
                branch.class_mask
            };
            leads.next[index][0] = next as u64;
            leads.next[index][1] = (next >> 64) as u64;
        }
        leads
    }
}

/// Count `count_folded_prefixed_ascii_tails` candidates from `stream`, after
/// the last match or rejection at `from`, until the stream ends (`None`) or a
/// candidate at least 64 bytes past `from` is resolved (the new `from`).
#[inline(never)]
fn dense_folded_leads_count(
    bytes: &[u8],
    stream: &mut FixedByteSetMatches<'_, 8>,
    leads: &DenseFoldedLeads,
    branches: &[FoldedPrefixedAsciiTail],
    count: &mut usize,
    mut from: usize,
) -> Option<usize> {
    while let Some((base, mut window)) = stream.next_window() {
        // Only the first candidate of a window can be 64 bytes past `from`.
        let far = base + window.trailing_zeros() as usize - from >= 64;
        loop {
            let start = base + window.trailing_zeros() as usize;
            window &= window - 1;
            from = start + 1;
            if let Some(end) = dense_folded_lead_end(bytes, leads, branches, start) {
                *count += 1;
                from = end;
                let skipped = end - base;
                if skipped < 64 {
                    window &= u64::MAX << skipped;
                } else {
                    window = 0;
                    stream.advance_to(end);
                }
            }
            if far {
                stream.return_window(window);
                stream.advance_to(from);
                return Some(from);
            }
            if window == 0 {
                break;
            }
        }
    }
    None
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// The end of the first branch of `count_folded_prefixed_ascii_tails` that
/// matches at the dense candidate `start`.
#[inline(always)]
fn dense_folded_lead_end(
    bytes: &[u8],
    leads: &DenseFoldedLeads,
    branches: &[FoldedPrefixedAsciiTail],
    start: usize,
) -> Option<usize> {
    let mut selected = leads.by_lead[usize::from(bytes[start])];
    while selected != 0 {
        let index = selected.trailing_zeros() as usize & 31;
        selected &= selected - 1;
        // Only the byte after the prefix is tested before full verification.
        let Some(&next) = bytes.get(start + leads.prefix_len[index]) else {
            continue;
        };
        if (leads.next[index][usize::from(next >> 6)] >> (next & 63)) & 1 == 0 {
            continue;
        }
        let end = verify_folded_prefixed_ascii_tail(bytes, start, &branches[index]);
        if end.is_some() {
            return end;
        }
    }
    None
}

/// [`folded_prefixed_ascii_tail_end`], kept out of the dense candidate loop
/// so that the loop keeps its state in registers. The byte test before it
/// rejects most dense candidates.
#[cold]
#[inline(never)]
fn verify_folded_prefixed_ascii_tail(
    bytes: &[u8],
    start: usize,
    branch: &FoldedPrefixedAsciiTail,
) -> Option<usize> {
    folded_prefixed_ascii_tail_end(bytes, start, branch)
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// The end of `branch` matched at `start`, if it matches there.
#[inline(always)]
fn folded_prefixed_ascii_tail_end(
    bytes: &[u8],
    start: usize,
    branch: &FoldedPrefixedAsciiTail,
) -> Option<usize> {
    let after_prefix = start + branch.prefix.len();
    let &next_byte = bytes.get(after_prefix)?;
    if if branch.whitespace {
        !(next_byte as char).is_whitespace()
    } else {
        (branch.class_mask >> next_byte) & 1 == 0
    } {
        return None;
    }
    if !bytes[start..after_prefix].eq_ignore_ascii_case(branch.prefix) {
        return None;
    }
    let mut at = after_prefix;
    if branch.whitespace {
        let whitespace_start = at;
        while let Some(&byte) = bytes.get(at)
            && (byte as char).is_whitespace()
        {
            at += 1;
        }
        if at == whitespace_start {
            return None;
        }
    }
    let tail_start = at;
    while let Some(&byte) = bytes.get(at) {
        if byte < 128 {
            if (branch.class_mask >> byte) & 1 == 0 {
                break;
            }
            at += 1;
        } else {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if branch.non_ascii_tail == 0
                || (branch.non_ascii_tail == 1 && character.is_whitespace())
            {
                break;
            }
            at += width;
        }
    }
    (at - tail_start >= branch.min).then_some(at)
}

pub(super) fn folded_ascii_prefix_end(bytes: &[u8], start: usize, prefix: &[u8]) -> Option<usize> {
    let mut at = start;
    for &expected in prefix {
        if at >= bytes.len() {
            return None;
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        let folded = if character == 'ſ' {
            b's'
        } else if character == '\u{212a}' {
            b'k'
        } else if character.is_ascii() {
            (character as u8).to_ascii_lowercase()
        } else {
            return None;
        };
        if folded != expected.to_ascii_lowercase() {
            return None;
        }
        at += width;
    }
    Some(at)
}

/// Count a fixed opener and suffix around an internal literal separated by
/// Unicode-whitespace runs.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_fixed_whitespace_literal<WS>(
    bytes: &[u8],
    opener: &'static [u8],
    literal: &[u8],
    suffix: &[u8],
    leading_min: usize,
    trailing_min: usize,
    finder: &crate::OnceLock<Substring>,
    whitespace: WS,
) -> usize
where
    WS: Fn(char) -> bool,
{
    // Absence guards pay for themselves only over a long haystack. A short
    // one is cheaper to try candidate by candidate.
    if bytes.len() >= 64
        && (!fixed_literal_present(bytes, 0, literal) || !fixed_literal_present(bytes, 0, suffix))
    {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    loop {
        let start = match opener {
            [byte] => {
                crate::helpers::simd::memchr(*byte, &bytes[from..]).map(|offset| from + offset)
            }
            _ => find_fixed_prefix(bytes, from, opener, finder),
        };
        let Some(start) = start else {
            break;
        };
        let mut at = start + opener.len();
        let mut leading_count = 0;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !whitespace(character) {
                break;
            }
            at += width;
            leading_count += 1;
        }
        if leading_count < leading_min || !bytes[at..].starts_with_short(literal) {
            from = start + 1;
            continue;
        }
        at += literal.len();
        let mut trailing_count = 0;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !whitespace(character) {
                break;
            }
            at += width;
            trailing_count += 1;
        }
        if trailing_count >= trailing_min && bytes[at..].starts_with_short(suffix) {
            count += 1;
            from = at + suffix.len();
        } else {
            from = start + 1;
        }
    }
    count
}

/// Count a fixed label followed by optional Unicode whitespace and a required field.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_label_field<WS, FIELD>(
    bytes: &[u8],
    label: &'static [u8],
    finder: &crate::OnceLock<Substring>,
    ws_ascii: u128,
    field_ascii: u128,
    whitespace: WS,
    field: FIELD,
) -> usize
where
    WS: Fn(char) -> bool,
    FIELD: Fn(char) -> bool,
{
    let mut count = 0;
    let mut from = 0;
    while let Some(start) = find_fixed_prefix(bytes, from, label, finder) {
        let mut at = start + label.len();
        while at < bytes.len() {
            let b = bytes[at];
            if b < 0x80 && ws_ascii != 0 {
                if ((ws_ascii >> b) & 1) == 0 {
                    break;
                }
                at += 1;
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !whitespace(character) {
                    break;
                }
                at += width;
            }
        }
        let field_start = at;
        while at < bytes.len() {
            let b = bytes[at];
            if b < 0x80 && field_ascii != 0 {
                if ((field_ascii >> b) & 1) == 0 {
                    break;
                }
                at += 1;
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !field(character) {
                    break;
                }
                at += width;
            }
        }
        if at > field_start {
            count += 1;
            from = at;
        } else {
            from = start + 1;
        }
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "generated grammar fields stay explicit and keep the reverse-anchored scan inline"
)]
/// Find a literal-prefixed captured class run at the end of the haystack.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn find_end_prefixed_class_run(
    bytes: &[u8],
    from: usize,
    prefix: &Substring,
    prefix_len: usize,
    field_mask: u128,
    trailing_mask: u128,
    field: fn(char) -> bool,
    trailing: fn(char) -> bool,
    end_z: bool,
    terminator: u8,
) -> Option<(usize, usize, usize, usize)> {
    let prev_char = |end: usize| -> Option<(usize, char)> {
        if end <= from {
            return None;
        }
        let prev = bytes[end - 1];
        if prev.is_ascii() {
            return Some((end - 1, prev as char));
        }
        let mut start = end - 1;
        while start > from && (bytes[start] & 0xC0) == 0x80 {
            start -= 1;
        }
        let (character, width) = crate::helpers::decode_char(bytes, start);
        (start + width == end).then_some((start, character))
    };
    let is_field = |character: char| {
        if character.is_ascii() {
            (field_mask >> (character as u8)) & 1 != 0
        } else {
            field(character)
        }
    };
    let is_trailing = |character: char| {
        if character.is_ascii() {
            (trailing_mask >> (character as u8)) & 1 != 0
        } else {
            trailing(character)
        }
    };
    let verify_from = |start: usize| -> Option<(usize, usize, usize, usize)> {
        let field_start = start + prefix_len;
        let mut field_end = field_start;
        while field_end < bytes.len() {
            let (matches, width) = if bytes[field_end].is_ascii() {
                ((field_mask >> bytes[field_end]) & 1 != 0, 1)
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, field_end);
                (field(character), width)
            };
            if !matches {
                break;
            }
            field_end += width;
        }
        if field_end == field_start {
            return None;
        }
        let mut end = field_end;
        if end < bytes.len() {
            let (matches, width) = if bytes[end].is_ascii() {
                ((trailing_mask >> bytes[end]) & 1 != 0, 1)
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, end);
                (trailing(character), width)
            };
            if matches {
                end += width;
            }
        }
        (end == bytes.len()
            || (end_z && bytes.get(end) == Some(&terminator) && end + 1 == bytes.len()))
        .then_some((start, end, field_start, field_end))
    };

    let needle = prefix.needle();
    let prefix_ends_with_field = needle.last().is_some_and(|&last| {
        if last.is_ascii() {
            (field_mask >> last) & 1 != 0
        } else {
            let mut start = needle.len() - 1;
            while start > 0 && (needle[start] & 0xC0) == 0x80 {
                start -= 1;
            }
            let (character, _) = crate::helpers::decode_char(needle, start);
            field(character)
        }
    });

    let mut candidate_ends = [usize::MAX; 2];
    let mut candidate_end_count = 0usize;
    if end_z && bytes.len() > from && bytes[bytes.len() - 1] == terminator {
        candidate_ends[candidate_end_count] = bytes.len() - 1;
        candidate_end_count += 1;
    }
    candidate_ends[candidate_end_count] = bytes.len();
    candidate_end_count += 1;

    let mut best: Option<(usize, usize, usize, usize)> = None;
    let mut consider = |matched: (usize, usize, usize, usize)| {
        if best.is_none_or(|current| matched.0 < current.0) {
            best = Some(matched);
        }
    };

    let mut first_prefix: Option<usize> = None;
    for &m_end in &candidate_ends[..candidate_end_count] {
        let mut field_ends = [usize::MAX; 2];
        let mut field_end_count = 0usize;
        if let Some((before_trailing, ch)) = prev_char(m_end)
            && is_trailing(ch)
        {
            field_ends[field_end_count] = before_trailing;
            field_end_count += 1;
        }
        field_ends[field_end_count] = m_end;
        field_end_count += 1;

        for &field_end in &field_ends[..field_end_count] {
            let mut run_start = field_end;
            let mut min_start = first_prefix.map_or(from, |at| {
                if prefix_ends_with_field {
                    at
                } else {
                    at + prefix_len
                }
            });
            while run_start > min_start
                && let Some((prev, ch)) = prev_char(run_start)
                && is_field(ch)
            {
                run_start = prev;
                if first_prefix.is_none() && field_end - run_start >= 64 {
                    let Some(found) = prefix.find(&bytes[..field_end], from) else {
                        return best;
                    };
                    first_prefix = Some(found);
                    min_start = if prefix_ends_with_field {
                        found
                    } else {
                        found + prefix_len
                    };
                    if run_start <= min_start {
                        run_start = min_start;
                        break;
                    }
                }
            }
            if run_start == field_end {
                continue;
            }
            if prefix_ends_with_field {
                let search_from = run_start.saturating_sub(prefix_len).max(from);
                let mut cursor = search_from;
                while let Some(start) = prefix.find(&bytes[..field_end], cursor) {
                    if let Some(matched) = verify_from(start) {
                        consider(matched);
                        break;
                    }
                    cursor = start + 1;
                }
            } else if run_start >= from + prefix_len
                && bytes[run_start - prefix_len..run_start] == *needle
                && let Some(matched) = verify_from(run_start - prefix_len)
            {
                consider(matched);
            }
        }
    }
    best
}

/// Count a fixed record containing two Unicode-word fields separated by
/// required Unicode whitespace and fixed literals.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_word_record<WS, WORD>(
    bytes: &[u8],
    opener: &'static [u8],
    first_prefix: &[u8],
    middle: &[u8],
    finder: &crate::OnceLock<Substring>,
    whitespace: WS,
    word: WORD,
) -> usize
where
    WS: Fn(char) -> bool,
    WORD: Fn(char) -> bool,
{
    fn consume<F>(bytes: &[u8], mut at: usize, predicate: &F) -> (usize, usize)
    where
        F: Fn(char) -> bool,
    {
        let mut count = 0;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !predicate(character) {
                break;
            }
            at += width;
            count += 1;
        }
        (at, count)
    }

    let mut count = 0;
    let mut from = 0;
    while let Some(start) = find_fixed_prefix(bytes, from, opener, finder) {
        let (mut at, whitespace_count) = consume(bytes, start + opener.len(), &whitespace);
        if whitespace_count == 0 || !bytes[at..].starts_with_short(first_prefix) {
            from = start + 1;
            continue;
        }
        at += first_prefix.len();
        let (word_end, word_count) = consume(bytes, at, &word);
        let (space_end, second_whitespace_count) = consume(bytes, word_end, &whitespace);
        if word_count == 0
            || second_whitespace_count == 0
            || !bytes[space_end..].starts_with_short(middle)
        {
            from = start + 1;
            continue;
        }
        let second_start = space_end + middle.len();
        let (end, second_word_count) = consume(bytes, second_start, &word);
        if second_word_count == 0 {
            from = start + 1;
            continue;
        }
        count += 1;
        from = end;
    }
    count
}

#[inline(never)]
fn ascii_label_prefix_len(bytes: &[u8], mask: u128) -> usize {
    ascii_mask_prefix_len(bytes, mask)
}

/// Count anchored records with optional bracket and label prefixes followed by
/// fixed-width numeric fields.
#[doc(hidden)]
#[inline(never)]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
#[must_use]
pub fn count_anchored_prefixed_fixed_sequences(
    bytes: &[u8],
    multiline: bool,
    terminator: u8,
    bracket_open: &[u8],
    bracket_close: &[u8],
    bracket_suffix: &[u8],
    label_ascii_mask: u128,
    label: fn(char) -> bool,
    label_suffix: &[u8],
    digit_ascii_mask: u128,
    digit: fn(char) -> bool,
    widths: &[usize],
    separators: &[&[u8]],
    suffix: &[u8],
) -> usize {
    fn consume(
        bytes: &[u8],
        mut at: usize,
        count: usize,
        ascii_mask: u128,
        predicate: fn(char) -> bool,
    ) -> Option<usize> {
        for _ in 0..count {
            let byte = *bytes.get(at)?;
            if byte < 0x80 {
                if (ascii_mask >> byte) & 1 == 0 {
                    return None;
                }
                at += 1;
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !predicate(character) {
                    return None;
                }
                at += width;
            }
        }
        Some(at)
    }

    if bracket_open.is_empty()
        || bracket_close.is_empty()
        || label_suffix.is_empty()
        || widths.is_empty()
        || separators.len() + 1 != widths.len()
    {
        return 0;
    }
    let mut count = 0;
    let mut line_start = 0;
    loop {
        let mut at = line_start;
        if bytes[at..].starts_with_short(bracket_open) {
            let body_start = at + bracket_open.len();
            if let Some(relative) = find_literal(&bytes[body_start..], bracket_close) {
                let close = body_start + relative;
                let tail = close + bracket_close.len();
                if close > body_start && bytes[tail..].starts_with_short(bracket_suffix) {
                    at = tail + bracket_suffix.len();
                }
            }
        }

        let label_start = at;
        while at < bytes.len() {
            let byte = bytes[at];
            if byte < 0x80 {
                if (label_ascii_mask >> byte) & 1 == 0 {
                    break;
                }
                at += 1;
                if at.trailing_zeros() >= 6 && at - label_start >= 64 {
                    at += ascii_label_prefix_len(&bytes[at..], label_ascii_mask);
                }
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !label(character) {
                    break;
                }
                at += width;
            }
        }
        if at > label_start && bytes[at..].starts_with_short(label_suffix) {
            at += label_suffix.len();
        } else {
            at = label_start;
        }

        let mut valid = true;
        for (index, width) in widths.iter().enumerate() {
            let Some(end) = consume(bytes, at, *width, digit_ascii_mask, digit) else {
                valid = false;
                break;
            };
            at = end;
            if let Some(separator) = separators.get(index) {
                if !bytes[at..].starts_with_short(separator) {
                    valid = false;
                    break;
                }
                at += separator.len();
            }
        }
        if valid && bytes[at..].starts_with_short(suffix) {
            count += 1;
        }
        if !multiline {
            break;
        }
        let Some(relative) = crate::helpers::simd::memchr(terminator, &bytes[line_start..]) else {
            break;
        };
        line_start += relative + 1;
        if line_start >= bytes.len() {
            break;
        }
    }
    count
}

/// Count alternation branches represented by [`PrefixedClassTail`] values.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_prefixed_class_tails(
    bytes: &[u8],
    first_bytes: &[u8],
    branches: &[PrefixedClassTail],
) -> usize {
    let end = |start| prefixed_class_tail_end(bytes, branches, start);
    match *first_bytes {
        [first] => prefixed_class_windows_count(bytes, [first], end),
        [first, second] => prefixed_class_windows_count(bytes, [first, second], end),
        [first, second, third] => prefixed_class_windows_count(bytes, [first, second, third], end),
        _ => count_prefixed_class_tails_with(bytes, branches, |haystack| {
            haystack.iter().position(|byte| first_bytes.contains(byte))
        }),
    }
}

/// Two-candidate variant of [`count_prefixed_class_tails`].
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_prefixed_class_tails2(
    bytes: &[u8],
    first: u8,
    second: u8,
    second_group: usize,
    branches: &[PrefixedClassTail],
) -> usize {
    let (first_group, second_group) = branches.split_at(second_group);
    let mut follows = None;
    prefixed_class_windows_count(bytes, [first, second], |start| {
        let [first_follow, second_follow] = *follows.get_or_insert_with(|| {
            [first_group, second_group].map(|group| {
                group
                    .iter()
                    .fold(0, |follow, branch| follow | branch.follow)
            })
        });
        let (group, follow) = if bytes[start] == first {
            (first_group, first_follow)
        } else {
            (second_group, second_follow)
        };
        let next = bytes.get(start + 1).copied();
        if !admits(follow, next) {
            return None;
        }
        prefixed_class_tail_end_in_group(bytes, group, start, next)
    })
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Counts the leftmost non-overlapping matches that `end` finds at the
/// positions of `needles`, each match ending past its start.
///
/// After one search finds a candidate, the candidates of the next 64 bytes
/// come from one mask, so a rejected candidate costs no further search.
#[inline(always)]
fn prefixed_class_windows_count<const N: usize>(
    bytes: &[u8],
    needles: [u8; N],
    mut end: impl FnMut(usize) -> Option<usize>,
) -> usize {
    let mut state = super::super::count_kernel::ForwardCount::new();
    // Bit `i` of `pending` is a candidate at `base + i`, at or past
    // `state.from()`; no candidate lies between them and `searched`.
    let mut base = 0;
    let mut pending = 0_u64;
    let mut searched = 0;
    loop {
        if pending == 0 {
            let from = state.from().max(searched);
            let Some(offset) = bytes
                .get(from..)
                .and_then(|haystack| match needles.as_slice() {
                    [first] => crate::helpers::simd::memchr(*first, haystack),
                    [first, second] => crate::helpers::simd::memchr2(*first, *second, haystack),
                    [first, second, third] => {
                        crate::helpers::simd::memchr3(*first, *second, *third, haystack)
                    }
                    _ => haystack.iter().position(|byte| needles.contains(byte)),
                })
            else {
                break;
            };
            base = from + offset;
            pending = crate::helpers::simd::byte_set_window(needles, bytes, base);
            searched = base + 64;
        }
        let start = base + pending.trailing_zeros() as usize;
        pending &= pending - 1;
        if let Some(end) = end(start) {
            state.accept_nonempty(start, end);
            let skipped = end - base;
            pending = if skipped < 64 {
                pending & (u64::MAX << skipped)
            } else {
                0
            };
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Whether `next`, the byte after a first prefix byte or `None` at the end,
/// is in a [`PrefixedClassTail::follow`] mask.
#[inline(always)]
fn admits(follow: u128, next: Option<u8>) -> bool {
    match next {
        Some(byte) if byte < 0x80 => ascii_mask_has(follow, byte),
        _ => follow == u128::MAX,
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Whether bit `byte` of an ASCII membership mask is set, for `byte < 0x80`.
///
/// Testing the selected half executes fewer instructions than shifting the
/// whole `u128`.
#[inline(always)]
fn ascii_mask_has(mask: u128, byte: u8) -> bool {
    debug_assert!(byte < 0x80);
    let half = if byte & 64 == 0 {
        mask as u64
    } else {
        (mask >> 64) as u64
    };
    (half >> (byte & 63)) & 1 != 0
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn prefixed_class_tail_end(
    bytes: &[u8],
    branches: &[PrefixedClassTail],
    start: usize,
) -> Option<usize> {
    let candidate_byte = bytes[start];
    let first_branch = branches.partition_point(|branch| branch.prefix[0] < candidate_byte);
    let group_len =
        branches[first_branch..].partition_point(|branch| branch.prefix[0] == candidate_byte);
    prefixed_class_tail_end_in_group(
        bytes,
        &branches[first_branch..first_branch + group_len],
        start,
        bytes.get(start + 1).copied(),
    )
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn prefixed_class_tail_end_in_group(
    bytes: &[u8],
    branches: &[PrefixedClassTail],
    start: usize,
    next: Option<u8>,
) -> Option<usize> {
    for branch in branches {
        if !admits(branch.follow, next)
            || !bytes[start + 1..].starts_with_short(&branch.prefix[1..])
        {
            continue;
        }
        let mut at = start + branch.prefix.len();
        let mut consumed = 0;
        while at < bytes.len() && consumed < branch.max {
            let byte = bytes[at];
            if byte >= 128 || !ascii_mask_has(branch.class_mask, byte) {
                break;
            }
            at += 1;
            consumed += 1;
        }
        if consumed >= branch.min && bytes[at..].starts_with_short(branch.terminator) {
            return Some(at + branch.terminator.len());
        }
    }
    None
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn count_prefixed_class_tails_with(
    bytes: &[u8],
    branches: &[PrefixedClassTail],
    mut find: impl FnMut(&[u8]) -> Option<usize>,
) -> usize {
    let mut state = super::super::count_kernel::ForwardCount::new();
    while state.from() < bytes.len() {
        let Some(offset) = find(&bytes[state.from()..]) else {
            break;
        };
        let start = state.from() + offset;
        if let Some(end) = prefixed_class_tail_end(bytes, branches, start) {
            state.accept_nonempty(start, end);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}

#[cfg(test)]
mod tests {
    use super::{FixedFieldPiece, unit_fields_reject};

    #[test]
    fn optional_fields_with_excluded_ascii_keep_the_following_literal_at_the_same_position() {
        let field = FixedFieldPiece::Run {
            ascii_mask: (1u128 << b' ') | (1u128 << b'\t'),
            ascii_only: false,
            min: 0,
            max: usize::MAX,
            predicate: char::is_whitespace,
        };
        let pieces = [field, FixedFieldPiece::Literal(b"<part>")];
        assert!(unit_fields_reject(br"\s*<part>", 0, &pieces));
        assert!(unit_fields_reject(b"missing", 0, &pieces));
        assert!(!unit_fields_reject(b"<part>", 0, &pieces));
        assert!(!unit_fields_reject(b" <part>", 0, &pieces));
        assert!(!unit_fields_reject("\u{2003}<part>".as_bytes(), 0, &pieces));
    }

    #[test]
    fn sequence_end_unbounded_optional_run_backtracks_only_when_literal_starts_in_prefix() {
        use super::{FixedFieldBranch, count_fixed_field_sequences};
        use crate::helpers::literal::LiteralSet;

        const COLON_OPT: FixedFieldPiece = FixedFieldPiece::Run {
            ascii_mask: 1u128 << b':',
            ascii_only: true,
            min: 0,
            max: 1,
            predicate: |c| c == ':',
        };
        const EQ_OPT: FixedFieldPiece = FixedFieldPiece::Run {
            ascii_mask: 1u128 << b'=',
            ascii_only: true,
            min: 0,
            max: 1,
            predicate: |c| c == '=',
        };
        const NOT_EQ_STAR: FixedFieldPiece = FixedFieldPiece::Run {
            ascii_mask: u128::MAX ^ (1u128 << b'='),
            ascii_only: false,
            min: 0,
            max: usize::MAX,
            predicate: |c| c != '=',
        };
        static PIECES: &[FixedFieldPiece] = &[
            FixedFieldPiece::Literal(b"xmlns"),
            COLON_OPT,
            NOT_EQ_STAR,
            FixedFieldPiece::Literal(b"=\""),
        ];
        static OVERLAP_PIECES: &[FixedFieldPiece] = &[
            FixedFieldPiece::Literal(b"xmlns"),
            EQ_OPT,
            NOT_EQ_STAR,
            FixedFieldPiece::Literal(b"=\""),
        ];
        let finder = LiteralSet::new(&["xmlns"], false);
        let branch = [FixedFieldBranch {
            pieces: PIECES,
            anchor_piece: 0,
        }];
        let overlap_branch = [FixedFieldBranch {
            pieces: OVERLAP_PIECES,
            anchor_piece: 0,
        }];
        // No `=` anywhere after `xmlns:`, so shortening `:?` cannot help.
        assert_eq!(
            count_fixed_field_sequences(b"xmlns:foo", &finder, &branch, None),
            0
        );
        // `=` appears later after `xmlns:foo`, matched without backtracking.
        assert_eq!(
            count_fixed_field_sequences(b"xmlns:foo=\"x\"", &finder, &branch, None),
            1
        );
        // When `=` IS inside `min_pos..end`, backtracking must still succeed.
        assert_eq!(
            count_fixed_field_sequences(b"xmlns=\"x\"", &finder, &overlap_branch, None),
            1
        );
    }
}
