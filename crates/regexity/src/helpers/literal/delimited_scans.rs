use super::fixed_field_scans::folded_ascii_prefix_end;
use super::substring::ShortCompare;
use super::{Substring, find_literal};
/// One greedy field in a fixed-delimiter sequence.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct DelimitedField {
    /// ASCII membership bitmap.
    pub ascii_mask: u128,
    /// Minimum Unicode scalar count.
    pub min: usize,
    /// Maximum Unicode scalar count.
    pub max: usize,
    /// Full Unicode membership predicate.
    pub predicate: fn(char) -> bool,
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Count delimited lists containing at least two nonempty word fields.
#[doc(hidden)]
#[inline(always)]
#[must_use]
pub fn count_delimited_word_lists<F>(
    bytes: &[u8],
    opener: u8,
    separator: u8,
    closer: u8,
    ascii_mask: u128,
    word: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    let mut count = 0;
    let mut from = 0;
    let mut candidate_from = 0;
    while let Some(offset) = crate::helpers::simd::memchr(separator, &bytes[candidate_from..]) {
        let first_separator = candidate_from + offset;
        candidate_from = first_separator + 1;
        if first_separator < from {
            continue;
        }
        let mut first_start = first_separator;
        while first_start > from {
            let byte = bytes[first_start - 1];
            if byte < 0x80 {
                if (ascii_mask >> byte) & 1 == 0 {
                    break;
                }
                first_start -= 1;
            } else {
                let previous = crate::helpers::prev_char_boundary(bytes, first_start);
                let character = crate::helpers::decode_char(bytes, previous).0;
                if !word(character) {
                    break;
                }
                first_start = previous;
            }
        }
        if first_start == first_separator || first_start == 0 || bytes[first_start - 1] != opener {
            continue;
        }
        let start = first_start - 1;
        let mut at = first_separator + 1;
        let mut fields = 1;
        let end = loop {
            let field_start = at;
            while at < bytes.len() {
                let byte = bytes[at];
                if byte < 0x80 {
                    if (ascii_mask >> byte) & 1 == 0 {
                        break;
                    }
                    at += 1;
                } else {
                    let (character, length) = crate::helpers::decode_char(bytes, at);
                    if !word(character) {
                        break;
                    }
                    at += length;
                }
            }
            if at == field_start {
                break None;
            }
            fields += 1;
            match bytes.get(at) {
                Some(byte) if *byte == separator => at += 1,
                Some(byte) if *byte == closer && fields >= 2 => break Some(at + 1),
                _ => break None,
            }
        };
        if let Some(end) = end {
            count += 1;
            from = end;
        } else {
            from = start + 1;
        }
    }
    count
}

/// Count a fixed opener followed by greedy fields and fixed separators.
#[doc(hidden)]
#[expect(
    clippy::too_many_lines,
    reason = "delimited field scanner keeps short-haystack and general counting loops together"
)]
#[inline(never)]
#[must_use]
pub fn count_delimited_fields(
    bytes: &[u8],
    finder: &Substring,
    opener_len: usize,
    probe: u8,
    probe_offset: usize,
    fields: &[DelimitedField],
    separators: &[&[u8]],
) -> usize {
    if fields.is_empty() || fields.len() != separators.len() {
        return 0;
    }
    #[expect(
        clippy::inline_always,
        reason = "small branch avoids an out-of-line closure frame per candidate"
    )]
    #[inline(always)]
    fn next_opener(
        bytes: &[u8],
        finder: &Substring,
        opener_len: usize,
        probe: u8,
        probe_offset: usize,
        from: usize,
    ) -> Option<usize> {
        if opener_len == 1 {
            crate::helpers::simd::memchr(probe, &bytes[from..]).map(|at| from + at)
        } else {
            finder.find_with_byte_probe(bytes, from, probe, probe_offset)
        }
    }
    let Some(mut start) = next_opener(bytes, finder, opener_len, probe, probe_offset, 0) else {
        return 0;
    };
    if bytes.len() - start >= 64
        && let Some(&required) = separators
            .iter()
            .filter(|sep| sep.len() > opener_len && sep.len() >= 2)
            .max_by_key(|sep| sep.len())
        && memchr::memmem::find(&bytes[start + opener_len..], required).is_none()
    {
        return 0;
    }
    let mut count = 0usize;
    let mut from: usize;
    loop {
        let mut at = start + opener_len;
        let mut valid = true;
        for (index, field) in fields.iter().enumerate() {
            let field_start = at;
            let mut field_count = 0usize;
            if field.max == usize::MAX && field.min == 0 && index + 1 < fields.len() {
                while at < bytes.len() {
                    let byte = bytes[at];
                    if byte < 0x80 {
                        if !super::super::count_kernel::in_ascii_mask(field.ascii_mask, byte) {
                            break;
                        }
                        at += 1;
                    } else {
                        let (character, width) = crate::helpers::decode_char(bytes, at);
                        if !(field.predicate)(character) {
                            break;
                        }
                        at += width;
                    }
                }
            } else {
                while at < bytes.len() && field_count < field.max {
                    let byte = bytes[at];
                    if byte < 0x80 {
                        if !super::super::count_kernel::in_ascii_mask(field.ascii_mask, byte) {
                            break;
                        }
                        at += 1;
                    } else {
                        let (character, width) = crate::helpers::decode_char(bytes, at);
                        if !(field.predicate)(character) {
                            break;
                        }
                        at += width;
                    }
                    field_count += 1;
                }
                if field_count < field.min {
                    valid = false;
                    break;
                }
            }
            let separator = separators[index];
            if separator.is_empty() {
                continue;
            }
            let mut separator_matches = bytes[at..].starts_with_short(separator);
            if !separator_matches && index + 1 == fields.len() {
                while field_count > field.min {
                    at = crate::helpers::prev_char_boundary(bytes, at);
                    field_count -= 1;
                    separator_matches = bytes[at..].starts_with_short(separator);
                    if separator_matches {
                        break;
                    }
                }
            }
            if !separator_matches {
                valid = false;
                break;
            }
            at += separator.len();
            debug_assert!(at > field_start);
        }
        if valid {
            count += 1;
            from = at;
        } else {
            from = start + 1;
        }
        let Some(next) = next_opener(bytes, finder, opener_len, probe, probe_offset, from) else {
            break;
        };
        start = next;
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count two greedy fields separated and terminated by fixed literals.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_two_delimited_fields(
    bytes: &[u8],
    finder: &Substring,
    opener_len: usize,
    probe: u8,
    probe_offset: usize,
    first: DelimitedField,
    middle: &[u8],
    second: DelimitedField,
    closer: &[u8],
) -> usize {
    fn member(bytes: &[u8], at: usize, field: DelimitedField) -> Option<usize> {
        let byte = bytes[at];
        if byte < 0x80 {
            ((field.ascii_mask >> byte) & 1 != 0).then_some(1)
        } else {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            (field.predicate)(character).then_some(width)
        }
    }

    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(start) = if opener_len == 1 {
        finder.find(bytes, from)
    } else {
        finder.find_with_byte_probe(bytes, from, probe, probe_offset)
    } {
        let mut at = start + opener_len;
        let mut first_count = 0usize;
        while at < bytes.len() && first_count < first.max {
            let Some(width) = member(bytes, at, first) else {
                break;
            };
            at += width;
            first_count += 1;
        }
        if first_count < first.min || !bytes[at..].starts_with(middle) {
            from = start + 1;
            continue;
        }

        at += middle.len();
        let mut second_count = 0usize;
        while at < bytes.len() && second_count < second.max {
            let Some(width) = member(bytes, at, second) else {
                break;
            };
            at += width;
            second_count += 1;
        }
        if second_count < second.min {
            from = start + 1;
            continue;
        }
        if !bytes[at..].starts_with(closer) {
            while second_count > second.min {
                at = crate::helpers::prev_char_boundary(bytes, at);
                second_count -= 1;
                if bytes[at..].starts_with(closer) {
                    break;
                }
            }
        }
        if bytes[at..].starts_with(closer) {
            let end = at + closer.len();
            count += 1;
            from = end;
        } else {
            from = start + 1;
        }
    }
    count
}

/// Count a greedy outer field whose first branch is a nested delimiter pair.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_nested_delimited(bytes: &[u8], opener: u8, closer: u8, terminator: u8) -> usize {
    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(relative) =
        crate::helpers::simd::memchr(opener, bytes.get(from..).unwrap_or(&[]))
    {
        let start = from + relative;
        let line_end = crate::helpers::simd::memchr(terminator, &bytes[start + 1..])
            .map_or(bytes.len(), |at| start + 1 + at);
        let last_closer = crate::helpers::simd::memrchr(closer, &bytes[start + 1..line_end])
            .map(|at| start + 1 + at);
        let end = if bytes.get(start + 1) == Some(&opener) {
            last_closer
                .and_then(|last| {
                    memchr::memrchr_iter(closer, &bytes[start + 1..=last])
                        .map(|at| start + 1 + at)
                        .find(|&at| at > start + 1 && bytes[at - 1] == closer)
                })
                .map(|at| at + 1)
                .or_else(|| last_closer.filter(|&at| at >= start + 2).map(|at| at + 1))
        } else {
            last_closer.filter(|&at| at >= start + 2).map(|at| at + 1)
        };
        if let Some(end) = end {
            count += 1;
            from = end;
        } else {
            from = line_end.saturating_add(1);
        }
    }
    count
}

