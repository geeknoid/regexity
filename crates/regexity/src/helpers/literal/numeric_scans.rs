use super::{Substring, find_literal};
use crate::helpers::ByteClass;
/// One greedy field in a labeled numeric identifier.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct LabeledNumericField {
    /// ASCII membership bitmap.
    pub ascii_mask: u128,
    /// Minimum Unicode scalar count.
    pub min: u32,
    /// Maximum Unicode scalar count.
    pub max: u32,
    /// Full Unicode membership predicate.
    pub predicate: fn(char) -> bool,
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count folded or exact labels followed by whitespace, optional punctuation,
/// and bounded numeric fields.
fn labeled_numeric_tail(
    bytes: &[u8],
    mut end: usize,
    punctuation: &[u8],
    numeric_prefix: &[u8],
    fields: &[LabeledNumericField],
    separators: &[&[u8]],
    leading_whitespace: fn(char) -> bool,
    trailing_whitespace: fn(char) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> Option<usize> {
    while end < bytes.len() {
        let (character, width) = super::super::unicode::decode_char(bytes, end);
        if !leading_whitespace(character) {
            break;
        }
        end += width;
    }
    if end < bytes.len() && punctuation.contains(&bytes[end]) {
        end += 1;
    }
    while end < bytes.len() {
        let (character, width) = super::super::unicode::decode_char(bytes, end);
        if !trailing_whitespace(character) {
            break;
        }
        end += width;
    }
    if !bytes[end..].starts_with(numeric_prefix) {
        return None;
    }
    end += numeric_prefix.len();

    for (index, field) in fields.iter().enumerate() {
        let mut field_count = 0;
        while field_count < field.max && end < bytes.len() {
            let byte = bytes[end];
            if byte < 0x80 {
                if (field.ascii_mask >> byte) & 1 == 0 {
                    break;
                }
                end += 1;
            } else {
                let (character, width) = super::super::unicode::decode_char(bytes, end);
                if !(field.predicate)(character) {
                    break;
                }
                end += width;
            }
            field_count += 1;
        }
        if field_count < field.min {
            return None;
        }
        if let Some(separator) = separators.get(index) {
            if !bytes[end..].starts_with(separator) {
                return None;
            }
            end += separator.len();
        }
    }
    end_boundary(bytes, end).then_some(end)
}

/// Count an ordered finite set of exact labels followed by whitespace,
/// optional punctuation, and bounded numeric fields.
#[doc(hidden)]
#[inline(never)]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
#[must_use]
pub fn count_exact_labeled_numeric_identifiers(
    bytes: &[u8],
    opener: &[u8],
    probe: u8,
    probe_offset: usize,
    labels: &[&[u8]],
    punctuation: &[u8],
    numeric_prefix: &[u8],
    fields: &[LabeledNumericField],
    separators: &[&[u8]],
    leading_whitespace: fn(char) -> bool,
    trailing_whitespace: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    if labels.is_empty() || fields.is_empty() || separators.len() + 1 != fields.len() {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    let mut probe_from = probe_offset;
    while let Some(relative) =
        crate::helpers::simd::memchr(probe, bytes.get(probe_from..).unwrap_or(&[]))
    {
        let occurrence = probe_from + relative;
        probe_from = occurrence + 1;
        let start = occurrence - probe_offset;
        if start < from {
            continue;
        }
        let next_start = start + 1;
        let label_end = labels
            .iter()
            .find(|label| bytes[start..].starts_with(label))
            .map(|label| start + label.len());
        if start_boundary(bytes, start)
            && bytes[start..].starts_with(opener)
            && let Some(label_end) = label_end
            && let Some(end) = labeled_numeric_tail(
                bytes,
                label_end,
                punctuation,
                numeric_prefix,
                fields,
                separators,
                leading_whitespace,
                trailing_whitespace,
                end_boundary,
            )
        {
            count += 1;
            from = end;
            probe_from = probe_from.max(end.saturating_add(probe_offset));
        } else {
            from = next_start;
        }
    }
    count
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count folded or exact labels followed by whitespace, optional punctuation,
/// and bounded numeric fields.
#[doc(hidden)]
#[inline(never)]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
#[must_use]
pub fn count_labeled_numeric_identifiers(
    bytes: &[u8],
    label: &str,
    case_insensitive: bool,
    probe_char_index: usize,
    probe_finders: &[Substring],
    probe_lengths: &[usize],
    punctuation: &[u8],
    numeric_prefix: &[u8],
    fields: &[LabeledNumericField],
    separators: &[&[u8]],
    leading_whitespace: fn(char) -> bool,
    trailing_whitespace: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    fn recover_start(bytes: &[u8], mut at: usize, count: usize) -> Option<usize> {
        for _ in 0..count {
            if at == 0 {
                return None;
            }
            at = super::super::unicode::prev_char_boundary(bytes, at);
        }
        Some(at)
    }

    fn label_end(bytes: &[u8], start: usize, label: &str, case_insensitive: bool) -> Option<usize> {
        if !case_insensitive {
            return bytes[start..]
                .starts_with(label.as_bytes())
                .then_some(start + label.len());
        }
        let mut at = start;
        for expected in label.chars() {
            if at >= bytes.len() {
                return None;
            }
            let (actual, width) = super::super::unicode::decode_char(bytes, at);
            if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                return None;
            }
            at += width;
        }
        Some(at)
    }

    fn next_candidate(
        bytes: &[u8],
        from: usize,
        probe_char_index: usize,
        probe_finders: &[Substring],
        probe_lengths: &[usize],
        search_from: &mut [usize; 8],
        cached: &mut [Option<(usize, usize)>; 8],
    ) -> Option<usize> {
        let mut earliest = None;
        for index in 0..probe_finders.len() {
            if cached[index].is_some_and(|(_, start)| start < from) {
                cached[index] = None;
            }
            while cached[index].is_none() && search_from[index] != usize::MAX {
                let Some(occurrence) = probe_finders[index].find(bytes, search_from[index]) else {
                    search_from[index] = usize::MAX;
                    break;
                };
                search_from[index] = occurrence + probe_lengths[index];
                let Some(start) = recover_start(bytes, occurrence, probe_char_index) else {
                    continue;
                };
                if start >= from {
                    cached[index] = Some((occurrence, start));
                }
            }
            if let Some((_, start)) = cached[index] {
                earliest = Some(earliest.map_or(start, |current: usize| current.min(start)));
            }
        }
        earliest
    }

    if label.is_empty()
        || probe_finders.is_empty()
        || probe_finders.len() > 8
        || probe_finders.len() != probe_lengths.len()
        || fields.is_empty()
        || separators.len() + 1 != fields.len()
    {
        return 0;
    }

    let mut count = 0;
    let mut from = 0;
    let mut search_from = [0; 8];
    let mut cached = [None; 8];
    if case_insensitive && probe_finders.len() > 1 && bytes.len() >= 128 {
        let mut min_len = usize::MAX;
        let mut max_len = 0usize;
        let mut all_ge_two = true;
        let mut shared_ascii_tail: Option<(u8, u8)> = None;
        let mut single_ascii_tail = true;
        for finder in probe_finders {
            let needle = finder.needle();
            if needle.len() < 2 {
                all_ge_two = false;
                break;
            }
            min_len = min_len.min(needle.len());
            max_len = max_len.max(needle.len());
            let b0 = needle[needle.len() - 2];
            let b1 = needle[needle.len() - 1];
            if !b0.is_ascii() || !b1.is_ascii() {
                single_ascii_tail = false;
            } else if let Some((s0, s1)) = shared_ascii_tail {
                if !b0.eq_ignore_ascii_case(&s0) || !b1.eq_ignore_ascii_case(&s1) {
                    single_ascii_tail = false;
                }
            } else {
                shared_ascii_tail = Some((b0, b1));
            }
        }
        if all_ge_two
            && single_ascii_tail
            && let Some((b0, b1)) = shared_ascii_tail
        {
            let Some(tail_pos) =
                crate::helpers::simd::find_folded_ascii_pair_dynamic(bytes, min_len - 2, b0, b1)
            else {
                return 0;
            };
            let min_start = tail_pos.saturating_sub(max_len - 2);
            search_from = [min_start; 8];
        } else if all_ge_two && crate::helpers::simd::PairSetScanner::vectorized() {
            let mut pairs = [[(0usize, 0u8); 2]; 5];
            let mut confirm = [(0usize, 0u8); 5];
            let mut pair_count = 0usize;
            let mut overflow = false;
            for finder in probe_finders {
                let needle = finder.needle();
                let pair = [(0, needle[needle.len() - 2]), (1, needle[needle.len() - 1])];
                if !pairs[..pair_count].contains(&pair) {
                    if pair_count == pairs.len() {
                        overflow = true;
                        break;
                    }
                    pairs[pair_count] = pair;
                    confirm[pair_count] = pair[0];
                    pair_count += 1;
                }
            }
            if !overflow
                && let Some(scanner) = crate::helpers::simd::PairSetScanner::new_with_confirm(
                    &pairs[..pair_count],
                    &confirm[..pair_count],
                )
            {
                let Some(tail_pos) = scanner.find(bytes, min_len - 2) else {
                    return 0;
                };
                let min_start = tail_pos.saturating_sub(max_len - 2);
                search_from = [min_start; 8];
            }
        }
    }
    let exact_probe = (!case_insensitive && bytes.len() >= 1_024)
        .then(|| probe_finders[0].probe)
        .flatten()
        .filter(|(probe, _)| {
            !crate::helpers::simd::byte_count_reaches(&bytes[..bytes.len().min(512)], *probe, 5)
        });
    let mut exact_probe_from = 0;
    let mut tail_misses = 0usize;
    loop {
        let (start, end) = if case_insensitive {
            let Some(start) = next_candidate(
                bytes,
                from,
                probe_char_index,
                probe_finders,
                probe_lengths,
                &mut search_from,
                &mut cached,
            ) else {
                break;
            };
            for entry in &mut cached[..probe_finders.len()] {
                if entry.is_some_and(|(_, candidate)| candidate == start) {
                    *entry = None;
                }
            }
            let Some(end) = label_end(bytes, start, label, true) else {
                let (_, width) = super::super::unicode::decode_char(bytes, start);
                from = start + width;
                continue;
            };
            (start, end)
        } else {
            let start = if let Some((probe, offset)) = exact_probe {
                let Some(start) = (loop {
                    let probe_from = exact_probe_from.max(from.saturating_add(offset));
                    let Some(haystack) = bytes.get(probe_from..) else {
                        break None;
                    };
                    let Some(relative) = crate::helpers::simd::memchr(probe, haystack) else {
                        break None;
                    };
                    let occurrence = probe_from + relative;
                    exact_probe_from = occurrence + 1;
                    let start = occurrence - offset;
                    if bytes[start..].starts_with(label.as_bytes()) {
                        break Some(start);
                    }
                }) else {
                    break;
                };
                start
            } else {
                let Some(start) = probe_finders[0].find(bytes, from) else {
                    break;
                };
                start
            };
            (start, start + label.len())
        };
        let next_start = if start < bytes.len() {
            let (_, width) = super::super::unicode::decode_char(bytes, start);
            start + width
        } else {
            bytes.len()
        };
        if !start_boundary(bytes, start) {
            from = next_start;
            continue;
        }
        if let Some(end) = labeled_numeric_tail(
            bytes,
            end,
            punctuation,
            numeric_prefix,
            fields,
            separators,
            leading_whitespace,
            trailing_whitespace,
            end_boundary,
        ) {
            count += 1;
            tail_misses = 0;
            from = end;
        } else {
            tail_misses += 1;
            if tail_misses == 4 && bytes.len().saturating_sub(end) >= 256 {
                let tail = &bytes[end..];
                if !numeric_prefix.is_empty() {
                    if find_literal(tail, numeric_prefix).is_none() {
                        break;
                    }
                } else if fields[0].min > 0
                    && crate::helpers::is_ascii(tail)
                    && ByteClass::new(fields[0].ascii_mask, 0)
                        .find(tail, 0)
                        .is_none()
                {
                    break;
                }
            }
            from = next_start;
        }
    }
    count
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "independent matching semantics are passed separately by the compiler"
)]
/// Count boundary-prefixed decimal fields by scanning their fixed marker.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_suffix_decimal_fields(
    bytes: &[u8],
    marker: u8,
    decimal_separator: u8,
    digit_ascii_mask: u128,
    digit_ascii_only: bool,
    digit_predicate: fn(char) -> bool,
    has_gap: bool,
    gap_ascii_mask: u128,
    gap_ascii_only: bool,
    gap_predicate: fn(char) -> bool,
    boundary: fn(&[u8], usize) -> bool,
    has_tail: bool,
    tail_ascii_mask: u128,
    tail_ascii_only: bool,
    tail_predicate: fn(char) -> bool,
    tail_excluded: u16,
    end_z: bool,
    terminator: u8,
) -> usize {
    #[inline]
    fn scan_back(
        bytes: &[u8],
        end: usize,
        ascii_mask: u128,
        ascii_only: bool,
        predicate: fn(char) -> bool,
    ) -> (usize, usize) {
        super::super::count_kernel::reverse_field_start(
            bytes,
            end,
            super::super::count_kernel::FieldDescriptor {
                ascii_mask,
                ascii_only,
                min: 0,
                max: usize::MAX,
                predicate,
            },
        )
    }

    let (search_from, search_end) = if has_tail {
        let mut candidate_end = bytes.len();
        if end_z && bytes.last() == Some(&terminator) && tail_ascii_mask >> terminator & 1 == 0 {
            candidate_end -= 1;
        }
        let tail_start = if u8::try_from(tail_excluded).is_ok() {
            crate::helpers::simd::memrchr(tail_excluded as u8, &bytes[..candidate_end])
                .map_or(0, |position| position + 1)
        } else {
            scan_back(
                bytes,
                candidate_end,
                tail_ascii_mask,
                tail_ascii_only,
                tail_predicate,
            )
            .0
        };
        (tail_start.saturating_sub(1), candidate_end)
    } else {
        (0, bytes.len())
    };

    let mut count = 0usize;
    let mut from = search_from;
    while from < search_end {
        let Some(relative) = crate::helpers::simd::memchr(marker, &bytes[from..search_end]) else {
            break;
        };
        let marker_at = from + relative;
        let mut field_end = marker_at;
        if has_gap {
            field_end = scan_back(
                bytes,
                field_end,
                gap_ascii_mask,
                gap_ascii_only,
                gap_predicate,
            )
            .0;
        }
        let (fraction_start, fraction_count) = scan_back(
            bytes,
            field_end,
            digit_ascii_mask,
            digit_ascii_only,
            digit_predicate,
        );
        if fraction_count == 0 {
            from = marker_at + 1;
            continue;
        }
        let field_start = if fraction_start > 0 && bytes[fraction_start - 1] == decimal_separator {
            let (integer_start, integer_count) = scan_back(
                bytes,
                fraction_start - 1,
                digit_ascii_mask,
                digit_ascii_only,
                digit_predicate,
            );
            if integer_count > 0 {
                integer_start
            } else {
                fraction_start
            }
        } else {
            fraction_start
        };
        if boundary(bytes, field_start) {
            count += 1;
            if has_tail {
                return count;
            }
        }
        from = marker_at + 1;
    }
    count
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Count boundary-prefixed decimal fields ending at a fixed byte marker.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_suffix_decimal_fields_simple(
    bytes: &[u8],
    marker: u8,
    decimal_separator: u8,
    digit_ascii_mask: u128,
    digit_ascii_only: bool,
    digit_predicate: fn(char) -> bool,
    boundary: fn(&[u8], usize) -> bool,
) -> usize {
    #[inline(always)]
    fn previous_digit(
        bytes: &[u8],
        end: usize,
        ascii_mask: u128,
        ascii_only: bool,
        predicate: fn(char) -> bool,
    ) -> Option<usize> {
        if end == 0 {
            return None;
        }
        let mut previous = end - 1;
        while previous > 0 && bytes[previous] & 0xc0 == 0x80 {
            previous -= 1;
        }
        let byte = bytes[previous];
        if byte < 0x80 {
            ((ascii_mask >> byte) & 1 != 0).then_some(previous)
        } else if ascii_only || !predicate(super::super::unicode::decode_char(bytes, previous).0) {
            None
        } else {
            Some(previous)
        }
    }

    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(relative) = crate::helpers::simd::memchr(marker, &bytes[from..]) {
        let marker_at = from + relative;
        let Some(mut field_start) = previous_digit(
            bytes,
            marker_at,
            digit_ascii_mask,
            digit_ascii_only,
            digit_predicate,
        ) else {
            from = marker_at + 1;
            continue;
        };
        while let Some(previous) = previous_digit(
            bytes,
            field_start,
            digit_ascii_mask,
            digit_ascii_only,
            digit_predicate,
        ) {
            field_start = previous;
        }
        if field_start > 0
            && bytes[field_start - 1] == decimal_separator
            && let Some(mut integer_start) = previous_digit(
                bytes,
                field_start - 1,
                digit_ascii_mask,
                digit_ascii_only,
                digit_predicate,
            )
        {
            while let Some(previous) = previous_digit(
                bytes,
                integer_start,
                digit_ascii_mask,
                digit_ascii_only,
                digit_predicate,
            ) {
                integer_start = previous;
            }
            field_start = integer_start;
        }
        if boundary(bytes, field_start) {
            count += 1;
        }
        from = marker_at + 1;
    }
    count
}

/// Count a numeric field inside fixed wrappers at the end of the haystack.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_end_wrapped_numeric<DIGIT>(
    bytes: &[u8],
    prefix: &[u8],
    suffix: &[u8],
    end_z: bool,
    terminator: u8,
    digit: DIGIT,
) -> usize
where
    DIGIT: Fn(char) -> bool,
{
    let end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    let Some(digit_end) = end.checked_sub(suffix.len()) else {
        return 0;
    };
    if bytes.get(digit_end..end) != Some(suffix) {
        return 0;
    }
    let mut digit_start = digit_end;
    while digit_start > 0 {
        let previous = crate::helpers::prev_char_boundary(bytes, digit_start);
        let character = crate::helpers::decode_char(bytes, previous).0;
        if !digit(character) {
            break;
        }
        digit_start = previous;
    }
    if digit_start == digit_end {
        return 0;
    }
    usize::from(
        digit_start
            .checked_sub(prefix.len())
            .and_then(|start| bytes.get(start..digit_start))
            .is_some_and(|candidate| candidate == prefix),
    )
}

/// Count an ASCII folded label followed by fixed-width numeric groups.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_folded_fixed_numeric_record(
    bytes: &[u8],
    label_len: usize,
    finder: &crate::helpers::CiSubstring,
    whitespace_mask: u128,
    punctuation: &[u8],
    digit_mask: u128,
    field_widths: &[usize],
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    debug_assert!(bytes.is_ascii());
    let mut count = 0;
    let mut from = 0;
    while let Some(start) = finder.find(bytes, from) {
        let mut at = start + label_len;
        while bytes
            .get(at)
            .is_some_and(|byte| (whitespace_mask >> *byte) & 1 != 0)
        {
            at += 1;
        }
        if bytes.get(at).is_some_and(|byte| punctuation.contains(byte)) {
            at += 1;
        }
        while bytes
            .get(at)
            .is_some_and(|byte| (whitespace_mask >> *byte) & 1 != 0)
        {
            at += 1;
        }
        let mut matched = start_boundary(bytes, start);
        for (index, &width) in field_widths.iter().enumerate() {
            for _ in 0..width {
                if bytes
                    .get(at)
                    .is_none_or(|byte| (digit_mask >> *byte) & 1 == 0)
                {
                    matched = false;
                    break;
                }
                at += 1;
            }
            if !matched {
                break;
            }
            if index + 1 < field_widths.len()
                && bytes
                    .get(at)
                    .is_some_and(|byte| (whitespace_mask >> *byte) & 1 != 0)
            {
                at += 1;
            }
        }
        if matched && end_boundary(bytes, at) {
            count += 1;
            from = at;
        } else {
            from = start + 1;
        }
    }
    count
}