/// Count same-delimiter fields with an optional active escape branch.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_quoted_delimited(
    bytes: &[u8],
    delimiter: u8,
    terminator: u8,
    escape: Option<u8>,
    escape_active: bool,
    plain_allows_terminator: bool,
) -> usize {
    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(relative) =
        crate::helpers::simd::memchr(delimiter, bytes.get(from..).unwrap_or(&[]))
    {
        let mut at = from + relative + 1;
        loop {
            let event = if escape_active && plain_allows_terminator {
                crate::helpers::simd::memchr2(
                    delimiter,
                    escape.expect("active escape has a byte"),
                    &bytes[at..],
                )
            } else if escape_active {
                crate::helpers::simd::memchr3(
                    delimiter,
                    terminator,
                    escape.expect("active escape has a byte"),
                    &bytes[at..],
                )
            } else {
                crate::helpers::simd::memchr2(delimiter, terminator, &bytes[at..])
            };
            let Some(relative) = event else {
                return count;
            };
            at += relative;
            if bytes[at] == delimiter {
                count += 1;
                from = at + 1;
                break;
            }
            if bytes[at] == terminator {
                from = at + 1;
                break;
            }
            let escaped = at + 1;
            if escaped >= bytes.len() || bytes[escaped] == terminator {
                from = escaped.saturating_add(1);
                break;
            }
            at = escaped
                + if bytes[escaped] < 0x80 {
                    1
                } else {
                    crate::helpers::decode_char(bytes, escaped).1
                };
        }
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count two nonempty excluded fields separated by whitespace containing a marker.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_whitespace_separated_delimited_fields(
    bytes: &[u8],
    opener: u8,
    first_closer: u8,
    second_opener: u8,
    second_closer: u8,
    required_whitespace: u8,
    whitespace_ascii_mask: u128,
    whitespace: fn(char) -> bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some(relative) = crate::helpers::simd::memchr(opener, &bytes[from..]) {
        let start = from + relative;
        let first_body = start + 1;
        let Some(first_offset) = crate::helpers::simd::memchr(first_closer, &bytes[first_body..])
        else {
            break;
        };
        let first_end = first_body + first_offset;
        if first_end == first_body {
            from = start + 1;
            continue;
        }
        let mut at = first_end + 1;
        let mut saw_required = false;
        while at < bytes.len() {
            let byte = bytes[at];
            if byte < 0x80 {
                if (whitespace_ascii_mask >> byte) & 1 == 0 {
                    break;
                }
                saw_required |= byte == required_whitespace;
                at += 1;
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !whitespace(character) {
                    break;
                }
                at += width;
            }
        }
        if !saw_required || bytes.get(at) != Some(&second_opener) {
            from = start + 1;
            continue;
        }
        let second_body = at + 1;
        let Some(second_offset) =
            crate::helpers::simd::memchr(second_closer, &bytes[second_body..])
        else {
            break;
        };
        let second_end = second_body + second_offset;
        if second_end == second_body {
            from = start + 1;
            continue;
        }
        count += 1;
        from = second_end + 1;
    }
    count
}

/// Count whitespace-prefixed lazy delimited spans with a fixed closing suffix.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_whitespace_delimited_suffix(
    bytes: &[u8],
    delimiter: u8,
    body_excluded: u8,
    suffix: &[u8],
    suffix_anchor: u8,
    suffix_anchor_offset: usize,
    is_whitespace: impl Fn(char) -> bool,
) -> usize {
    #[inline]
    fn whitespace_start(
        bytes: &[u8],
        mut at: usize,
        floor: usize,
        is_whitespace: &impl Fn(char) -> bool,
    ) -> Option<usize> {
        let end = at;
        while at > floor {
            let previous = super::super::unicode::prev_char_boundary(bytes, at);
            let character = super::super::unicode::decode_char(bytes, previous).0;
            if !is_whitespace(character) {
                break;
            }
            at = previous;
        }
        (at < end).then_some(at)
    }

    let mut count = 0usize;
    let mut match_floor = 0usize;
    let mut candidate_from = 0usize;
    while let Some(offset) = crate::helpers::simd::memchr(suffix_anchor, &bytes[candidate_from..]) {
        let anchor = candidate_from + offset;
        candidate_from = anchor + 1;
        let Some(closing) = anchor.checked_sub(suffix_anchor_offset) else {
            continue;
        };
        if closing < match_floor
            || !bytes
                .get(closing..)
                .is_some_and(|tail| tail.starts_with(suffix))
        {
            continue;
        }
        let content_start =
            crate::helpers::simd::memrchr(body_excluded, &bytes[match_floor..closing])
                .map_or(match_floor, |newline| match_floor + newline + 1);
        let mut delimiter_from = content_start;
        while let Some(offset) =
            crate::helpers::simd::memchr(delimiter, &bytes[delimiter_from..closing])
        {
            let opening = delimiter_from + offset;
            delimiter_from = opening + 1;
            if whitespace_start(bytes, opening, match_floor, &is_whitespace).is_some() {
                count += 1;
                match_floor = closing + suffix.len();
                candidate_from = match_floor;
                break;
            }
        }
    }
    count
}

/// Count records with a nonempty separator-excluding left field and a
/// terminator-excluding tail.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_delimiter_lines(bytes: &[u8], separator: u8, terminator: u8) -> usize {
    let mut count = 0usize;
    let mut from = 0usize;
    while from < bytes.len() {
        let Some(offset) = crate::helpers::simd::memchr(separator, &bytes[from..]) else {
            break;
        };
        let separator_at = from + offset;
        if separator_at == from {
            from += 1;
            while bytes.get(from) == Some(&separator) {
                from += 1;
            }
            continue;
        }
        let Some(end_offset) = crate::helpers::simd::memchr(terminator, &bytes[separator_at + 1..])
        else {
            break;
        };
        count += 1;
        from = separator_at + 1 + end_offset + 1;
    }
    count
}