/// Count a fixed prefix, Unicode whitespace, ASCII digits, and one trailing non-digit scalar.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_whitespace_numeric_trailers<SPACE>(
    bytes: &[u8],
    prefix: u8,
    whitespace_mask: u128,
    whitespace: SPACE,
) -> usize
where
    SPACE: Fn(char) -> bool,
{
    let mut count = 0;
    let mut from = 0;
    while let Some(start) =
        crate::helpers::simd::memchr(prefix, &bytes[from..]).map(|relative| from + relative)
    {
        let mut at = start + 1;
        let whitespace_start = at;
        while at < bytes.len() {
            let byte = bytes[at];
            if byte < 0x80 {
                if (whitespace_mask >> byte) & 1 == 0 {
                    break;
                }
                at += 1;
                continue;
            }
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !whitespace(character) {
                break;
            }
            at += width;
        }
        if at == whitespace_start {
            from = start + 1;
            continue;
        }
        let digit_start = at;
        while bytes.get(at).is_some_and(u8::is_ascii_digit) {
            at += 1;
        }
        if at == digit_start {
            from = start + 1;
            continue;
        }
        if at < bytes.len() {
            let (_, width) = crate::helpers::decode_char(bytes, at);
            at += width;
        }
        count += 1;
        from = at;
    }
    count
}

/// Count an ASCII folded label record with an optional middle label and fixed numeric tail.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
#[expect(
    clippy::too_many_lines,
    reason = "keeps folded labeled numeric token verification in one linear scan"
)]
pub fn count_folded_labeled_numeric_tokens(
    bytes: &[u8],
    head: &[u8],
    optional_label: &[u8],
    tail_label: &[u8],
    whitespace_mask: u128,
    punctuation: &[u8],
    digit_width: usize,
    final_class_mask: u128,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    debug_assert!(bytes.is_ascii());
    let Some(&first) = head.first() else {
        return 0;
    };
    let folded_first = if first.is_ascii_lowercase() {
        first.to_ascii_uppercase()
    } else {
        first.to_ascii_lowercase()
    };
    let consume_whitespace = |mut at: usize| {
        while bytes
            .get(at)
            .is_some_and(|byte| (whitespace_mask >> *byte) & 1 != 0)
        {
            at += 1;
        }
        at
    };
    let mut count = 0;
    let mut from = 0;
    let folded_pair = (head.len() >= 2
        && bytes.len() >= 64
        && crate::helpers::simd::PairSetScanner::vectorized())
    .then(|| {
        let mut ranked = [(u16::MAX, 0usize); 2];
        for (offset, &byte) in head.iter().enumerate() {
            let key = (
                super::substring::substring_probe_frequency(byte.to_ascii_lowercase()),
                offset,
            );
            if key < ranked[1] {
                ranked[1] = key;
                ranked.sort_unstable();
            }
        }
        let o0 = ranked[0].1;
        let o1 = ranked[1].1;
        let fold = |b: u8| {
            if b.is_ascii_alphabetic() {
                [b.to_ascii_lowercase(), b.to_ascii_uppercase()]
            } else {
                [b, b]
            }
        };
        let mut pairs = [[(0usize, 0u8); 2]; 4];
        let mut confirm = [(0usize, 0u8); 4];
        let mut pair_count = 0usize;
        for b0 in fold(head[o0]) {
            for b1 in fold(head[o1]) {
                let pair = [(o0, b0), (o1, b1)];
                if !pairs[..pair_count].contains(&pair) {
                    pairs[pair_count] = pair;
                    confirm[pair_count] = pair[0];
                    pair_count += 1;
                }
            }
        }
        crate::helpers::simd::PairSetScanner::new_with_confirm(
            &pairs[..pair_count],
            &confirm[..pair_count],
        )
    })
    .flatten();
    while let Some(start) = if let Some(scanner) = folded_pair.as_ref() {
        scanner.find(bytes, from)
    } else {
        crate::helpers::simd::memchr2(first, folded_first, &bytes[from..])
            .map(|relative| from + relative)
    } {
        let Some(after_head) = start.checked_add(head.len()) else {
            break;
        };
        if !bytes
            .get(start..after_head)
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(head))
        {
            from = start + 1;
            continue;
        }
        let mut at = consume_whitespace(after_head);
        if at == after_head || !start_boundary(bytes, start) {
            from = start + 1;
            continue;
        }
        if !optional_label.is_empty()
            && at
                .checked_add(optional_label.len())
                .and_then(|end| bytes.get(at..end))
                .is_some_and(|candidate| candidate.eq_ignore_ascii_case(optional_label))
        {
            let after_optional = at + optional_label.len();
            let after_space = consume_whitespace(after_optional);
            if after_space > after_optional {
                at = after_space;
            }
        }
        let Some(tail_end) = at.checked_add(tail_label.len()) else {
            break;
        };
        if !bytes
            .get(at..tail_end)
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(tail_label))
        {
            from = start + 1;
            continue;
        }
        at = consume_whitespace(tail_end);
        if bytes.get(at).is_some_and(|byte| punctuation.contains(byte)) {
            at += 1;
        }
        at = consume_whitespace(at);
        let Some(digit_end) = at.checked_add(digit_width) else {
            break;
        };
        if !bytes
            .get(at..digit_end)
            .is_some_and(|digits| digits.iter().all(|byte: &u8| byte.is_ascii_digit()))
        {
            from = start + 1;
            continue;
        }
        at = digit_end;
        let Some(&final_byte) = bytes.get(at) else {
            break;
        };
        if final_byte >= 0x80 || (final_class_mask >> final_byte) & 1 == 0 {
            from = start + 1;
            continue;
        }
        at += 1;
        if end_boundary(bytes, at) {
            count += 1;
            from = at;
        } else {
            from = start + 1;
        }
    }
    count
}