/// Find the next stop byte from `from`, or `bytes.len()` if none, using SIMD for
/// 1–3 stop bytes.
///
/// `from` past the end of `bytes` yields `bytes.len()` (no stop byte can follow),
/// matching the bounds tolerance of the other scanners in this module.
#[inline]
#[must_use]
pub fn scan_to(bytes: &[u8], from: usize, stops: &[u8]) -> usize {
    if from >= bytes.len() {
        return bytes.len();
    }
    let hay = &bytes[from..];
    let found = match stops {
        [] => None,
        [a] => crate::helpers::simd::memchr(*a, hay),
        [a, b] => crate::helpers::simd::memchr2(*a, *b, hay),
        [a, b, c] => crate::helpers::simd::memchr3(*a, *b, *c, hay),
        _ => hay.iter().position(|x| stops.contains(x)),
    };
    found.map_or(bytes.len(), |i| from + i)
}

/// The part of `bytes` before its first stop byte, or all of `bytes` when the
/// input is short or no stop byte occurs within its first kilobyte.
///
/// A caller that knows no match can contain a stop byte uses this to confine
/// presence scans, and the bounded window caps what the slicing itself costs.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn stop_prefix<'a>(bytes: &'a [u8], stops: &[u8]) -> &'a [u8] {
    if bytes.len() <= 256 {
        return bytes;
    }
    let window = bytes.len().min(1024);
    let stop = scan_to(&bytes[..window], 0, stops);
    if stop < window { &bytes[..stop] } else { bytes }
}

/// Count non-overlapping `opening ... closing` spans.
#[inline]
#[must_use]
pub fn count_delimited(bytes: &[u8], openings: &[u8], closings: &[u8]) -> usize {
    let mut at = 0;
    let mut count = 0;
    while at < bytes.len() {
        let opening = scan_to(bytes, at, openings);
        if opening == bytes.len() {
            break;
        }
        let closing = scan_to(bytes, opening + 1, closings);
        if closing == bytes.len() {
            break;
        }
        count += 1;
        at = closing + 1;
    }
    count
}

/// Count nonempty spans between fixed ASCII delimiter bytes.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_nonempty_delimited(bytes: &[u8], opener: u8, closer: u8) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some(relative) = crate::helpers::simd::memchr(opener, &bytes[from..]) {
        let opening = from + relative;
        let Some(relative) = crate::helpers::simd::memchr(closer, &bytes[opening + 1..]) else {
            break;
        };
        let closing = opening + relative + 1;
        if closing > opening + 1 {
            count += 1;
            from = closing + 1;
        } else {
            from = opening + 1;
        }
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count escaped same-delimiter spans with bracketed subspans and an ASCII tail.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_escaped_delimited_class(
    bytes: &[u8],
    delimiter: u8,
    escape: u8,
    bracket_open: u8,
    bracket_close: u8,
    outer_forbidden: &[u8],
    inner_forbidden: &[u8],
    escaped_forbidden: u8,
    tail_mask: u128,
) -> usize {
    let advance_scalar = |at: usize| {
        if bytes[at] < 0x80 {
            at + 1
        } else {
            at + super::super::unicode::decode_char(bytes, at).1
        }
    };
    let mut count = 0;
    let mut from = 0;
    while let Some(offset) =
        crate::helpers::simd::memchr(delimiter, bytes.get(from..).unwrap_or_default())
    {
        let open = from + offset;
        let mut at = open + 1;
        let mut nonempty = false;
        let mut retry = None;
        let close = loop {
            let Some(&byte) = bytes.get(at) else {
                break None;
            };
            if byte == delimiter {
                if nonempty {
                    break Some(at);
                }
                retry = Some(at);
                break None;
            }
            if byte == escape {
                let escaped = at + 1;
                let Some(&escaped_byte) = bytes.get(escaped) else {
                    break None;
                };
                if escaped_byte == delimiter {
                    retry.get_or_insert(escaped);
                }
                if escaped_byte == escaped_forbidden {
                    retry = Some(escaped + 1);
                    break None;
                }
                at = advance_scalar(escaped);
                nonempty = true;
                continue;
            }
            if byte == bracket_open {
                let mut inner = at + 1;
                let mut nested_retry = None;
                let closed = loop {
                    let Some(&inner_byte) = bytes.get(inner) else {
                        break false;
                    };
                    if inner_byte == bracket_close {
                        inner += 1;
                        break true;
                    }
                    if inner_byte == escape {
                        let escaped = inner + 1;
                        let Some(&escaped_byte) = bytes.get(escaped) else {
                            break false;
                        };
                        if escaped_byte == delimiter {
                            nested_retry.get_or_insert(escaped);
                        }
                        if escaped_byte == escaped_forbidden {
                            inner = escaped + 1;
                            break false;
                        }
                        inner = advance_scalar(escaped);
                        continue;
                    }
                    if inner_byte == delimiter && nested_retry.is_none() {
                        nested_retry = Some(inner);
                    }
                    if inner_forbidden.contains(&inner_byte) {
                        inner += 1;
                        break false;
                    }
                    inner = advance_scalar(inner);
                };
                retry = retry.or(nested_retry);
                if !closed {
                    retry = retry.or(Some(inner));
                    break None;
                }
                at = inner;
                nonempty = true;
                continue;
            }
            if outer_forbidden.contains(&byte) {
                retry = Some(at + 1);
                break None;
            }
            at = advance_scalar(at);
            nonempty = true;
        };
        let Some(close) = close else {
            let Some(next) = retry else {
                break;
            };
            from = next;
            continue;
        };
        let mut end = close + 1;
        while let Some(&byte) = bytes.get(end)
            && byte < 0x80
            && (tail_mask >> byte) & 1 != 0
        {
            end += 1;
        }
        count += 1;
        from = end;
    }
    count
}