/// Count deterministic fixed-width numeric field sequences.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_anchored_fixed_numeric_sequence<F>(
    bytes: &[u8],
    widths: &[usize],
    separators: &[&[u8]],
    suffix: &[u8],
    anchor: u8,
    terminator: u8,
    digit: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    if widths.is_empty() || separators.len() + 1 != widths.len() {
        return 0;
    }
    let mut at = 0;
    for (field, width) in widths.iter().copied().enumerate() {
        for _ in 0..width {
            if at == bytes.len() {
                return 0;
            }
            let (character, character_width) = crate::helpers::decode_char(bytes, at);
            if !digit(character) {
                return 0;
            }
            at += character_width;
        }
        if let Some(separator) = separators.get(field) {
            if !bytes[at..].starts_with(separator) {
                return 0;
            }
            at += separator.len();
        }
    }
    if !bytes[at..].starts_with(suffix) {
        return 0;
    }
    at += suffix.len();
    usize::from(match anchor {
        1 => at == bytes.len(),
        2 => crate::helpers::is_end_z(bytes, at, terminator),
        _ => false,
    })
}

/// Count deterministic fixed-width numeric field sequences.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_numeric_field_sequences<F>(
    bytes: &[u8],
    widths: &[usize],
    separators: &[&[u8]],
    suffix: &[u8],
    anchor: u8,
    terminator: u8,
    digit: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    fn next_literal(bytes: &[u8], from: usize, literal: &[u8]) -> Option<usize> {
        if bytes[from..].starts_with(literal) {
            Some(from)
        } else if let [byte] = literal {
            crate::helpers::simd::memchr(*byte, &bytes[from..]).map(|relative| from + relative)
        } else {
            find_literal(&bytes[from..], literal).map(|relative| from + relative)
        }
    }

    if widths.is_empty() || separators.len() + 1 != widths.len() {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let Some(candidate) = next_literal(bytes, from, suffix) else {
            break;
        };
        let mut pos = candidate;
        let mut valid = true;
        for field in (0..widths.len()).rev() {
            for _ in 0..widths[field] {
                if pos == 0 {
                    valid = false;
                    break;
                }
                let previous = crate::helpers::prev_char_boundary(bytes, pos);
                let (character, _) = crate::helpers::decode_char(bytes, previous);
                if !digit(character) {
                    valid = false;
                    break;
                }
                pos = previous;
            }
            if !valid {
                break;
            }
            if field > 0 {
                let separator = separators[field - 1];
                let Some(start) = pos.checked_sub(separator.len()) else {
                    valid = false;
                    break;
                };
                if &bytes[start..pos] != separator {
                    valid = false;
                    break;
                }
                pos = start;
            }
        }
        if !valid {
            from = candidate + 1;
            continue;
        }
        let at = candidate + suffix.len();
        let anchored = match anchor {
            0 => true,
            1 => at == bytes.len(),
            2 => crate::helpers::is_end_z(bytes, at, terminator),
            _ => false,
        };
        if !anchored {
            from = candidate + 1;
            continue;
        }
        count += 1;
        if anchor != 0 {
            return count;
        }
        from = at;
    }
    count
}

/// Count prefix-led unbounded numeric fields with optional subfields and ranges.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_optional_numeric_field_sequences<F>(
    bytes: &[u8],
    prefix: &[u8],
    field_separator: &[u8],
    range_separators: &[&[u8]],
    anchor: u8,
    terminator: u8,
    digit: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    fn next_literal(bytes: &[u8], from: usize, literal: &[u8]) -> Option<usize> {
        if bytes[from..].starts_with(literal) {
            Some(from)
        } else if let [byte] = literal {
            crate::helpers::simd::memchr(*byte, &bytes[from..]).map(|relative| from + relative)
        } else {
            find_literal(&bytes[from..], literal).map(|relative| from + relative)
        }
    }

    fn digits<F>(bytes: &[u8], mut at: usize, digit: &F) -> Option<usize>
    where
        F: Fn(char) -> bool,
    {
        let start = at;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !digit(character) {
                break;
            }
            at += width;
        }
        (at != start).then_some(at)
    }

    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let Some(start) = next_literal(bytes, from, prefix) else {
            break;
        };
        let Some(mut at) = digits(bytes, start + prefix.len(), &digit) else {
            from = start + 1;
            continue;
        };
        if bytes[at..].starts_with(field_separator)
            && let Some(end) = digits(bytes, at + field_separator.len(), &digit)
        {
            at = end;
        }
        if let Some(separator) = range_separators
            .iter()
            .find(|separator| bytes[at..].starts_with(separator))
            && let Some(end) = digits(bytes, at + separator.len(), &digit)
        {
            at = end;
            if bytes[at..].starts_with(field_separator)
                && let Some(end) = digits(bytes, at + field_separator.len(), &digit)
            {
                at = end;
            }
        }
        let anchored = match anchor {
            0 => true,
            1 => at == bytes.len(),
            2 => crate::helpers::is_end_z(bytes, at, terminator),
            _ => false,
        };
        if !anchored {
            from = start + 1;
            continue;
        }
        count += 1;
        if anchor != 0 {
            return count;
        }
        from = at;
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
/// Count fixed-width numeric fields around a required separator.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_centered_fixed_numeric_sequences<F>(
    bytes: &[u8],
    widths: &[usize],
    separators: &[&[u8]],
    optional_prefix: &[u8],
    optional_suffix: &[u8],
    probe: usize,
    ascii_mask: u128,
    digit: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    fn consume_forward<F>(
        bytes: &[u8],
        mut at: usize,
        width: usize,
        ascii_mask: u128,
        digit: &F,
    ) -> Option<usize>
    where
        F: Fn(char) -> bool,
    {
        for _ in 0..width {
            let byte = *bytes.get(at)?;
            if byte < 0x80 && (ascii_mask >> byte) & 1 != 0 {
                at += 1;
                continue;
            }
            if byte.is_ascii() {
                return None;
            }
            let (character, scalar_width) = crate::helpers::decode_char(bytes, at);
            if !digit(character) {
                return None;
            }
            at += scalar_width;
        }
        Some(at)
    }

    fn consume_backward<F>(
        bytes: &[u8],
        mut at: usize,
        width: usize,
        ascii_mask: u128,
        digit: &F,
    ) -> Option<usize>
    where
        F: Fn(char) -> bool,
    {
        for _ in 0..width {
            let previous = at.checked_sub(1)?;
            if bytes[previous] < 0x80 && (ascii_mask >> bytes[previous]) & 1 != 0 {
                at = previous;
                continue;
            }
            if bytes[previous].is_ascii() {
                return None;
            }
            let previous = crate::helpers::prev_char_boundary(bytes, at);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !digit(character) {
                return None;
            }
            at = previous;
        }
        Some(at)
    }

    if widths.len() < 2
        || separators.len() + 1 != widths.len()
        || probe >= separators.len()
        || separators[probe].is_empty()
    {
        return 0;
    }
    let probe_literal = separators[probe];
    let mut count = 0;
    let mut from = 0;
    let mut record = |candidate: usize| {
        if bytes
            .get(candidate.wrapping_sub(1))
            .is_some_and(|byte| byte.is_ascii() && (ascii_mask >> byte) & 1 == 0)
            || bytes
                .get(candidate + probe_literal.len())
                .is_some_and(|byte| byte.is_ascii() && (ascii_mask >> byte) & 1 == 0)
        {
            return;
        }
        let Some(mut start) = consume_backward(bytes, candidate, widths[probe], ascii_mask, &digit)
        else {
            return;
        };
        let mut valid = true;
        for field in (0..probe).rev() {
            let separator = separators[field];
            let Some(separator_start) = start.checked_sub(separator.len()) else {
                valid = false;
                break;
            };
            if bytes.get(separator_start..start) != Some(separator) {
                valid = false;
                break;
            }
            let Some(field_start) =
                consume_backward(bytes, separator_start, widths[field], ascii_mask, &digit)
            else {
                valid = false;
                break;
            };
            start = field_start;
        }
        if !valid {
            return;
        }
        if !optional_prefix.is_empty()
            && let Some(prefix_start) = start.checked_sub(optional_prefix.len())
            && bytes.get(prefix_start..start) == Some(optional_prefix)
        {
            start = prefix_start;
        }
        if start < from {
            return;
        }

        let mut at = candidate + probe_literal.len();
        for field in probe + 1..widths.len() {
            let Some(end) = consume_forward(bytes, at, widths[field], ascii_mask, &digit) else {
                valid = false;
                break;
            };
            at = end;
            if field + 1 < widths.len() {
                let separator = separators[field];
                if !bytes[at..].starts_with(separator) {
                    valid = false;
                    break;
                }
                at += separator.len();
            }
        }
        if !valid {
            return;
        }
        if !optional_suffix.is_empty() && bytes[at..].starts_with(optional_suffix) {
            at += optional_suffix.len();
        }
        count += 1;
        from = at;
    };
    if let [byte] = probe_literal {
        let sample = &bytes[..bytes.len().min(512)];
        if crate::helpers::simd::byte_count_reaches(sample, *byte, 16) {
            for (candidate, &input) in bytes.iter().enumerate() {
                if input == *byte {
                    record(candidate);
                }
            }
        } else {
            for candidate in memchr::memchr_iter(*byte, bytes) {
                record(candidate);
            }
        }
    } else {
        let finder = memchr::memmem::Finder::new(probe_literal);
        for candidate in finder.find_iter(bytes) {
            record(candidate);
        }
    }
    count
}

/// One numeric field following a fixed separator.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct NumericTokenField<'a> {
    /// Literal before this field.
    pub separator: &'a [u8],
    /// Minimum number of characters.
    pub min: usize,
    /// Maximum number of characters.
    pub max: usize,
    /// Whether the entire separator and field are optional together.
    pub group_optional: bool,
    /// Whether the separator is independently optional.
    pub separator_optional: bool,
    /// Whether the field is independently optional.
    pub field_optional: bool,
    /// Field character predicate.
    pub predicate: fn(char) -> bool,
}

/// Optional repeated class tail after numeric fields.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct NumericTokenTail<'a> {
    /// Separator between repeated tail fields.
    pub separator: &'a [u8],
    /// Tail character predicate.
    pub predicate: fn(char) -> bool,
}