/// Count same-delimiter spans whose first body character belongs to `ranges`.
#[inline(never)]
#[must_use]
pub fn count_required_class_delimited(
    bytes: &[u8],
    delimiter: u8,
    ranges: &[(char, char)],
    required_leads: &[u8],
) -> usize {
    if ranges.iter().all(|&(lo, _)| !lo.is_ascii()) {
        let lead_found = match required_leads {
            [lead] => crate::helpers::simd::memchr(*lead, bytes).is_some(),
            [first, second] => crate::helpers::simd::memchr2(*first, *second, bytes).is_some(),
            [first, second, third] => {
                crate::helpers::simd::memchr3(*first, *second, *third, bytes).is_some()
            }
            _ => !bytes.is_ascii(),
        };
        if !lead_found {
            return 0;
        }
    }
    let mut count = 0;
    let mut from = 0;
    let mut dense_delimiters = false;
    while from < bytes.len() {
        let open = if dense_delimiters {
            let mut at = from;
            while at < bytes.len() && bytes[at] != delimiter {
                at += 1;
            }
            at
        } else {
            crate::helpers::simd::memchr(delimiter, &bytes[from..])
                .map_or(bytes.len(), |at| from + at)
        };
        if open == bytes.len() {
            break;
        }
        dense_delimiters = open - from < 64;
        if open + 1 == bytes.len() {
            break;
        }
        let body = open + 1;
        let (character, width) = super::super::unicode::decode_char(bytes, body);
        if !ranges
            .iter()
            .any(|&(lo, hi)| lo <= character && character <= hi)
        {
            from = body;
            continue;
        }
        let Some(close_offset) = crate::helpers::simd::memchr(delimiter, &bytes[body + width..])
        else {
            break;
        };
        let close = body + width + close_offset;
        count += 1;
        from = close + 1;
    }
    count
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Count folded keywords with required leading whitespace and a delimited tail.
#[doc(hidden)]
#[inline(always)]
#[must_use]
pub fn count_folded_keyword_delimited<L, T>(
    bytes: &[u8],
    keyword: &[u8],
    opener: u8,
    closer: u8,
    leading_whitespace: L,
    trailing_whitespace: T,
) -> usize
where
    L: Fn(char) -> bool,
    T: Fn(char) -> bool,
{
    if keyword.is_empty() {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    while let Some(offset) = crate::helpers::simd::memchr(opener, &bytes[from..]) {
        let opener_at = from + offset;
        let mut keyword_end = opener_at;
        while keyword_end > 0 {
            let byte = bytes[keyword_end - 1];
            if byte.is_ascii() {
                if matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
                    keyword_end -= 1;
                    continue;
                }
                break;
            }
            let previous = crate::helpers::prev_char_boundary(bytes, keyword_end);
            let character = crate::helpers::decode_char(bytes, previous).0;
            if !trailing_whitespace(character) {
                break;
            }
            keyword_end = previous;
        }

        let mut keyword_start = keyword_end;
        if let Some(candidate) = bytes.get(keyword_end.saturating_sub(keyword.len())..keyword_end)
            && candidate.len() == keyword.len()
            && candidate.is_ascii()
        {
            if !candidate.eq_ignore_ascii_case(keyword) {
                from = opener_at + 1;
                continue;
            }
            keyword_start -= keyword.len();
        } else {
            let mut valid = true;
            for &expected in keyword.iter().rev() {
                if keyword_start == 0 {
                    valid = false;
                    break;
                }
                let previous = crate::helpers::prev_char_boundary(bytes, keyword_start);
                let character = crate::helpers::decode_char(bytes, previous).0;
                if !crate::helpers::backref::eq_ignore_case(character, expected as char) {
                    valid = false;
                    break;
                }
                keyword_start = previous;
            }
            if !valid {
                from = opener_at + 1;
                continue;
            }
        }

        let mut match_start = keyword_start;
        while match_start > 0 {
            let byte = bytes[match_start - 1];
            if byte.is_ascii() {
                if matches!(byte, b' ' | b'\t' | b'\n' | b'\r' | 0x0B | 0x0C) {
                    match_start -= 1;
                    continue;
                }
                break;
            }
            let previous = crate::helpers::prev_char_boundary(bytes, match_start);
            let character = crate::helpers::decode_char(bytes, previous).0;
            if !leading_whitespace(character) {
                break;
            }
            match_start = previous;
        }
        if match_start == keyword_start {
            from = opener_at + 1;
            continue;
        }
        let body_start = opener_at + 1;
        let Some(offset) = crate::helpers::simd::memchr(closer, &bytes[body_start..]) else {
            break;
        };
        count += 1;
        from = body_start + offset + 1;
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count folded paired blocks with class-bearing labels and a lazy dot-all
/// body.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_paired_block_delimiters<F>(
    bytes: &[u8],
    begin_marker: &[u8],
    begin_prefix: &[u8],
    begin_suffix: &[u8],
    end_marker: &[u8],
    end_prefix: &[u8],
    end_suffix: &[u8],
    label: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    if let Some(&lead) = begin_prefix.get(begin_marker.len())
        && lead.is_ascii_alphabetic()
        && !matches!(lead.to_ascii_lowercase(), b'k' | b's')
        && crate::helpers::simd::memchr2(
            lead.to_ascii_lowercase(),
            lead.to_ascii_uppercase(),
            bytes,
        )
        .is_none()
    {
        return 0;
    }

    fn next_marker(bytes: &[u8], from: usize, marker: &[u8]) -> Option<usize> {
        if bytes
            .get(from..)
            .is_some_and(|tail| tail.starts_with(marker))
        {
            Some(from)
        } else {
            find_literal(&bytes[from..], marker).map(|relative| from + relative)
        }
    }

    fn label_suffix_end<F>(bytes: &[u8], start: usize, suffix: &[u8], label: &F) -> Option<usize>
    where
        F: Fn(char) -> bool,
    {
        let mut at = start;
        let mut latest = None;
        loop {
            if let Some(end) = folded_ascii_prefix_end(bytes, at, suffix) {
                latest = Some(end);
            }
            if at >= bytes.len() {
                break;
            }
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !label(character) {
                break;
            }
            at += width;
        }
        latest
    }

    let mut state = super::super::count_kernel::ForwardCount::new();
    while let Some(begin) = next_marker(bytes, state.from(), begin_marker) {
        let Some(label_start) = folded_ascii_prefix_end(bytes, begin, begin_prefix) else {
            state.reject_byte(begin);
            continue;
        };
        let Some(body_start) = label_suffix_end(bytes, label_start, begin_suffix, &label) else {
            state.reject_byte(begin);
            continue;
        };

        let mut end_from = body_start;
        let end = loop {
            let Some(candidate) = next_marker(bytes, end_from, end_marker) else {
                return state.finish();
            };
            let Some(label_start) = folded_ascii_prefix_end(bytes, candidate, end_prefix) else {
                end_from = candidate + 1;
                continue;
            };
            let Some(end) = label_suffix_end(bytes, label_start, end_suffix, &label) else {
                end_from = candidate + 1;
                continue;
            };
            break end;
        };
        state.accept_nonempty(begin, end);
    }
    state.finish()
}

/// Find a bounded, delimiter-excluding field followed by an ASCII terminal
/// character and its next delimiter.
#[doc(hidden)]
#[must_use]
pub fn find_bounded_delimited_punctuation(
    bytes: &[u8],
    from: usize,
    delimiters: &[u8],
    punctuation_mask: u128,
    min: usize,
    max: usize,
) -> Option<(usize, usize)> {
    let next_delimiter = |at: usize| {
        let remaining = bytes.get(at..)?;
        let offset = match delimiters {
            [a] => crate::helpers::simd::memchr(*a, remaining),
            [a, b] => crate::helpers::simd::memchr2(*a, *b, remaining),
            [a, b, c] => crate::helpers::simd::memchr3(*a, *b, *c, remaining),
            _ => None,
        }?;
        Some(at + offset)
    };
    let mut search = from;
    while let Some(start) = next_delimiter(search) {
        let close = next_delimiter(start + 1)?;
        if close >= start + 2 {
            let terminal = close - 1;
            if bytes[terminal].is_ascii() && punctuation_mask & (1u128 << bytes[terminal]) != 0 {
                let mut at = start + 1;
                let mut length = 0;
                while at < terminal && length <= max {
                    let (_, width) = crate::helpers::decode_char(bytes, at);
                    at += width;
                    length += 1;
                }
                if at == terminal && (min..=max).contains(&length) {
                    return Some((start, close + 1));
                }
            }
        }
        search = close;
    }
    None
}

/// One opener and repeated-byte closer for a delimited span.
#[doc(hidden)]
#[derive(Debug)]
pub struct DelimitedSpanBranch {
    /// Literal bytes required at the candidate start.
    pub opener: &'static [u8],
    /// Byte repeated one or more times at the start of the closer.
    pub closer_byte: u8,
    /// Literal suffix required after the repeated closer byte.
    pub closer_suffix: &'static [u8],
}

/// One deterministic field following a delimited branch opener.
#[doc(hidden)]
#[derive(Debug)]
pub enum DeterministicDelimitedAtom {
    /// A fixed ASCII literal.
    Literal {
        /// Literal bytes.
        bytes: &'static [u8],
        /// Whether ASCII case is ignored.
        folded: bool,
    },
    /// A bounded run of one ASCII byte.
    ByteRun {
        /// Repeated byte.
        byte: u8,
        /// Minimum repetitions.
        min: usize,
        /// Maximum repetitions.
        max: usize,
    },
    /// A bounded run represented by an ASCII membership mask.
    ClassRun {
        /// ASCII membership mask.
        mask: u128,
        /// Minimum repetitions.
        min: usize,
        /// Maximum repetitions.
        max: usize,
    },
    /// A greedy run excluding one ASCII byte.
    ExcludedRun {
        /// Excluded byte.
        excluded: u8,
    },
}

/// One deterministic delimited alternative.
#[doc(hidden)]
#[derive(Debug)]
pub struct DeterministicDelimitedBranch {
    /// Literal candidate opener.
    pub opener: &'static [u8],
    /// Whether ASCII case is ignored in the opener.
    pub folded_opener: bool,
    /// Fields following the opener.
    pub atoms: &'static [DeterministicDelimitedAtom],
}

/// Count fixed-opener spans ending at the first valid repeated-byte closer.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_delimited_spans(
    bytes: &[u8],
    openers: &super::LiteralSet,
    branches: &[DelimitedSpanBranch],
) -> usize {
    let mut count = 0;
    let mut from = 0;
    let mut exhausted = 0u64;
    while let Some(start) = find_delimited_span_candidate(bytes, from, openers, branches, exhausted)
    {
        let mut matched = None;
        for (index, branch) in branches.iter().enumerate() {
            if exhausted & (1u64 << index) != 0 || !bytes[start..].starts_with(branch.opener) {
                continue;
            }
            let mut at = start + branch.opener.len();
            let end = loop {
                let Some(offset) = crate::helpers::simd::memchr(branch.closer_byte, &bytes[at..])
                else {
                    exhausted |= 1u64 << index;
                    break None;
                };
                let closer = at + offset;
                let mut suffix = closer + 1;
                while bytes.get(suffix) == Some(&branch.closer_byte) {
                    suffix += 1;
                }
                if bytes[suffix..].starts_with(branch.closer_suffix) {
                    break Some(suffix + branch.closer_suffix.len());
                }
                at = suffix;
            };
            if end.is_some() {
                matched = end;
                break;
            }
        }
        if let Some(end) = matched {
            count += 1;
            from = end;
        } else {
            if exhausted.count_ones() as usize == branches.len() {
                break;
            }
            from = start + 1;
        }
    }
    count
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn find_delimited_span_candidate(
    bytes: &[u8],
    from: usize,
    openers: &super::LiteralSet,
    branches: &[DelimitedSpanBranch],
    exhausted: u64,
) -> Option<usize> {
    if branches.len() <= 3
        && branches
            .iter()
            .enumerate()
            .all(|(index, branch)| exhausted & (1u64 << index) != 0 || branch.opener.len() >= 2)
    {
        return branches
            .iter()
            .enumerate()
            .filter(|(index, _)| exhausted & (1u64 << index) == 0)
            .filter_map(|(_, branch)| {
                find_literal(&bytes[from..], branch.opener).map(|offset| from + offset)
            })
            .min();
    }
    let mut first_bytes = [0u8; 3];
    let mut first_len = 0;
    for (index, branch) in branches.iter().enumerate() {
        if exhausted & (1u64 << index) != 0 {
            continue;
        }
        let first = *branch.opener.first()?;
        if first_bytes[..first_len].contains(&first) {
            first_len = 4;
            break;
        }
        if first_len == first_bytes.len() {
            first_len = 4;
            break;
        }
        first_bytes[first_len] = first;
        first_len += 1;
    }
    if (1..=3).contains(&first_len) {
        let matches = |start| {
            branches.iter().enumerate().any(|(index, branch)| {
                exhausted & (1u64 << index) == 0 && bytes[start..].starts_with(branch.opener)
            })
        };
        let haystack = &bytes[from..];
        match first_bytes[..first_len] {
            [first] => memchr::memchr_iter(first, haystack)
                .map(|offset| from + offset)
                .find(|start| matches(*start)),
            [first, second] => memchr::memchr2_iter(first, second, haystack)
                .map(|offset| from + offset)
                .find(|start| matches(*start)),
            [first, second, third] => memchr::memchr3_iter(first, second, third, haystack)
                .map(|offset| from + offset)
                .find(|start| matches(*start)),
            _ => unreachable!(),
        }
    } else if exhausted == 0 {
        openers.find(bytes, from).map(|(start, _)| start)
    } else {
        branches
            .iter()
            .enumerate()
            .filter(|(index, _)| exhausted & (1u64 << index) == 0)
            .filter_map(|(_, branch)| {
                find_literal(&bytes[from..], branch.opener).map(|offset| from + offset)
            })
            .min()
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count alternatives composed of deterministic ASCII fields and excluded runs.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_deterministic_delimited(
    bytes: &[u8],
    openers: &super::LiteralSet,
    branches: &[DeterministicDelimitedBranch],
) -> usize {
    let mut count = 0;
    let mut from = 0;
    let mut exhausted = 0u64;
    let cached_scan = bytes.len() <= 256 && branches.len() <= 3;
    let mut candidates = [usize::MAX; 3];
    let mut short_failures = [0u8; 3];
    if cached_scan {
        for (index, branch) in branches.iter().enumerate() {
            candidates[index] = find_short_delimited_opener(bytes, branch).unwrap_or(usize::MAX);
        }
    }
    loop {
        let start = if cached_scan {
            for (index, branch) in branches.iter().enumerate() {
                if exhausted & (1u64 << index) != 0 {
                    candidates[index] = usize::MAX;
                } else if candidates[index] < from {
                    candidates[index] = find_short_delimited_opener(&bytes[from..], branch)
                        .map_or(usize::MAX, |offset| from + offset);
                }
            }
            candidates
                .iter()
                .copied()
                .min()
                .filter(|&start| start != usize::MAX)
        } else {
            find_deterministic_delimited_candidate(bytes, from, openers, branches, exhausted)
        };
        let Some(start) = start else {
            break;
        };
        let mut matched = None;
        for (index, branch) in branches.iter().enumerate() {
            if exhausted & (1u64 << index) != 0
                || if cached_scan {
                    candidates[index] != start
                } else {
                    !bytes[start..]
                        .get(..branch.opener.len())
                        .is_some_and(|candidate| {
                            if branch.folded_opener {
                                candidate.eq_ignore_ascii_case(branch.opener)
                            } else {
                                candidate == branch.opener
                            }
                        })
                }
            {
                continue;
            }
            let mut at = start + branch.opener.len();
            let mut valid = true;
            for atom in branch.atoms {
                match atom {
                    DeterministicDelimitedAtom::Literal {
                        bytes: literal,
                        folded,
                    } => {
                        let Some(candidate) = bytes[at..].get(..literal.len()) else {
                            valid = false;
                            break;
                        };
                        if if *folded {
                            candidate.eq_ignore_ascii_case(literal)
                        } else {
                            candidate == *literal
                        } {
                            at += literal.len();
                        } else {
                            let check_exhaustion = !cached_scan || {
                                short_failures[index] = short_failures[index].saturating_add(1);
                                short_failures[index] >= 4
                            };
                            if check_exhaustion
                                && !contains_delimited_literal(&bytes[at..], literal, *folded)
                            {
                                exhausted |= 1u64 << index;
                            }
                            valid = false;
                            break;
                        }
                    }
                    DeterministicDelimitedAtom::ByteRun { byte, min, max } => {
                        let begin = at;
                        while at < bytes.len() && at - begin < *max && bytes[at] == *byte {
                            at += 1;
                        }
                        if at - begin < *min {
                            valid = false;
                            break;
                        }
                    }
                    DeterministicDelimitedAtom::ClassRun { mask, min, max } => {
                        let begin = at;
                        while at < bytes.len() && at - begin < *max {
                            let byte = bytes[at];
                            if byte >= 128 || (mask >> byte) & 1 == 0 {
                                break;
                            }
                            at += 1;
                        }
                        if at - begin < *min {
                            valid = false;
                            break;
                        }
                    }
                    DeterministicDelimitedAtom::ExcludedRun { excluded } => {
                        let Some(offset) = crate::helpers::simd::memchr(*excluded, &bytes[at..])
                        else {
                            exhausted |= 1u64 << index;
                            valid = false;
                            break;
                        };
                        at += offset;
                    }
                }
            }
            if valid {
                matched = Some(at);
                break;
            }
        }
        if let Some(end) = matched {
            count += 1;
            from = end;
        } else {
            if exhausted.count_ones() as usize == branches.len() {
                break;
            }
            from = start + 1;
        }
    }
    count
}

#[inline]
fn find_short_delimited_opener(
    bytes: &[u8],
    branch: &DeterministicDelimitedBranch,
) -> Option<usize> {
    let [
        DeterministicDelimitedAtom::ByteRun { byte, min: 0, max },
        DeterministicDelimitedAtom::Literal {
            bytes: literal,
            folded,
        },
        ..,
    ] = branch.atoms
    else {
        return find_delimited_literal(bytes, branch.opener, branch.folded_opener);
    };
    let Some(&required) = literal.first().filter(|_| *max > 0) else {
        return find_delimited_literal(bytes, branch.opener, branch.folded_opener);
    };
    let equal = |actual: u8, expected: u8| {
        if *folded {
            actual.eq_ignore_ascii_case(&expected)
        } else {
            actual == expected
        }
    };
    let mut from = 0;
    while let Some(offset) =
        find_delimited_literal(&bytes[from..], branch.opener, branch.folded_opener)
    {
        let start = from + offset;
        let at = start + branch.opener.len();
        let possible = bytes.get(at).is_some_and(|&first| {
            if first == *byte {
                bytes.get(at + 1).is_some_and(|&second| {
                    (*max >= 2 && second == *byte) || equal(second, required)
                })
            } else {
                equal(first, required)
                    && literal.get(1).is_none_or(|&second| {
                        bytes
                            .get(at + 1)
                            .is_some_and(|&actual| equal(actual, second))
                    })
            }
        });
        if possible {
            return Some(start);
        }
        from = start + 1;
    }
    None
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn find_deterministic_delimited_candidate(
    bytes: &[u8],
    from: usize,
    openers: &super::LiteralSet,
    branches: &[DeterministicDelimitedBranch],
    exhausted: u64,
) -> Option<usize> {
    if exhausted == 0 && (bytes.len() > 256 || branches.len() > 3) {
        return openers.find(bytes, from).map(|(start, _)| start);
    }
    branches
        .iter()
        .enumerate()
        .filter(|(index, _)| exhausted & (1u64 << index) == 0)
        .filter_map(|(_, branch)| {
            find_delimited_literal(&bytes[from..], branch.opener, branch.folded_opener)
                .map(|offset| from + offset)
        })
        .min()
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn contains_delimited_literal(bytes: &[u8], literal: &[u8], folded: bool) -> bool {
    find_delimited_literal(bytes, literal, folded).is_some()
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn find_delimited_literal(bytes: &[u8], literal: &[u8], folded: bool) -> Option<usize> {
    if let &[byte] = literal {
        return if folded && byte.is_ascii_alphabetic() {
            crate::helpers::simd::memchr2(
                byte.to_ascii_lowercase(),
                byte.to_ascii_uppercase(),
                bytes,
            )
        } else {
            crate::helpers::simd::memchr(byte, bytes)
        };
    }
    if !folded && (bytes.len() > 256 || literal.len() > 16 || literal.is_empty()) {
        return find_literal(bytes, literal);
    }
    let first = *literal.first()?;
    let lower = if folded {
        first.to_ascii_lowercase()
    } else {
        first
    };
    let upper = if folded {
        first.to_ascii_uppercase()
    } else {
        first
    };
    let mut from = 0;
    let mut misses = 0;
    loop {
        let relative = if lower == upper {
            crate::helpers::simd::memchr(lower, &bytes[from..])
        } else {
            crate::helpers::simd::memchr2(lower, upper, &bytes[from..])
        }?;
        let start = from + relative;
        if bytes[start..]
            .get(..literal.len())
            .is_some_and(|candidate| {
                if folded {
                    candidate.starts_with_short(literal) || candidate.eq_ignore_ascii_case(literal)
                } else {
                    candidate.starts_with_short(literal)
                }
            })
        {
            return Some(start);
        }
        from = start + 1;
        if !folded {
            misses += 1;
            if misses == 4 {
                return find_literal(&bytes[from..], literal).map(|offset| from + offset);
            }
        }
    }
}

/// Find the last candidate byte in `floor..before`, using SIMD for 1-3 bytes.
///
/// Both bounds are clamped to the haystack. The returned position is absolute.
#[inline]
#[must_use]
pub fn scan_back_to(bytes: &[u8], floor: usize, before: usize, candidates: &[u8]) -> Option<usize> {
    let before = before.min(bytes.len());
    let floor = floor.min(before);
    let hay = &bytes[floor..before];
    let found = match candidates {
        [a] => crate::helpers::simd::memrchr(*a, hay),
        [a, b] => memchr::memrchr2(*a, *b, hay),
        [a, b, c] => memchr::memrchr3(*a, *b, *c, hay),
        _ => hay.iter().rposition(|x| candidates.contains(x)),
    };
    found.map(|i| floor + i)
}

#[cfg(test)]
mod tests {
    use super::{count_delimited, scan_back_to, scan_to};

    #[test]
    fn optional_run_opener_filters_preserve_greedy_bounds_and_folding() {
        use super::{DeterministicDelimitedAtom as Atom, DeterministicDelimitedBranch as Branch};

        static CASES: [[Atom; 2]; 32] = {
            let mut cases = [const {
                [
                    Atom::ByteRun {
                        byte: b' ',
                        min: 0,
                        max: 0,
                    },
                    Atom::Literal {
                        bytes: b"=",
                        folded: false,
                    },
                ]
            }; 32];
            let literals: [&[u8]; 4] = [b"=", b"==", b"Ab", b"Ab!"];
            let mut index = 0;
            while index < cases.len() {
                cases[index] = [
                    Atom::ByteRun {
                        byte: b' ',
                        min: 0,
                        max: [0, 1, 2, usize::MAX][index / 8],
                    },
                    Atom::Literal {
                        bytes: literals[index / 2 % 4],
                        folded: index % 2 == 1,
                    },
                ];
                index += 1;
            }
            cases
        };
        for atoms in &CASES {
            let Atom::ByteRun { max, .. } = atoms[0] else {
                unreachable!()
            };
            let Atom::Literal {
                bytes: literal,
                folded,
            } = atoms[1]
            else {
                unreachable!()
            };
            let literal = core::str::from_utf8(literal)
                .expect("test fixture must compile or produce the expected match");
            let run = if max == usize::MAX {
                " *".to_owned()
            } else {
                format!(" {{0,{max}}}")
            };
            let pattern = format!(
                "{}tag{run}{}",
                if folded { "(?i)" } else { "" },
                regex::escape(literal)
            );
            let reference = regex::Regex::new(&pattern)
                .expect("test fixture must compile or produce the expected match");
            let branches = [Branch {
                opener: b"tag",
                folded_opener: folded,
                atoms,
            }];
            let openers = crate::helpers::LiteralSet::new(&["tag"], folded);
            for text in [
                "",
                "tag=",
                "tag =",
                "tag  =",
                "tag   =",
                "tag    =",
                "tag == tag ab",
                "tag Ab!",
                "TaG aB",
                "tagtag=",
                "tag tag =",
                "tag * tag=",
                "tag =tag =",
                "界tag =tag  ==",
            ] {
                assert_eq!(
                    super::count_deterministic_delimited(text.as_bytes(), &openers, &branches),
                    reference.find_iter(text).count(),
                    "pattern={pattern}, text={text:?}"
                );
            }
        }
    }

    #[test]
    fn cached_delimiter_candidates_preserve_priority_exhaustion_and_overlaps() {
        use super::{DeterministicDelimitedAtom as Atom, DeterministicDelimitedBranch as Branch};

        const BRANCHES: &[Branch] = &[
            Branch {
                opener: b"ab",
                folded_opener: false,
                atoms: &[
                    Atom::Literal {
                        bytes: b"cd",
                        folded: false,
                    },
                    Atom::ExcludedRun { excluded: b';' },
                    Atom::Literal {
                        bytes: b";",
                        folded: false,
                    },
                ],
            },
            Branch {
                opener: b"a",
                folded_opener: false,
                atoms: &[
                    Atom::Literal {
                        bytes: b"b",
                        folded: false,
                    },
                    Atom::ExcludedRun { excluded: b'!' },
                    Atom::Literal {
                        bytes: b"!",
                        folded: false,
                    },
                ],
            },
            Branch {
                opener: b"IN",
                folded_opener: true,
                atoms: &[
                    Atom::ByteRun {
                        byte: b' ',
                        min: 0,
                        max: usize::MAX,
                    },
                    Atom::Literal {
                        bytes: b"=",
                        folded: false,
                    },
                    Atom::ExcludedRun { excluded: b'#' },
                    Atom::Literal {
                        bytes: b"#",
                        folded: false,
                    },
                ],
            },
        ];
        let openers = crate::helpers::LiteralSet::new(&["ab", "a", "IN"], true);
        let reference = regex::Regex::new(r"abcd[^;]*;|ab[^!]*!|(?i:IN) *=[^#]*#")
            .expect("test fixture must compile or produce the expected match");
        let check = |text: &str| {
            assert_eq!(
                super::count_deterministic_delimited(text.as_bytes(), &openers, BRANCHES),
                reference.find_iter(text).count(),
                "{text:?}",
            );
        };
        for text in [
            "",
            "ab",
            "abcdx;",
            "abz!",
            "IN=x#",
            "in =界#",
            "abcd!IN=x#;",
            "abz!abcdmore;",
            "IN=abcd!#;",
            "abx; abcd! no semicolon",
            "in *= in =界# abcd界; abz!",
            "IN!# IN=x# ABcd; ab!",
        ] {
            for padding in [0, 64, 255, 256, 257] {
                check(&format!("{}{text}", ".".repeat(padding)));
            }
        }
        for first in ["ab", "cd", "!", ";", "IN=x#", "in", "=", "界"] {
            for second in ["ab", "cd", "!", ";", "IN=x#", "in", "=", "界"] {
                for third in ["ab", "cd", "!", ";", "IN=x#", "in", "=", "界"] {
                    check(&format!("{first}{second}{third}"));
                }
            }
        }
        check(&format!("{}abz!IN =界#abcd!;", "a".repeat(90)));
        check(&"abz".repeat(64));
    }

    #[test]
    fn short_delimiter_probes_preserve_folding_offsets_and_dense_fallback() {
        for literal in [
            &b"/@!"[..],
            &b"AbCa"[..],
            &b"aaab"[..],
            &b"needle-is-longer-than-sixteen"[..],
        ] {
            for text in [
                String::new(),
                "aaaaaaa".to_owned(),
                format!("{}aaabaaab", "a".repeat(12)),
                "aAabcAabca/@!aaab".to_owned(),
                format!("{}AbCa", "a".repeat(260)),
                "界/@!ЖAbCa".to_owned(),
            ] {
                for folded in [false, true] {
                    for from in 0..=text.len() {
                        let bytes = &text.as_bytes()[from..];
                        let expected = bytes.windows(literal.len()).position(|candidate| {
                            if folded {
                                candidate.eq_ignore_ascii_case(literal)
                            } else {
                                candidate == literal
                            }
                        });
                        assert_eq!(
                            super::find_delimited_literal(bytes, literal, folded),
                            expected,
                            "{literal:?}, {text:?}, {from}, {folded}",
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn scan_to_one_two_three_and_many_stops() {
        // One stop byte.
        assert_eq!(scan_to(b"a,b,c", 0, b","), 1);
        assert_eq!(scan_to(b"a,b,c", 2, b","), 3);
        // Two stop bytes.
        assert_eq!(scan_to(b"a.b,c", 0, b".,"), 1);
        // Three stop bytes.
        assert_eq!(scan_to(b"ab!c.d,e", 0, b"!.,"), 2);
        // Four+ stop bytes (the general `_` arm).
        assert_eq!(scan_to(b"abcdz", 0, b"wxyz"), 4);
        // No stop found -> returns the haystack length.
        assert_eq!(scan_to(b"abc", 0, b","), 3);
        // Found at a non-zero `from`.
        assert_eq!(scan_to(b"xx,y", 1, b","), 2);
    }

    #[test]
    fn scan_to_tolerates_from_past_the_end() {
        // The trailing class-pair prefilter floors `from` at 1 because its second
        // class needs a preceding byte, which put `from` past the end on an empty
        // haystack and panicked on the slice. `from >= len` has no stop byte after
        // it by definition, so it reports the length like any other exhausted scan.
        for stops in [&b","[..], &b".,"[..], &b"!.,"[..], &b"wxyz"[..]] {
            assert_eq!(scan_to(b"", 0, stops), 0);
            assert_eq!(scan_to(b"", 1, stops), 0);
            assert_eq!(scan_to(b"abc", 3, stops), 3);
            assert_eq!(scan_to(b"abc", 99, stops), 3);
        }
    }

    #[test]
    fn delimited_count_matches_unescaped_non_overlapping_spans() {
        assert_eq!(count_delimited(br#""""#, b"\"", b"\""), 1);
        assert_eq!(count_delimited(br#""""""#, b"\"", b"\""), 2);
        assert_eq!(count_delimited(br#""unterminated"#, b"\"", b"\""), 0);
        assert_eq!(
            count_delimited("\"élève\"\"東京\"".as_bytes(), b"\"", b"\""),
            2
        );
        // Backslash is an ordinary interior byte for `"[^"]*"`.
        assert_eq!(count_delimited(br#""a\"b""#, b"\"", b"\""), 1);
    }

    #[test]
    fn scan_back_to_one_two_three_and_many_candidates() {
        assert_eq!(scan_back_to(b"a,b,c", 0, 5, b","), Some(3));
        assert_eq!(scan_back_to(b"a,b,c", 0, 3, b","), Some(1));
        assert_eq!(scan_back_to(b"a.b,c", 0, 5, b".,"), Some(3));
        assert_eq!(scan_back_to(b"ab!c.d,e", 0, 8, b"!.,"), Some(6));
        assert_eq!(scan_back_to(b"abcdz", 0, 5, b"wxyz"), Some(4));
        assert_eq!(scan_back_to(b"xx,y", 1, 2, b","), None);
    }

    #[test]
    fn scan_back_to_clamps_bounds() {
        assert_eq!(scan_back_to(b"ab,c", 0, 99, b","), Some(2));
        assert_eq!(scan_back_to(b"ab,c", 99, 99, b","), None);
        assert_eq!(scan_back_to(b"", 0, 1, b","), None);
    }
}