/// Validate an anchored numeric value with an optional product operand.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_anchored_numeric_product(
    bytes: &[u8],
    decimal_separators: &[u8],
    spacing: u8,
    product: u8,
    end_z: bool,
    terminator: u8,
    digit: fn(char) -> bool,
) -> usize {
    fn consume_digits(bytes: &[u8], mut at: usize, digit: fn(char) -> bool) -> (usize, usize) {
        let start = at;
        while at < bytes.len() {
            if bytes[at].is_ascii_digit() {
                at += 1;
                continue;
            }
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !digit(character) {
                break;
            }
            at += width;
        }
        (at, at - start)
    }

    let body_end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    let (mut at, first_width) = consume_digits(&bytes[..body_end], 0, digit);
    if first_width == 0 {
        return 0;
    }
    if bytes
        .get(at)
        .is_some_and(|byte| decimal_separators.contains(byte))
    {
        at += 1;
        at = consume_digits(&bytes[..body_end], at, digit).0;
    }
    if bytes.get(at) == Some(&spacing) {
        at += 1;
    }
    if bytes.get(at) == Some(&product) {
        at += 1;
        if bytes.get(at) == Some(&spacing) {
            at += 1;
        }
        at = consume_digits(&bytes[..body_end], at, digit).0;
        if bytes
            .get(at)
            .is_some_and(|byte| decimal_separators.contains(byte))
        {
            at += 1;
            at = consume_digits(&bytes[..body_end], at, digit).0;
        }
    }
    usize::from(at == body_end)
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count fixed-opener deterministic numeric token sequences.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_numeric_token_sequences(
    bytes: &[u8],
    prefix: &'static [u8],
    probe_offset: usize,
    optional_prefix: &[u8],
    fields: &[NumericTokenField<'_>],
    tail: Option<NumericTokenTail<'_>>,
    suffix: &[u8],
    anchor: u8,
    terminator: u8,
    finder: &crate::OnceLock<Substring>,
) -> usize {
    #[inline]
    fn consume(
        bytes: &[u8],
        mut at: usize,
        min: usize,
        max: usize,
        predicate: fn(char) -> bool,
    ) -> Option<usize> {
        let mut count = 0;
        while at < bytes.len() && count < max {
            let byte = bytes[at];
            if byte.is_ascii_digit() {
                at += 1;
                count += 1;
                continue;
            }
            if byte < 0x80 {
                if !predicate(char::from(byte)) {
                    break;
                }
                at += 1;
                count += 1;
                continue;
            }

            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !predicate(character) {
                break;
            }
            at += width;
            count += 1;
        }
        (count >= min).then_some(at)
    }

    if prefix.is_empty() || fields.is_empty() || bytes.len() < prefix.len() {
        return 0;
    }
    if bytes.len() >= 64 {
        for field in fields {
            if !field.separator.is_empty()
                && !field.group_optional
                && !field.separator_optional
                && find_literal(bytes, field.separator).is_none()
            {
                return 0;
            }
        }
        if !suffix.is_empty() && find_literal(bytes, suffix).is_none() {
            return 0;
        }
    }
    if anchor != 0 && tail.is_none() {
        let body_end = if anchor == 2 && bytes.last() == Some(&terminator) {
            bytes.len() - 1
        } else {
            bytes.len()
        };
        let Some(mut at) = body_end.checked_sub(suffix.len()) else {
            return 0;
        };
        if bytes.get(at..body_end) != Some(suffix) {
            return 0;
        }
        if bytes.len() > 256
            && fields.iter().any(|field| field.max > 256)
            && !finder
                .get_or_init(|| Substring::new(prefix))
                .contains(bytes, 0)
        {
            return 0;
        }
        for field in fields.iter().rev() {
            let original = at;
            let mut count = 0;
            while at > 0 && count < field.max {
                if bytes[at - 1].is_ascii_digit() {
                    at -= 1;
                    count += 1;
                    continue;
                }
                let previous = crate::helpers::prev_char_boundary(bytes, at);
                let (character, _) = crate::helpers::decode_char(bytes, previous);
                if !(field.predicate)(character) {
                    break;
                }
                at = previous;
                count += 1;
            }
            let separator_start = at.checked_sub(field.separator.len());
            let matched = count >= field.min
                && separator_start
                    .is_some_and(|start| bytes.get(start..at) == Some(field.separator));
            if matched {
                at = separator_start.expect("checked");
            } else if field.group_optional {
                at = original;
            } else {
                return 0;
            }
        }
        if !optional_prefix.is_empty()
            && let Some(optional_start) = at.checked_sub(optional_prefix.len())
            && bytes.get(optional_start..at) == Some(optional_prefix)
            && let Some(prefix_start) = optional_start.checked_sub(prefix.len())
            && bytes.get(prefix_start..optional_start) == Some(prefix)
        {
            return 1;
        }
        return usize::from(
            at.checked_sub(prefix.len())
                .is_some_and(|start| bytes.get(start..at) == Some(prefix)),
        );
    }
    let match_end = |start: usize| {
        let mut at = start + prefix.len();
        if !optional_prefix.is_empty() && bytes[at..].starts_with(optional_prefix) {
            at += optional_prefix.len();
        }
        if fields[0].separator.is_empty()
            && bytes.get(at).is_some_and(u8::is_ascii)
            && !bytes[at].is_ascii_digit()
        {
            return None;
        }
        let mut valid = true;
        for field in fields {
            let original = at;
            if bytes[at..].starts_with(field.separator) {
                at += field.separator.len();
            } else if !field.separator_optional {
                if field.group_optional {
                    continue;
                }
                valid = false;
                break;
            }
            let Some(end) = consume(bytes, at, field.min, field.max, field.predicate) else {
                if field.group_optional {
                    at = original;
                    continue;
                }
                if field.field_optional {
                    continue;
                }
                valid = false;
                break;
            };
            at = end;
        }
        if !valid {
            return None;
        }
        if let Some(tail) = tail
            && let Some(end) = consume(bytes, at, 1, usize::MAX, tail.predicate)
        {
            at = end;
            loop {
                if !bytes[at..].starts_with(tail.separator) {
                    break;
                }
                let Some(end) = consume(
                    bytes,
                    at + tail.separator.len(),
                    1,
                    usize::MAX,
                    tail.predicate,
                ) else {
                    break;
                };
                at = end;
            }
        }
        if !bytes[at..].starts_with(suffix) {
            return None;
        }
        at += suffix.len();
        let anchored = match anchor {
            0 => true,
            1 => at == bytes.len(),
            2 => crate::helpers::is_end_z(bytes, at, terminator),
            _ => false,
        };
        if !anchored {
            return None;
        }
        Some(at)
    };

    let mut count = 0;
    let mut from = 0;
    let mut record = |start| -> usize {
        if start >= from
            && let Some(end) = match_end(start)
        {
            count += 1;
            from = end;
        }
        from
    };
    if let [byte] = prefix {
        if bytes.len() <= 64 {
            let mut cursor = 0usize;
            while cursor < bytes.len() {
                let chunk_start = cursor;
                let chunk_end = (chunk_start + 32).min(bytes.len());
                let mut mask =
                    crate::helpers::simd::byte_mask_short(*byte, &bytes[chunk_start..chunk_end]);
                cursor = chunk_end;
                while mask != 0 {
                    let rel = mask.trailing_zeros() as usize;
                    mask &= mask - 1;
                    let start = chunk_start + rel;
                    let mut first = start + 1;
                    if !optional_prefix.is_empty() && bytes[first..].starts_with(optional_prefix) {
                        first += optional_prefix.len();
                    }
                    if !bytes
                        .get(first)
                        .is_some_and(|b| b.is_ascii() && !b.is_ascii_digit())
                    {
                        let next = record(start).max(start + 1);
                        if next > start + 1 {
                            let shift = next - chunk_start;
                            if shift >= 32 || next >= chunk_end {
                                cursor = next;
                                break;
                            }
                            mask &= !((1u32 << shift) - 1);
                        }
                    }
                }
            }
            return count;
        }
        let can_probe_digit = optional_prefix.is_empty()
            && fields[0].separator.is_empty()
            && !fields[0].field_optional
            && !fields[0].group_optional
            && fields[0].min >= 1;
        let mut misses = 0usize;
        let mut cursor = 0usize;
        while let Some(rel) = crate::helpers::simd::memchr(*byte, &bytes[cursor..]) {
            let start = cursor + rel;
            let mut first = start + 1;
            if !optional_prefix.is_empty() && bytes[first..].starts_with(optional_prefix) {
                first += optional_prefix.len();
            }
            if bytes
                .get(first)
                .is_some_and(|byte| byte.is_ascii() && !byte.is_ascii_digit())
            {
                misses += 1;
                cursor = start + 1;
                if can_probe_digit && misses == 4 && bytes.len().saturating_sub(cursor) >= 64 {
                    let scanner = crate::helpers::simd::ClassProbeScanner::new(
                        [(0, *byte), (0, *byte)],
                        1,
                        0x03ff_u128 << b'0',
                        true,
                        None,
                    );
                    while let Some(pos) = scanner.find(bytes, cursor) {
                        cursor = record(pos).max(pos + 1);
                    }
                    break;
                }
            } else {
                cursor = record(start).max(start + 1);
            }
        }
    } else {
        let probe = prefix[probe_offset];
        let sample = &bytes[..bytes.len().min(512)];
        let mut try_record = |start| {
            let mut first = start + prefix.len();
            if !optional_prefix.is_empty() && bytes[first..].starts_with(optional_prefix) {
                first += optional_prefix.len();
            }
            if !bytes
                .get(first)
                .is_some_and(|byte| byte.is_ascii() && !byte.is_ascii_digit())
            {
                record(start);
            }
        };
        if bytes.len() >= 64 && crate::helpers::simd::byte_count_reaches(sample, probe, 5) {
            // A match continues the prefix with a digit or a non-ASCII byte,
            // so where prefix copies are dense and those bytes are not, the
            // scan looks for them instead.
            static FIELD_STARTS: ByteClass = ByteClass::new(0x03ff_u128 << b'0', u128::MAX);
            let dense = |seen: usize, from: usize, to: usize| seen >= 16 && seen * 32 > to - from;
            let finder = &finder.get_or_init(|| Substring::new(prefix)).finder;
            let mut next = 0;
            let mut by_field = false;
            loop {
                let window = next;
                let mut seen = 0;
                let switch = 'scan: {
                    if by_field {
                        while let Some(field) = FIELD_STARTS.find(bytes, next + prefix.len()) {
                            let start = field - prefix.len();
                            if bytes[start..field] == *prefix {
                                try_record(start);
                            }
                            next = start + 1;
                            seen += 1;
                            if dense(seen, window, next) {
                                break 'scan true;
                            }
                        }
                    } else {
                        while let Some(relative) = finder.find(&bytes[next..]) {
                            let start = next + relative;
                            try_record(start);
                            next = start + 1;
                            seen += 1;
                            if optional_prefix.is_empty() && dense(seen, window, next) {
                                break 'scan true;
                            }
                        }
                    }
                    false
                };
                if !switch {
                    break;
                }
                by_field = !by_field;
            }
        } else {
            let mut probe_from = probe_offset;
            while let Some(relative) =
                crate::helpers::simd::memchr(probe, bytes.get(probe_from..).unwrap_or_default())
            {
                let found = probe_from + relative;
                let start = found - probe_offset;
                if bytes[start..].starts_with(prefix) {
                    try_record(start);
                }
                probe_from = found + 1;
            }
        }
    }
    count
}

/// Count boundary-wrapped grouped numeric fields.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_grouped_numeric_fields(
    bytes: &[u8],
    separator: u8,
    first_min: usize,
    first_max: usize,
    repeated_width: usize,
    digit: fn(char) -> bool,
    boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some(relative) =
        crate::helpers::simd::memchr(separator, bytes.get(from..).unwrap_or(&[]))
    {
        let candidate = from + relative;
        if candidate == 0
            || bytes[candidate - 1].is_ascii() && !bytes[candidate - 1].is_ascii_digit()
            || bytes
                .get(candidate + 1)
                .is_some_and(|byte| byte.is_ascii() && !byte.is_ascii_digit())
        {
            from = candidate + 1;
            continue;
        }
        let mut start = candidate;
        let mut width = 0;
        while start > from && width < first_max {
            if bytes[start - 1].is_ascii_digit() {
                start -= 1;
                width += 1;
                continue;
            }
            let previous = crate::helpers::prev_char_boundary(bytes, start);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !digit(character) {
                break;
            }
            start = previous;
            width += 1;
        }
        if width < first_min || !boundary(bytes, start) {
            from = candidate + 1;
            continue;
        }

        let mut at = candidate;
        let mut groups = 0;
        loop {
            if bytes.get(at) != Some(&separator) {
                break;
            }
            let mut end = at + 1;
            let mut digits = 0;
            while end < bytes.len() && digits < repeated_width {
                if bytes[end].is_ascii_digit() {
                    end += 1;
                    digits += 1;
                    continue;
                }
                let (character, char_width) = crate::helpers::decode_char(bytes, end);
                if !digit(character) {
                    break;
                }
                end += char_width;
                digits += 1;
            }
            if digits != repeated_width {
                break;
            }
            at = end;
            groups += 1;
        }
        if groups > 0 && boundary(bytes, at) {
            count += 1;
            from = at;
        } else {
            from = candidate + 1;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::{NumericTokenField, count_numeric_token_sequences};

    #[test]
    fn short_single_byte_prefix_counts_across_chunk_boundaries() {
        let fields = [
            NumericTokenField {
                separator: b"",
                min: 1,
                max: usize::MAX,
                predicate: char::is_numeric,
                separator_optional: false,
                field_optional: false,
                group_optional: false,
            },
            NumericTokenField {
                separator: b".",
                min: 1,
                max: usize::MAX,
                predicate: char::is_numeric,
                separator_optional: false,
                field_optional: false,
                group_optional: false,
            },
        ];
        let finder = crate::OnceLock::new();
        // Multiple hits in first 32-byte chunk + one spanning byte 32 + optional `v`.
        let input = b"-1.2 -v3.4 ---xxxxxxxxxxxxxxx-5.67-v8.9--";
        assert!(input.len() <= 64);
        assert_eq!(
            count_numeric_token_sequences(
                input, b"-", 0, b"v", &fields, None, b"", 0, b'\n', &finder,
            ),
            4
        );
        // No match on pattern-like text with dense `-`.
        let no_match = br"-[v]?\d+\.\d+\.\d+([0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?";
        assert_eq!(
            count_numeric_token_sequences(
                no_match, b"-", 0, b"v", &fields, None, b"", 0, b'\n', &finder,
            ),
            0
        );
    }
}
