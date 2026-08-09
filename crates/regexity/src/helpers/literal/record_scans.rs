use super::class_scans::contains_byte_parallel;
use super::fixed_field_scans::find_fixed_prefix;
use super::fixed_field_scans::folded_ascii_prefix_end;
use super::keyword_phrase_candidate_set::WordRunSkip;
use super::{DisjointSuffixLiterals, FoldedPrefixedAsciiTail, Substring, find_literal, scan_to};
use alloc::vec::Vec;
/// Count an anchored bullet or decimal-list marker followed by whitespace.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_anchored_list_marker(
    bytes: &[u8],
    marker_mask: u128,
    whitespace_ascii_mask: u128,
    whitespace: fn(char) -> bool,
    digit: fn(char) -> bool,
) -> usize {
    fn consume(
        bytes: &[u8],
        mut at: usize,
        ascii_mask: u128,
        predicate: fn(char) -> bool,
    ) -> usize {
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
        at
    }

    let mut at = consume(bytes, 0, whitespace_ascii_mask, whitespace);
    if !bytes
        .get(at)
        .is_some_and(|byte| *byte < 0x80 && (marker_mask >> byte) & 1 != 0)
    {
        let digits = at;
        while at < bytes.len() {
            let byte = bytes[at];
            if byte.is_ascii_digit() {
                at += 1;
            } else if byte.is_ascii() {
                break;
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !digit(character) {
                    break;
                }
                at += width;
            }
        }
        if at == digits || bytes.get(at) != Some(&b'.') {
            return 0;
        }
    }
    at += 1;
    let whitespace_start = at;
    at = consume(bytes, at, whitespace_ascii_mask, whitespace);
    usize::from(at > whitespace_start)
}

/// Count exact literal alternatives accepted by boundaries at both ends.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_boundary_literals(
    bytes: &[u8],
    set: &super::LiteralSet,
    literals: &[&[u8]],
    start_boundary: fn(&[u8], usize) -> bool,
    word_start: bool,
    end_boundary: fn(&[u8], usize) -> bool,
    utf8: bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    // The set's finder crosses a candidate-free run faster than a class scan.
    let mut word_runs = WordRunSkip::new(word_start, utf8, true);
    while let Some((start, candidate_end, pattern)) = set.find_pattern(bytes, from) {
        if !start_boundary(bytes, start) {
            from = word_runs.next(bytes, start);
            continue;
        }
        let mut matched_end = end_boundary(bytes, candidate_end).then_some(candidate_end);
        if matched_end.is_none() {
            for literal in &literals[pattern + 1..] {
                if bytes[start..].starts_with(literal) {
                    let alternative_end = start + literal.len();
                    if end_boundary(bytes, alternative_end) {
                        matched_end = Some(alternative_end);
                        break;
                    }
                }
            }
        }
        if let Some(end) = matched_end {
            count += 1;
            from = end;
        } else {
            from = if utf8 {
                start + crate::helpers::decode_char(bytes, start).1
            } else {
                start + 1
            };
        }
    }
    count
}

/// Count a fixed-prefix match whose deterministic fields are followed by an
/// unrestricted tail ending at `anchor_end` or at the absolute end.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_prefix_any_end_fields(
    bytes: &[u8],
    finder: &Substring,
    mut start: usize,
    prefix_len: usize,
    tail_floor: usize,
    anchor_end: usize,
    prefix_end: impl Fn(&[u8], usize) -> Option<usize>,
) -> usize {
    loop {
        if prefix_end(bytes, start + prefix_len)
            .is_some_and(|end| end == bytes.len() || (end >= tail_floor && end <= anchor_end))
        {
            return 1;
        }
        let from = start + 1;
        let Some(next) = finder.find(bytes, from) else {
            return 0;
        };
        start = next;
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count multiline records centered on a rare fixed marker.
#[doc(hidden)]
#[inline]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_line_record(
    bytes: &[u8],
    marker: &[u8],
    keywords: &[&str],
    identifier_first_mask: u128,
    identifier_rest_mask: u128,
    colon: u8,
    line_terminator: u8,
    comparator: u8,
    suffix: &[u8],
    is_whitespace: impl Fn(char) -> bool,
    value_matches: impl Fn(char) -> bool,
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
    fn scan_whitespace_forward(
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

    #[inline]
    fn in_mask(byte: u8, mask: u128) -> bool {
        byte < 0x80 && ((mask >> byte) & 1) != 0
    }

    let mut count = 0usize;
    let mut match_floor = 0usize;
    let mut candidate_from = 0usize;
    let mut previous_colon = None;
    while let Some(offset) = crate::helpers::simd::memchr(colon, &bytes[candidate_from..]) {
        let colon_at = candidate_from + offset;
        candidate_from = colon_at + 1;
        let content_start = crate::helpers::simd::memrchr(line_terminator, &bytes[..colon_at])
            .map_or(0, |newline| newline + 1);
        let shares_line = previous_colon.is_some_and(|previous| previous >= content_start);
        previous_colon = Some(colon_at);
        if colon_at < match_floor {
            continue;
        }
        if shares_line {
            continue;
        }
        let mut identifier = colon_at;
        let mut identifier_first = false;
        while identifier > content_start {
            let byte = bytes[identifier - 1];
            if !in_mask(byte, identifier_rest_mask) {
                break;
            }
            identifier -= 1;
            identifier_first |= in_mask(byte, identifier_first_mask);
        }
        if !identifier_first {
            continue;
        }
        let match_start = if content_start == 0 {
            0
        } else {
            content_start - 1
        };
        if match_start < match_floor {
            continue;
        }

        let whitespace_start = colon_at + 1;
        let mut at = scan_whitespace_forward(bytes, whitespace_start, &is_whitespace);
        if at == whitespace_start {
            continue;
        }
        let token_start = at;
        while let Some((character, next)) = scalar(bytes, at) {
            if is_whitespace(character) {
                break;
            }
            at = next;
        }
        if at == token_start {
            continue;
        }
        let separator_start = at;
        at = scan_whitespace_forward(bytes, at, &is_whitespace);
        if at == separator_start {
            continue;
        }
        let Some(keyword) = keywords.iter().find(|keyword| {
            bytes
                .get(at..)
                .is_some_and(|tail| tail.starts_with(keyword.as_bytes()))
        }) else {
            continue;
        };
        at += keyword.len();
        let separator_start = at;
        at = scan_whitespace_forward(bytes, at, &is_whitespace);
        if at == separator_start || !bytes.get(at..).is_some_and(|tail| tail.starts_with(marker)) {
            continue;
        }
        at += marker.len();
        at = scan_whitespace_forward(bytes, at, &is_whitespace);
        if bytes.get(at) != Some(&comparator) {
            continue;
        }
        at = scan_whitespace_forward(bytes, at + 1, &is_whitespace);
        let value_start = at;
        while let Some((character, next)) = scalar(bytes, at) {
            if !value_matches(character) {
                break;
            }
            at = next;
        }
        if at == value_start {
            continue;
        }
        at = scan_whitespace_forward(bytes, at, &is_whitespace);
        if !bytes.get(at..).is_some_and(|tail| tail.starts_with(suffix)) {
            continue;
        }
        count += 1;
        match_floor = at + suffix.len();
    }
    count
}

/// Count multiline fixed-keyword records containing one Unicode word field.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_line_identifier_fields<W, I>(
    bytes: &[u8],
    prefix: &[u8],
    keyword: &[u8],
    suffix: &[u8],
    line_terminator: u8,
    whitespace: W,
    word: I,
) -> usize
where
    W: Fn(char) -> bool,
    I: Fn(char) -> bool,
{
    fn consume_back<F>(bytes: &[u8], floor: usize, mut at: usize, predicate: &F) -> usize
    where
        F: Fn(char) -> bool,
    {
        while at > floor {
            let previous = crate::helpers::prev_char_boundary(bytes, at);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !predicate(character) {
                break;
            }
            at = previous;
        }
        at
    }

    let mut count = 0usize;
    let mut from = 0usize;
    let mut candidate_from = 0usize;
    while let Some(relative) = crate::helpers::simd::memchr(suffix[0], &bytes[candidate_from..]) {
        let suffix_start = candidate_from + relative;
        candidate_from = suffix_start + 1;
        if suffix_start < from || !bytes[suffix_start..].starts_with(suffix) {
            continue;
        }
        let mut at = consume_back(bytes, from, suffix_start, &whitespace);
        if at < keyword.len() || &bytes[at - keyword.len()..at] != keyword {
            continue;
        }
        at -= keyword.len();
        let separator_end = at;
        at = consume_back(bytes, from, at, &whitespace);
        if at == separator_end {
            continue;
        }
        let word_end = at;
        at = consume_back(bytes, from, at, &word);
        if at == word_end {
            continue;
        }
        let separator_end = at;
        at = consume_back(bytes, from, at, &whitespace);
        if at == separator_end || at < prefix.len() || &bytes[at - prefix.len()..at] != prefix {
            continue;
        }
        let prefix_start = at - prefix.len();
        let mut leading = prefix_start;
        let mut at_line_start = prefix_start == 0
            || prefix_start > 0 && bytes.get(prefix_start - 1) == Some(&line_terminator);
        while leading > from {
            let previous = crate::helpers::prev_char_boundary(bytes, leading);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !whitespace(character) {
                break;
            }
            leading = previous;
            at_line_start |=
                leading == 0 || leading > 0 && bytes.get(leading - 1) == Some(&line_terminator);
        }
        if !at_line_start {
            continue;
        }
        let end = suffix_start + suffix.len();
        count += 1;
        from = end;
        candidate_from = end;
    }
    count
}

/// Count Unicode identifier records centered on a fixed marker and terminated
/// by a delimiter-excluding parenthesized tail.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_parenthesized_identifier_fields<W, I>(
    bytes: &[u8],
    marker: &[u8],
    open: u8,
    close: u8,
    whitespace: W,
    word: I,
) -> usize
where
    W: Fn(char) -> bool,
    I: Fn(char) -> bool,
{
    let mut count = 0usize;
    let mut from = 0usize;
    let mut candidate_from = 0usize;
    while let Some(relative) = crate::helpers::simd::memchr(open, &bytes[candidate_from..]) {
        let open_at = candidate_from + relative;
        candidate_from = open_at + 1;
        if open_at < from {
            continue;
        }
        let mut at = open_at;
        let field_end = at;
        while at > from {
            let previous = crate::helpers::prev_char_boundary(bytes, at);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !word(character) {
                break;
            }
            at = previous;
        }
        if at == field_end || !bytes[at..].starts_with(marker) || at + marker.len() == field_end {
            continue;
        }
        let whitespace_end = at;
        while at > from {
            let previous = crate::helpers::prev_char_boundary(bytes, at);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !whitespace(character) {
                break;
            }
            at = previous;
        }
        if at == whitespace_end {
            continue;
        }
        let identifier_end = at;
        while at > from {
            let previous = crate::helpers::prev_char_boundary(bytes, at);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !word(character) {
                break;
            }
            at = previous;
        }
        if at == identifier_end {
            continue;
        }
        let body = open_at + 1;
        let Some(relative_close) = crate::helpers::simd::memchr(close, &bytes[body..]) else {
            break;
        };
        let match_end = body + relative_close + 1;
        count += 1;
        from = match_end;
        candidate_from = match_end;
    }
    count
}

/// Count occurrences of one to three bytes with `memchr`'s vectorized scanners.
#[inline]
#[must_use]
pub fn count_any(bytes: &[u8], needles: &[u8]) -> usize {
    match needles {
        [a] => memchr::memchr_iter(*a, bytes).count(),
        [a, b] => crate::helpers::count_byte_set(bytes, &[*a, *b]),
        [a, b, c] => crate::helpers::count_byte_set(bytes, &[*a, *b, *c]),
        _ => 0,
    }
}

/// Count matches for `.*[^lo-hi]|[lo-hi]` with the default line-sensitive dot.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_greedy_negated_ascii_range_or_range(bytes: &[u8], lo: u8, hi: u8) -> usize {
    let newline_count = memchr::memchr_iter(b'\n', bytes).count();
    let final_line =
        crate::helpers::simd::memrchr(b'\n', bytes).map_or(bytes, |at| &bytes[at + 1..]);
    if final_line.is_empty() {
        return newline_count;
    }
    let trailing_range = final_line
        .iter()
        .rev()
        .take_while(|&&byte| (lo..=hi).contains(&byte))
        .count();
    newline_count
        + if trailing_range == final_line.len() {
            trailing_range
        } else {
            trailing_range + 1
        }
}

/// Count a fixed-width ASCII-letter context around a required literal.
#[doc(hidden)]
#[must_use]
pub fn count_bounded_ascii_letter_context(
    bytes: &[u8],
    literal: &[u8],
    finder: &Substring,
    gap_max: usize,
    letters: usize,
) -> usize {
    #[inline]
    fn suffix_end(bytes: &[u8], after: usize, gap_max: usize, letters: usize) -> Option<usize> {
        let mut at = after.saturating_add(gap_max).min(bytes.len());
        loop {
            if at < bytes.len() && bytes[at].is_ascii_whitespace() {
                let mut end = at + 1;
                while end < bytes.len() && bytes[end].is_ascii_whitespace() {
                    end += 1;
                }
                if bytes
                    .get(end..end.saturating_add(letters))
                    .is_some_and(|tail| tail.iter().all(u8::is_ascii_alphabetic))
                {
                    return Some(end + letters);
                }
            }
            if at == after {
                return None;
            }
            at -= 1;
        }
    }

    if literal.is_empty() || letters == 0 {
        return 0;
    }
    let mut matches = Vec::new();
    let mut candidate = finder.find(bytes, 0);
    while let Some(at) = candidate {
        if let Some(end) = suffix_end(bytes, at + literal.len(), gap_max, letters) {
            let low = at.saturating_sub(gap_max);
            let mut cursor = low;
            while cursor > 0 && bytes[cursor - 1].is_ascii_whitespace() {
                cursor -= 1;
            }
            while cursor < at {
                while cursor < at && !bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                let whitespace_start = cursor;
                if whitespace_start == at {
                    break;
                }
                while cursor < at && bytes[cursor].is_ascii_whitespace() {
                    cursor += 1;
                }
                if cursor >= low
                    && let Some(start) = whitespace_start.checked_sub(letters)
                    && bytes[start..whitespace_start]
                        .iter()
                        .all(u8::is_ascii_alphabetic)
                {
                    matches.push((start, at, end));
                }
            }
        }
        candidate = finder.find(bytes, at + 1);
    }
    matches.sort_unstable_by(|left, right| left.0.cmp(&right.0).then_with(|| right.1.cmp(&left.1)));

    let mut count = 0;
    let mut from = 0;
    let mut at = 0;
    while at < matches.len() {
        let (start, _, end) = matches[at];
        let mut next = at + 1;
        while next < matches.len() && matches[next].0 == start {
            next += 1;
        }
        if start >= from {
            count += 1;
            from = end;
        }
        at = next;
    }
    count
}

/// Count small-set occurrences that begin a line.
#[inline]
#[must_use]
pub fn count_line_start_any(bytes: &[u8], needles: &[u8], terminator: u8) -> usize {
    let is_line_start = |index| index == 0 || bytes[index - 1] == terminator;
    match needles {
        [a] => memchr::memchr_iter(*a, bytes)
            .filter(|&index| is_line_start(index))
            .count(),
        [a, b] => memchr::memchr2_iter(*a, *b, bytes)
            .filter(|&index| is_line_start(index))
            .count(),
        [a, b, c] => memchr::memchr3_iter(*a, *b, *c, bytes)
            .filter(|&index| is_line_start(index))
            .count(),
        _ => 0,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count context-delimited fixed command/action phrases.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_command_context(
    bytes: &[u8],
    separators: &[u8],
    command: &[u8],
    action: &[u8],
    command_finder: &Substring,
    action_finder: &Substring,
    action_guard: u8,
    whitespace: fn(char) -> bool,
    is_end: fn(&[u8], usize) -> bool,
) -> usize {
    fn context_start(
        bytes: &[u8],
        from: usize,
        command_start: usize,
        separators: &[u8],
        whitespace: fn(char) -> bool,
    ) -> Option<usize> {
        let mut left = command_start;
        let mut newline_start = None;
        while left > from {
            let previous = super::super::unicode::prev_char_boundary(bytes, left);
            let (character, _) = super::super::unicode::decode_char(bytes, previous);
            if !whitespace(character) {
                break;
            }
            if character == '\n' {
                newline_start = Some(previous);
            }
            left = previous;
        }
        if left == 0 && from == 0 {
            Some(0)
        } else if left > from {
            let previous = super::super::unicode::prev_char_boundary(bytes, left);
            let (character, _) = super::super::unicode::decode_char(bytes, previous);
            if character.is_ascii() && separators.contains(&(character as u8)) {
                Some(previous)
            } else {
                newline_start
            }
        } else {
            newline_start
        }
    }

    fn match_end(
        bytes: &[u8],
        action_end: usize,
        whitespace: fn(char) -> bool,
        is_end: fn(&[u8], usize) -> bool,
    ) -> Option<usize> {
        if action_end < bytes.len() {
            let (character, width) = super::super::unicode::decode_char(bytes, action_end);
            if whitespace(character) {
                Some(action_end + width)
            } else {
                is_end(bytes, action_end).then_some(action_end)
            }
        } else {
            is_end(bytes, action_end).then_some(action_end)
        }
    }

    fn find_action(
        bytes: &[u8],
        mut from: usize,
        action: &[u8],
        finder: &Substring,
    ) -> Option<usize> {
        loop {
            let start = finder.find(bytes, from)?;
            if start >= from
                && start + action.len() <= bytes.len()
                && &bytes[start..start + action.len()] == action
            {
                return Some(start);
            }
            from = start + 1;
        }
    }

    if command.is_empty() || action.is_empty() {
        return 0;
    }
    if crate::helpers::simd::memchr(action_guard, bytes).is_none() {
        return 0;
    }
    if find_action(bytes, 0, action, action_finder).is_none() {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let Some(command_start) = command_finder.find(bytes, from) else {
            break;
        };
        if context_start(bytes, from, command_start, separators, whitespace)
            .is_none_or(|start| start < from)
        {
            from = command_start + 1;
            continue;
        }

        let command_end = command_start + command.len();
        let mut action_start = command_end;
        let mut whitespace_count = 0;
        while action_start < bytes.len() {
            let (character, width) = super::super::unicode::decode_char(bytes, action_start);
            if !whitespace(character) {
                break;
            }
            action_start += width;
            whitespace_count += 1;
        }
        if whitespace_count == 0
            || action_start + action.len() > bytes.len()
            || &bytes[action_start..action_start + action.len()] != action
        {
            from = command_start + 1;
            continue;
        }
        let action_end = action_start + action.len();
        if let Some(match_end) = match_end(bytes, action_end, whitespace, is_end) {
            count += 1;
            from = match_end;
        } else {
            from = command_start + 1;
        }
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count fixed-command invocations followed by option triplets, an optional
/// user prefix, and a host token.
/// Count an end-anchored greedy line grammar around fixed path literals.
#[doc(hidden)]
#[expect(
    clippy::too_many_lines,
    reason = "keeps anchored greedy path opener and tail scans in one non-inlined entry point"
)]
#[inline(never)]
#[must_use]
pub fn count_anchored_greedy_path(
    bytes: &[u8],
    opener: &[i16],
    opener_probe: &[u8],
    middle: &[u8],
    optional_byte: Option<u8>,
    optional_tail_marker: Option<u8>,
    trailing_any: bool,
    end_z: bool,
    terminator: u8,
) -> usize {
    fn opener_end(bytes: &[u8], mut at: usize, opener: &[i16], terminator: u8) -> Option<usize> {
        let rest = bytes.get(at..)?;
        if rest.len() < opener.len() {
            return None;
        }
        // Fast path when every byte in the opener window is ASCII: single bounds check.
        let mut offset = 0usize;
        for &part in opener {
            let byte = if offset < rest.len() {
                rest[offset]
            } else {
                return None;
            };
            if let Ok(expected) = u8::try_from(part) {
                if byte != expected {
                    return None;
                }
                offset += 1;
            } else if byte < 0x80 {
                if byte == terminator {
                    return None;
                }
                offset += 1;
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at + offset);
                if character == char::from(terminator) {
                    return None;
                }
                offset += width;
            }
        }
        at += offset;
        Some(at)
    }

    let end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    let line_start =
        crate::helpers::simd::memrchr(terminator, &bytes[..end]).map_or(0, |at| at + 1);
    let line = &bytes[line_start..end];

    if !opener.is_empty() {
        if line.len() < opener.len() {
            return 0;
        }
        let probe_is_prefix = opener.len() >= opener_probe.len()
            && opener[..opener_probe.len()]
                .iter()
                .zip(opener_probe)
                .all(|(&part, &byte)| part == i16::from(byte));
        let (tail_offset, opener_tail) = if probe_is_prefix {
            (opener_probe.len(), &opener[opener_probe.len()..])
        } else {
            (0, opener)
        };
        if line.len() < 256 {
            let Some(first_mid_rel) = super::substring::find_literal(&line[opener.len()..], middle)
            else {
                return 0;
            };
            let first_mid = opener.len() + first_mid_rel;
            let mut from = 0;
            while let Some(start) =
                super::substring::find_literal(&line[from..], opener_probe).map(|at| from + at)
            {
                let after_opener = if opener_tail.is_empty() {
                    Some(start + tail_offset)
                } else {
                    opener_end(line, start + tail_offset, opener_tail, terminator)
                };
                if after_opener.is_some_and(|at| {
                    at <= first_mid || super::substring::find_literal(&line[at..], middle).is_some()
                }) {
                    return 1;
                }
                from = start + 1;
            }
            return 0;
        }
        let middle_finder = memchr::memmem::Finder::new(middle);
        let Some(first_mid_rel) = middle_finder.find(&line[opener.len()..]) else {
            return 0;
        };
        let first_mid = opener.len() + first_mid_rel;
        let opener_finder = memchr::memmem::Finder::new(opener_probe);
        let mut from = 0;
        while let Some(start) = opener_finder.find(&line[from..]).map(|at| from + at) {
            let after_opener = if opener_tail.is_empty() {
                Some(start + tail_offset)
            } else {
                opener_end(line, start + tail_offset, opener_tail, terminator)
            };
            if after_opener
                .is_some_and(|at| at <= first_mid || middle_finder.find(&line[at..]).is_some())
            {
                return 1;
            }
            from = start + 1;
        }
        return 0;
    }

    if line.len() < 256 {
        let mut from = 0;
        while let Some(start) =
            super::substring::find_literal(&line[from..], middle).map(|at| from + at)
        {
            let mut at = start + middle.len();
            if optional_byte.is_some_and(|byte| line.get(at) == Some(&byte)) {
                at += 1;
            }
            if trailing_any
                || at == line.len()
                || optional_tail_marker.is_some_and(|marker| line.get(at) == Some(&marker))
            {
                return 1;
            }
            from = start + 1;
        }
        return 0;
    }

    let finder = memchr::memmem::Finder::new(middle);
    let mut from = 0;
    while let Some(start) = finder.find(&line[from..]).map(|at| from + at) {
        let mut at = start + middle.len();
        if optional_byte.is_some_and(|byte| line.get(at) == Some(&byte)) {
            at += 1;
        }
        if trailing_any
            || at == line.len()
            || optional_tail_marker.is_some_and(|marker| line.get(at) == Some(&marker))
        {
            return 1;
        }
        from = start + 1;
    }
    0
}

/// Count a token alternation made from CR/LF tokens, excluded runs, and quoted spans.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_token_alternation(
    bytes: &[u8],
    run_excluded: &[u8],
    quote_delimiters: &[u8],
    escape: u8,
    escaped_forbidden: u8,
) -> usize {
    let mut count = 0;
    let mut at = 0;
    while at < bytes.len() {
        match bytes[at] {
            b'\r' => {
                at += 1 + usize::from(bytes.get(at + 1) == Some(&b'\n'));
                count += 1;
            }
            b'\n' => {
                at += 1;
                count += 1;
            }
            delimiter if quote_delimiters.contains(&delimiter) => {
                if let Some(end) =
                    quoted_token_end(bytes, at + 1, delimiter, escape, escaped_forbidden)
                {
                    at = end;
                    count += 1;
                } else {
                    at += 1;
                }
            }
            _ => {
                let start = at;
                while at < bytes.len() && !run_excluded.contains(&bytes[at]) {
                    at += 1;
                }
                if at > start {
                    count += 1;
                }
            }
        }
    }
    count
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
fn quoted_token_end(
    bytes: &[u8],
    mut at: usize,
    delimiter: u8,
    escape: u8,
    escaped_forbidden: u8,
) -> Option<usize> {
    loop {
        let offset = crate::helpers::simd::memchr2(delimiter, escape, bytes.get(at..)?)?;
        at += offset;
        if bytes[at] == delimiter {
            return Some(at + 1);
        }
        let escaped = at + 1;
        let byte = *bytes.get(escaped)?;
        if byte == escaped_forbidden {
            return None;
        }
        at = escaped
            + if byte < 0x80 {
                1
            } else {
                super::super::unicode::decode_char(bytes, escaped).1
            };
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count an edge-delimited two-literal path form with one optional prefix.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_edge_path_literal(
    bytes: &[u8],
    leading: u8,
    optional: u8,
    first: &[u8],
    middle: &[u8],
    second: &[u8],
    trailing: &[u8],
    end_z: bool,
    terminator: u8,
) -> usize {
    let finder = memchr::memmem::Finder::new(first);
    let mut state = super::super::count_kernel::ForwardCount::new();
    while let Some(relative) = finder.find(bytes.get(state.from()..).unwrap_or(&[])) {
        let candidate = state.from() + relative;
        let inner_start = if candidate > 0 && bytes[candidate - 1] == optional {
            candidate - 1
        } else {
            candidate
        };
        let match_start = if inner_start == 0 {
            Some(0)
        } else {
            (bytes[inner_start - 1] == leading).then_some(inner_start - 1)
        };
        let middle_at = candidate + first.len();
        let second_at = middle_at + 1;
        let second_end = second_at + second.len();
        if match_start.is_some()
            && bytes
                .get(middle_at)
                .is_some_and(|byte| middle.contains(byte))
            && bytes
                .get(second_at..second_end)
                .is_some_and(|candidate| candidate == second)
        {
            let end_match = if second_end == bytes.len()
                || (end_z && crate::helpers::is_end_z(bytes, second_end, terminator))
            {
                Some(second_end)
            } else {
                bytes
                    .get(second_end)
                    .filter(|byte| trailing.contains(byte))
                    .map(|_| second_end + 1)
            };
            if let Some(end) = end_match {
                state.accept_nonempty(match_start.unwrap_or(candidate), end);
                continue;
            }
        }
        state.reject_byte(candidate);
    }
    state.finish()
}

/// Count candidate-centered path fields with an excluded prefix and segment.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_candidate_path_fields(
    bytes: &[u8],
    opener: u8,
    middle: &[u8],
    suffix: &[u8],
    prefix_excluded: &[u8],
    field_excluded: &[u8],
) -> usize {
    let finder = memchr::memmem::Finder::new(middle);
    let mut count = 0;
    let mut from = 0;
    while let Some(relative) =
        crate::helpers::simd::memchr(opener, bytes.get(from..).unwrap_or(&[]))
    {
        let start = from + relative;
        let run_end = scan_to(bytes, start + 1, prefix_excluded);

        let mut matched_end = None;
        for relative in finder.find_iter(&bytes[start + 1..run_end]) {
            let candidate = start + 1 + relative;
            if candidate >= run_end {
                break;
            }
            let mut at = candidate + middle.len();
            let field_start = at;
            at = scan_to(bytes, at, field_excluded);
            if at > field_start && bytes[at..].starts_with(suffix) {
                matched_end = Some(at + suffix.len());
            }
        }
        if let Some(end) = matched_end {
            count += 1;
            from = end;
        } else if run_end < bytes.len() {
            from = run_end + 1;
        } else {
            break;
        }
    }
    count
}

/// Count a fixed prefix followed by three unbounded ASCII fields separated by
/// the same byte.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_three_ascii_fields(
    bytes: &[u8],
    prefix: &[u8],
    separator: u8,
    masks: [u128; 3],
    minimums: [usize; 3],
) -> usize {
    let mut count = 0usize;
    let mut segment_start = 0usize;
    while let Some(offset) = crate::helpers::simd::memchr(separator, &bytes[segment_start..]) {
        let first_separator = segment_start + offset;
        let candidate_floor = bytes[segment_start..first_separator]
            .iter()
            .rposition(|byte| *byte >= 0x80 || (masks[0] >> *byte) & 1 == 0)
            .map_or(segment_start, |invalid| segment_start + invalid + 1);
        let prefix_limit = first_separator.saturating_sub(minimums[0]);
        let prefix_at = (candidate_floor <= prefix_limit)
            .then(|| find_literal(&bytes[candidate_floor..prefix_limit], prefix))
            .flatten()
            .map(|offset| candidate_floor + offset);
        let Some(prefix_at) = prefix_at else {
            segment_start = first_separator + 1;
            continue;
        };
        let first_start = prefix_at + prefix.len();
        if first_start > first_separator
            || first_separator - first_start < minimums[0]
            || bytes[first_start..first_separator]
                .iter()
                .any(|byte| *byte >= 0x80 || (masks[0] >> *byte) & 1 == 0)
        {
            segment_start = first_separator + 1;
            continue;
        }

        let mut at = first_separator + 1;
        let second_start = at;
        while at < bytes.len() {
            let byte = bytes[at];
            if byte >= 0x80 || (masks[1] >> byte) & 1 == 0 {
                break;
            }
            at += 1;
        }
        if at - second_start < minimums[1] || bytes.get(at) != Some(&separator) {
            segment_start = first_separator + 1;
            continue;
        }
        at += 1;
        let third_start = at;
        while at < bytes.len() {
            let byte = bytes[at];
            if byte >= 0x80 || (masks[2] >> byte) & 1 == 0 {
                break;
            }
            at += 1;
        }
        if at - third_start < minimums[2] {
            segment_start = first_separator + 1;
            continue;
        }
        count += 1;
        segment_start = at;
    }
    count
}

/// Count a fixed prefix and two unbounded ASCII fields around a fixed marker.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_two_ascii_fields(
    bytes: &[u8],
    prefix: &[u8],
    left_mask: u128,
    left_min: usize,
    marker: &[u8],
    right_mask: u128,
    right_min: usize,
) -> usize {
    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(offset) = find_literal(&bytes[from..], marker) {
        let marker_at = from + offset;
        let mut left_start = marker_at;
        while left_start > 0 {
            let byte = bytes[left_start - 1];
            if byte >= 0x80 || (left_mask >> byte) & 1 == 0 {
                break;
            }
            left_start -= 1;
        }
        let prefix_at = left_start.checked_sub(prefix.len());
        let mut at = marker_at + marker.len();
        let right_start = at;
        while at < bytes.len() {
            let byte = bytes[at];
            if byte >= 0x80 || (right_mask >> byte) & 1 == 0 {
                break;
            }
            at += 1;
        }
        if marker_at - left_start >= left_min
            && at - right_start >= right_min
            && prefix_at.is_some_and(|start| bytes[start..left_start] == *prefix)
        {
            count += 1;
            from = at;
        } else {
            from = marker_at + 1;
        }
    }
    count
}

/// Count one-byte-opened folded prefixes with deterministic tails.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_folded_opened_ascii_tails(
    bytes: &[u8],
    opener_a: u8,
    opener_b: u8,
    branches: &[FoldedPrefixedAsciiTail],
) -> usize {
    let mut count = 0;
    let mut from = 0;
    let separator = *branches[0].prefix.last().expect("nonempty prefix");
    if !contains_byte_parallel(bytes, separator) {
        return 0;
    }
    while let Some(relative) = crate::helpers::simd::memchr2(opener_a, opener_b, &bytes[from..]) {
        let start = from + relative;
        if start + 1 >= bytes.len() {
            break;
        }
        let (next, _) = crate::helpers::decode_char(bytes, start + 1);
        let next = if next == 'ſ' {
            b's'
        } else if next == '\u{212a}' {
            b'k'
        } else if next.is_ascii() {
            next as u8
        } else {
            from = start + 1;
            continue;
        };
        let key = (bytes[start], next.to_ascii_lowercase());
        let Ok(index) = branches.binary_search_by_key(&key, |branch| {
            (branch.prefix[0], branch.prefix[1].to_ascii_lowercase())
        }) else {
            from = start + 1;
            continue;
        };
        let candidate = &branches[index];
        let Some(tail_start) = folded_ascii_prefix_end(bytes, start, candidate.prefix) else {
            from = start + 1;
            continue;
        };
        let branch = &branches[0];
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
            from = start + 1;
        }
    }
    count
}

/// Count deterministic digit records at multiline line starts.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_line_prefix_digits<F>(
    bytes: &[u8],
    terminator: u8,
    prefix: &[u8],
    suffix: &[u8],
    digit: F,
) -> usize
where
    F: Fn(char) -> bool,
{
    if prefix
        .first()
        .is_some_and(|first| crate::helpers::simd::memchr(*first, bytes).is_none())
    {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let start = if from == 0 || bytes[from - 1] == terminator {
            from
        } else {
            let Some(relative) = crate::helpers::simd::memchr(terminator, &bytes[from..]) else {
                break;
            };
            from + relative + 1
        };
        if start >= bytes.len() {
            break;
        }
        if bytes[start] == terminator {
            from = start + 1;
            continue;
        }
        let Some(mut at) = start.checked_add(prefix.len()) else {
            break;
        };
        if bytes
            .get(start..at)
            .is_none_or(|candidate| candidate != prefix)
        {
            from = start + 1;
            continue;
        }
        let digits_start = at;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !digit(character) {
                break;
            }
            at += width;
        }
        if at == digits_start || !bytes[at..].starts_with(suffix) {
            from = start + 1;
            continue;
        }
        count += 1;
        from = at + suffix.len();
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Validate an anchored path made from repeated class segments and a terminal.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_anchored_segmented_path<F>(
    bytes: &[u8],
    leading_separator: Option<u8>,
    segment_separator: u8,
    ascii_mask: u128,
    segment_character: F,
    terminals: &[&[u8]],
    end_z: bool,
    terminator: u8,
) -> usize
where
    F: Fn(char) -> bool,
{
    let body_end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    for terminal in terminals {
        let Some(terminal_start) = body_end.checked_sub(terminal.len()) else {
            continue;
        };
        if bytes[terminal_start..body_end] != **terminal {
            continue;
        }

        let mut at = usize::from(
            leading_separator.is_some_and(|separator| bytes.first() == Some(&separator)),
        );
        let mut valid = true;
        while at < terminal_start {
            let segment_start = at;
            while at < terminal_start {
                let byte = bytes[at];
                if byte < 0x80 {
                    if (ascii_mask >> byte) & 1 == 0 {
                        break;
                    }
                    at += 1;
                } else {
                    let (character, length) = crate::helpers::decode_char(bytes, at);
                    if !segment_character(character) {
                        break;
                    }
                    at += length;
                }
            }
            if at == segment_start || at >= terminal_start || bytes[at] != segment_separator {
                valid = false;
                break;
            }
            at += 1;
        }
        if valid && at == terminal_start {
            return 1;
        }
    }
    0
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Validate an anchored identifier list followed by a keyword and nonempty
/// single-line tail.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_anchored_identifier_list<F, R, S>(
    bytes: &[u8],
    separator: u8,
    keyword: &[u8],
    end_z: bool,
    terminator: u8,
    first: F,
    rest: R,
    whitespace: S,
) -> usize
where
    F: Fn(char) -> bool,
    R: Fn(char) -> bool,
    S: Fn(char) -> bool,
{
    fn consume<P>(bytes: &[u8], mut at: usize, predicate: &P) -> usize
    where
        P: Fn(char) -> bool,
    {
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !predicate(character) {
                break;
            }
            at += width;
        }
        at
    }

    fn identifier<F, R>(bytes: &[u8], at: usize, first: &F, rest: &R) -> Option<usize>
    where
        F: Fn(char) -> bool,
        R: Fn(char) -> bool,
    {
        if at >= bytes.len() {
            return None;
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        first(character).then(|| consume(bytes, at + width, rest))
    }

    let Some(mut at) = identifier(bytes, 0, &first, &rest) else {
        return 0;
    };
    loop {
        let whitespace_start = at;
        at = consume(bytes, at, &whitespace);
        if at < bytes.len() && bytes[at] == separator {
            at += 1;
            at = consume(bytes, at, &whitespace);
            let Some(next) = identifier(bytes, at, &first, &rest) else {
                return 0;
            };
            at = next;
            continue;
        }
        if at == whitespace_start
            || !bytes[at..].starts_with(keyword)
            || at + keyword.len() >= bytes.len()
        {
            return 0;
        }
        at += keyword.len();
        let tail_separator = at;
        at = consume(bytes, at, &whitespace);
        if at == tail_separator {
            return 0;
        }
        break;
    }

    let body_end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    usize::from(
        at < body_end && crate::helpers::simd::memchr(b'\n', &bytes[at..body_end]).is_none(),
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Validate an anchored optional-prefix assignment with independent optional
/// quote delimiters and a single-line arbitrary tail.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_anchored_optional_assignment<F, R, S>(
    bytes: &[u8],
    optional_prefix: &[u8],
    optional_marker: &[u8],
    quotes: &[u8],
    separators: &[&[u8]],
    end_z: bool,
    terminator: u8,
    first: F,
    rest: R,
    whitespace: S,
) -> usize
where
    F: Fn(char) -> bool,
    R: Fn(char) -> bool,
    S: Fn(char) -> bool,
{
    fn consume<P>(bytes: &[u8], mut at: usize, predicate: &P) -> usize
    where
        P: Fn(char) -> bool,
    {
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !predicate(character) {
                break;
            }
            at += width;
        }
        at
    }

    let body_end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    let validate = |mut at: usize| {
        if at < bytes.len() && quotes.contains(&bytes[at]) {
            at += 1;
        }
        if at >= bytes.len() {
            return false;
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if !first(character) {
            return false;
        }
        at = consume(bytes, at + width, &rest);
        if at < bytes.len() && quotes.contains(&bytes[at]) {
            at += 1;
        }
        at = consume(bytes, at, &whitespace);
        let Some(separator) = separators
            .iter()
            .find(|separator| bytes[at..].starts_with(separator))
        else {
            return false;
        };
        at += separator.len();
        at = consume(bytes, at, &whitespace);
        at <= body_end && crate::helpers::simd::memchr(b'\n', &bytes[at..body_end]).is_none()
    };

    let base = consume(bytes, 0, &whitespace);
    if bytes[base..].starts_with(optional_prefix) {
        let mut at = consume(bytes, base + optional_prefix.len(), &whitespace);
        if bytes[at..].starts_with(optional_marker) {
            at = consume(bytes, at + optional_marker.len(), &whitespace);
            if validate(at) {
                return 1;
            }
        }
    }
    usize::from(validate(base))
}

/// One deterministic field in a whole-haystack whitespace-separated record.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub enum AnchoredWhitespaceField<'a> {
    /// An exact byte literal.
    Literal(&'a [u8]),
    /// A nonempty run accepted by the predicate.
    Run(fn(char) -> bool),
    /// A nonempty arbitrary-character tail excluding one ASCII byte.
    DotTail(u8),
}

#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Validate a whole-haystack whitespace-separated record.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_anchored_whitespace_record(
    bytes: &[u8],
    fields: &[AnchoredWhitespaceField<'_>],
    greedy_prefix: bool,
    trailing_whitespace: bool,
    end_z: bool,
    terminator: u8,
    whitespace: fn(char) -> bool,
) -> usize {
    fn consume_forward(bytes: &[u8], mut at: usize, predicate: fn(char) -> bool) -> usize {
        while at < bytes.len() {
            let byte = bytes[at];
            if byte < 0x80 {
                if !predicate(byte as char) {
                    break;
                }
                at += 1;
                if bytes.get(at) == Some(&byte) {
                    if bytes.len() - at >= 32 {
                        at += crate::helpers::simd::ascii_mask_prefix_len(
                            &bytes[at..],
                            1u128 << byte,
                        );
                    } else {
                        let fill = u64::from_ne_bytes([byte; 8]);
                        while at + 8 <= bytes.len() {
                            let word = u64::from_ne_bytes(
                                bytes[at..at + 8].try_into().expect("8-byte chunk"),
                            );
                            if word != fill {
                                break;
                            }
                            at += 8;
                        }
                        while at < bytes.len() && bytes[at] == byte {
                            at += 1;
                        }
                    }
                }
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !predicate(character) {
                    break;
                }
                at += width;
            }
        }
        at
    }

    fn consume_reverse(bytes: &[u8], mut at: usize, predicate: fn(char) -> bool) -> usize {
        while at > 0 {
            let byte = bytes[at - 1];
            if byte < 0x80 {
                if !predicate(byte as char) {
                    break;
                }
                at -= 1;
                if at > 0 && bytes[at - 1] == byte {
                    let fill = u64::from_ne_bytes([byte; 8]);
                    while at >= 8 {
                        let word =
                            u64::from_ne_bytes(bytes[at - 8..at].try_into().expect("8-byte chunk"));
                        if word != fill {
                            break;
                        }
                        at -= 8;
                    }
                    while at > 0 && bytes[at - 1] == byte {
                        at -= 1;
                    }
                }
            } else {
                let previous = crate::helpers::prev_char_boundary(bytes, at);
                let (character, _) = crate::helpers::decode_char(bytes, previous);
                if !predicate(character) {
                    break;
                }
                at = previous;
            }
        }
        at
    }

    let body_end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    if fields.is_empty() {
        return 0;
    }

    if greedy_prefix {
        if let Some(literal) = fields.iter().rev().find_map(|field| match field {
            AnchoredWhitespaceField::Literal(literal) if literal.len() >= 2 => Some(*literal),
            _ => None,
        }) {
            let finder = memchr::memmem::Finder::new(literal);
            let delimited = finder.find_iter(&bytes[..body_end]).any(|start| {
                let end = start + literal.len();
                if start == 0 || end >= body_end {
                    return false;
                }
                let previous = crate::helpers::prev_char_boundary(bytes, start);
                let (before, _) = crate::helpers::decode_char(bytes, previous);
                let (after, _) = crate::helpers::decode_char(bytes, end);
                whitespace(before) && whitespace(after)
            });
            if !delimited {
                return 0;
            }
        }
        let mut at = if trailing_whitespace {
            consume_reverse(bytes, body_end, whitespace)
        } else {
            body_end
        };
        for (index, field) in fields.iter().enumerate().rev() {
            let field_end = at;
            at = match field {
                AnchoredWhitespaceField::Literal(literal) => {
                    let start = at.saturating_sub(literal.len());
                    if bytes.get(start..at) != Some(*literal) {
                        return 0;
                    }
                    start
                }
                AnchoredWhitespaceField::Run(predicate) => consume_reverse(bytes, at, *predicate),
                AnchoredWhitespaceField::DotTail(excluded) => bytes[..at]
                    .iter()
                    .rposition(|byte| byte == excluded)
                    .map_or(0, |position| position + 1),
            };
            if at == field_end {
                return 0;
            }
            if index > 0 {
                let separator_end = at;
                at = consume_reverse(bytes, at, whitespace);
                if at == separator_end {
                    return 0;
                }
            }
        }

        let separator_end = at;
        at = consume_reverse(bytes, at, whitespace);
        if at == separator_end {
            return 0;
        }
        if let Some(last_newline) = crate::helpers::simd::memrchr(b'\n', &bytes[..at]) {
            let leading_end = last_newline + 1;
            if consume_forward(bytes, 0, whitespace) < leading_end {
                return 0;
            }
        }
        return 1;
    }

    let mut at = consume_forward(&bytes[..body_end], 0, whitespace);
    for (index, field) in fields.iter().enumerate() {
        let field_start = at;
        at = match field {
            AnchoredWhitespaceField::Literal(literal) => {
                if !bytes[at..body_end].starts_with(literal) {
                    return 0;
                }
                at + literal.len()
            }
            AnchoredWhitespaceField::Run(predicate) => {
                consume_forward(&bytes[..body_end], at, *predicate)
            }
            AnchoredWhitespaceField::DotTail(excluded) => {
                if crate::helpers::simd::memchr(*excluded, &bytes[at..body_end]).is_some() {
                    return 0;
                }
                body_end
            }
        };
        if at == field_start {
            return 0;
        }
        if index + 1 < fields.len() {
            let separator_start = at;
            if matches!(fields[index + 1], AnchoredWhitespaceField::DotTail(_)) {
                if at >= body_end {
                    return 0;
                }
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !whitespace(character) {
                    return 0;
                }
                at += width;
            } else {
                at = consume_forward(&bytes[..body_end], at, whitespace);
            }
            if at == separator_start {
                return 0;
            }
        }
    }
    if trailing_whitespace {
        at = consume_forward(&bytes[..body_end], at, whitespace);
    }
    usize::from(at == body_end)
}

/// One literal or Unicode-whitespace run in a deterministic markup opener.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub enum MarkupOpenerPiece {
    /// Exact ASCII bytes.
    Literal(&'static [u8]),
    /// A greedy Unicode-whitespace run.
    Whitespace {
        /// Minimum scalar count.
        min: usize,
    },
}

/// Count paired tags with independently optional namespaces and optional
/// attributes.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_paired_tags<ON, CN, WS>(
    bytes: &[u8],
    open_tags: &[&[u8]],
    close_tags: &[&[u8]],
    open_namespace: ON,
    close_namespace: CN,
    whitespace: WS,
) -> usize
where
    ON: Fn(char) -> bool,
    CN: Fn(char) -> bool,
    WS: Fn(char) -> bool,
{
    fn after_namespace<F>(bytes: &[u8], start: usize, member: &F) -> usize
    where
        F: Fn(char) -> bool,
    {
        let mut at = start;
        let mut count = 0;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !member(character) {
                break;
            }
            at += width;
            count += 1;
        }
        if count != 0 && bytes.get(at) == Some(&b':') {
            at + 1
        } else {
            start
        }
    }

    fn open_end<WS>(bytes: &[u8], start: usize, tags: &[&[u8]], whitespace: &WS) -> Option<usize>
    where
        WS: Fn(char) -> bool,
    {
        for tag in tags {
            if !bytes[start..].starts_with(tag) {
                continue;
            }
            let at = start + tag.len();
            if bytes.get(at) == Some(&b'>') {
                return Some(at + 1);
            }
            if at < bytes.len() {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if whitespace(character)
                    && let Some(relative) = crate::helpers::simd::memchr(b'>', &bytes[at + width..])
                {
                    return Some(at + width + relative + 1);
                }
            }
        }
        None
    }

    fn close_end(bytes: &[u8], start: usize, tags: &[&[u8]]) -> Option<usize> {
        tags.iter().find_map(|tag| {
            bytes[start..]
                .starts_with(tag)
                .then_some(start + tag.len())
                .filter(|&at| bytes.get(at) == Some(&b'>'))
                .map(|at| at + 1)
        })
    }

    let mut count = 0;
    let mut from = 0;
    while let Some(relative) = crate::helpers::simd::memchr(b'<', &bytes[from..]) {
        let begin = from + relative;
        let name_start = after_namespace(bytes, begin + 1, &open_namespace);
        let Some(body_start) = open_end(bytes, name_start, open_tags, &whitespace) else {
            from = begin + 1;
            continue;
        };

        let mut close_from = body_start;
        let end = loop {
            let Some(relative) = crate::helpers::simd::memchr(b'<', &bytes[close_from..]) else {
                return count;
            };
            let candidate = close_from + relative;
            if bytes.get(candidate + 1) != Some(&b'/') {
                close_from = candidate + 1;
                continue;
            }
            let name_start = after_namespace(bytes, candidate + 2, &close_namespace);
            if let Some(end) = close_end(bytes, name_start, close_tags) {
                break end;
            }
            close_from = candidate + 1;
        };
        count += 1;
        from = end;
    }
    count
}

/// Count deterministic markup openers followed by a fixed inner tag and a
/// lazy body.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_markup_lazy_blocks<WS>(
    bytes: &[u8],
    branches: &[&[MarkupOpenerPiece]],
    inner_open: &[u8],
    inner_close: &'static [u8],
    close_finder: &crate::OnceLock<Substring>,
    whitespace: WS,
) -> usize
where
    WS: Fn(char) -> bool,
{
    fn body_start<WS>(
        bytes: &[u8],
        start: usize,
        pieces: &[MarkupOpenerPiece],
        inner_open: &[u8],
        whitespace: &WS,
    ) -> Option<usize>
    where
        WS: Fn(char) -> bool,
    {
        let mut at = start;
        for piece in pieces {
            match piece {
                MarkupOpenerPiece::Literal(literal) => {
                    if !bytes[at..].starts_with(literal) {
                        return None;
                    }
                    at += literal.len();
                }
                MarkupOpenerPiece::Whitespace { min } => {
                    let mut count = 0;
                    while at < bytes.len() {
                        let (character, width) = crate::helpers::decode_char(bytes, at);
                        if !whitespace(character) {
                            break;
                        }
                        at += width;
                        count += 1;
                    }
                    if count < *min {
                        return None;
                    }
                }
            }
        }
        if bytes.get(at) != Some(&b'>') {
            return None;
        }
        at += 1;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !whitespace(character) {
                break;
            }
            at += width;
        }
        bytes[at..]
            .starts_with(inner_open)
            .then_some(at + inner_open.len())
    }

    let finder = close_finder.get_or_init(|| Substring::new(inner_close));
    let mut count = 0;
    let mut from = 0;
    while let Some(relative) = crate::helpers::simd::memchr(b'<', &bytes[from..]) {
        let begin = from + relative;
        let mut matched = None;
        for branch in branches {
            let Some(body_start) = body_start(bytes, begin + 1, branch, inner_open, &whitespace)
            else {
                continue;
            };
            if let Some(close) = finder.find(bytes, body_start) {
                matched = Some(close + inner_close.len());
                break;
            }
        }
        if let Some(end) = matched {
            count += 1;
            from = end;
        } else {
            from = begin + 1;
        }
    }
    count
}

/// Count two bounded excluded fields separated by a markup element.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_markup_excluded_fields<WS>(
    bytes: &[u8],
    opener: u8,
    first_excluded: &[u8],
    first_min: usize,
    first_max: usize,
    separator: u8,
    inner_open: u8,
    inner_close: u8,
    second_excluded: &[u8],
    second_min: usize,
    second_max: usize,
    final_open: u8,
    whitespace: WS,
) -> usize
where
    WS: Fn(char) -> bool,
{
    fn split_run<WS>(
        bytes: &[u8],
        start: usize,
        excluded: &[u8],
        terminator: u8,
        min: usize,
        max: usize,
        trim_trailing: bool,
        whitespace: &WS,
    ) -> Option<usize>
    where
        WS: Fn(char) -> bool,
    {
        let mut at = start;
        let mut total = 0usize;
        let mut first_nonspace = None;
        let mut last_nonspace = None;
        while at < bytes.len() {
            let byte = bytes[at];
            if byte < 0x80 && excluded.contains(&byte) {
                break;
            }
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !whitespace(character) {
                first_nonspace.get_or_insert(total);
                last_nonspace = Some(total);
            }
            at += width;
            total += 1;
        }
        if bytes.get(at) != Some(&terminator) || total < min {
            return None;
        }
        let required = if trim_trailing {
            first_nonspace
                .zip(last_nonspace)
                .map_or(min, |(first, last)| (last - first + 1).max(min))
        } else {
            first_nonspace.map_or(min, |first| (total - first).max(min))
        };
        (required <= max).then_some(at)
    }

    let mut count = 0;
    let mut from = 0;
    while let Some(relative) = crate::helpers::simd::memchr(opener, &bytes[from..]) {
        let start = from + relative;
        let Some(separator_at) = split_run(
            bytes,
            start + 1,
            first_excluded,
            separator,
            first_min,
            first_max,
            false,
            &whitespace,
        ) else {
            from = start + 1;
            continue;
        };
        let mut at = separator_at + 1;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !whitespace(character) {
                break;
            }
            at += width;
        }
        if bytes.get(at) != Some(&inner_open) {
            from = start + 1;
            continue;
        }
        let Some(relative) = crate::helpers::simd::memchr(inner_close, &bytes[at + 1..]) else {
            break;
        };
        at += relative + 2;
        let Some(final_at) = split_run(
            bytes,
            at,
            second_excluded,
            final_open,
            second_min,
            second_max,
            true,
            &whitespace,
        ) else {
            from = start + 1;
            continue;
        };
        count += 1;
        from = final_at + 1;
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Find `opener + space* + capture(word+) + space* + suffix`.
#[doc(hidden)]
#[must_use]
pub fn find_template_placeholder(
    bytes: &[u8],
    from: usize,
    opener: &Substring,
    opener_len: usize,
    suffix: &[u8],
    word_mask: u128,
    space_mask: u128,
    word: fn(char) -> bool,
    space: fn(char) -> bool,
) -> Option<(usize, usize, usize, usize)> {
    #[inline]
    fn class_end(bytes: &[u8], mut at: usize, mask: u128, predicate: fn(char) -> bool) -> usize {
        while at < bytes.len() {
            let (matches, width) = if bytes[at].is_ascii() {
                ((mask >> bytes[at]) & 1 != 0, 1)
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                (predicate(character), width)
            };
            if !matches {
                break;
            }
            at += width;
        }
        at
    }

    let mut search = from;
    while let Some(start) = opener.find(bytes, search) {
        let capture_start = class_end(bytes, start + opener_len, space_mask, space);
        let capture_end = class_end(bytes, capture_start, word_mask, word);
        if capture_end > capture_start {
            let suffix_start = class_end(bytes, capture_end, space_mask, space);
            if bytes[suffix_start..].starts_with(suffix) {
                return Some((
                    start,
                    suffix_start + suffix.len(),
                    capture_start,
                    capture_end,
                ));
            }
        }
        search = start + 1;
    }
    None
}

/// Locate the greedy span of a whole-pattern wildcard, optionally bounded by
/// the single byte excluded by its character class.
#[doc(hidden)]
#[must_use]
pub fn find_greedy_any(
    bytes: &[u8],
    from: usize,
    terminator: Option<u8>,
) -> Option<(usize, usize)> {
    let remaining = bytes.get(from..)?;
    let end = terminator
        .and_then(|byte| crate::helpers::simd::memchr(byte, remaining))
        .map_or(bytes.len(), |relative| from + relative);
    Some((from, end))
}

/// Locate a single ASCII delimiter surrounded by optional Unicode whitespace.
#[doc(hidden)]
#[must_use]
pub fn find_whitespace_delimiter(
    bytes: &[u8],
    from: usize,
    delimiter: u8,
) -> Option<(usize, usize)> {
    let at = crate::helpers::find_byte_set(bytes, from, &[delimiter])?;
    let mut start = at;
    while start > from {
        let previous = crate::helpers::prev_char_boundary(bytes, start);
        if previous < from
            || !crate::helpers::is_space(crate::helpers::decode_char(bytes, previous).0)
        {
            break;
        }
        start = previous;
    }
    let mut end = at + 1;
    while end < bytes.len() {
        let (character, width) = crate::helpers::decode_char(bytes, end);
        if !crate::helpers::is_space(character) {
            break;
        }
        end += width;
    }
    Some((start, end))
}

/// Locate the full line containing `literal`, bounded on both sides by `terminator`.
#[doc(hidden)]
#[must_use]
pub fn find_greedy_any_literal_line(
    bytes: &[u8],
    from: usize,
    literal: u8,
    terminator: u8,
) -> Option<(usize, usize)> {
    let found = crate::helpers::find_byte_set(bytes, from, &[literal])?;
    let start = bytes[from..found]
        .iter()
        .rposition(|byte| *byte == terminator)
        .map_or(from, |offset| from + offset + 1);
    let end = crate::helpers::find_byte_set(bytes, found + 1, &[terminator]).unwrap_or(bytes.len());
    Some((start, end))
}

/// Find a Unicode whitespace/word/whitespace record whose description consumes
/// Count one anchored bounded marker run, required Unicode whitespace, a
/// folded finite keyword, and optional trailing whitespace.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_anchored_folded_marker<WS, END>(
    bytes: &[u8],
    marker: u8,
    marker_min: usize,
    marker_max: usize,
    whitespace_min: usize,
    keywords: &[&[u8]],
    whitespace: WS,
    is_end: END,
) -> usize
where
    WS: Fn(char) -> bool,
    END: Fn(usize) -> bool,
{
    let mut at = 0;
    let mut marker_count = 0;
    while marker_count < marker_max && bytes.get(at) == Some(&marker) {
        at += 1;
        marker_count += 1;
    }
    if marker_count < marker_min {
        return 0;
    }
    let mut whitespace_count = 0;
    while at < bytes.len() {
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if !whitespace(character) {
            break;
        }
        at += width;
        whitespace_count += 1;
    }
    if whitespace_count < whitespace_min {
        return 0;
    }
    for keyword in keywords {
        let Some(mut end) = folded_ascii_prefix_end(bytes, at, keyword) else {
            continue;
        };
        while end < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, end);
            if !whitespace(character) {
                break;
            }
            end += width;
        }
        if is_end(end) {
            return 1;
        }
    }
    0
}

/// Count a fixed opener followed by two nonempty delimiter-excluding fields.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
pub fn count_two_excluded_fields(
    bytes: &[u8],
    opener: &'static [u8],
    first_excluded: u8,
    first_min: usize,
    middle: &[u8],
    second_excluded: u8,
    second_min: usize,
    suffix: &[u8],
    finder: &crate::OnceLock<Substring>,
) -> usize {
    fn scalar_count(bytes: &[u8]) -> usize {
        let mut count = 0;
        let mut at = 0;
        while at < bytes.len() {
            at += crate::helpers::decode_char(bytes, at).1;
            count += 1;
        }
        count
    }

    let mut count = 0;
    let mut from = 0;
    while let Some(start) = find_fixed_prefix(bytes, from, opener, finder) {
        let first_start = start + opener.len();
        let Some(relative) = crate::helpers::simd::memchr(first_excluded, &bytes[first_start..])
        else {
            break;
        };
        let first_end = first_start + relative;
        if scalar_count(&bytes[first_start..first_end]) < first_min
            || !bytes[first_end..].starts_with(middle)
        {
            from = start + 1;
            continue;
        }
        let second_start = first_end + middle.len();
        let Some(relative) = crate::helpers::simd::memchr(second_excluded, &bytes[second_start..])
        else {
            from = start + 1;
            continue;
        };
        let second_end = second_start + relative;
        if scalar_count(&bytes[second_start..second_end]) < second_min
            || !bytes[second_end..].starts_with(suffix)
        {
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
/// Count matches around a required inner literal with deterministic class-run
/// fields on both sides and a greedy single-line tail.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_required_inner_fields<L, D, W, H, Q>(
    bytes: &[u8],
    opener: &[u8],
    inner: &'static [u8],
    inner_finder: &crate::OnceLock<Substring>,
    leading: L,
    left_run: D,
    left_required: W,
    right_run: H,
    right_required: Q,
) -> usize
where
    L: Fn(char) -> bool,
    D: Fn(char) -> bool,
    W: Fn(char) -> bool,
    H: Fn(char) -> bool,
    Q: Fn(char) -> bool,
{
    let opener_present = if let [opener] = opener {
        crate::helpers::simd::memchr(*opener, bytes).is_some()
    } else {
        find_literal(bytes, opener).is_some()
    };
    if !opener_present {
        return 0;
    }
    let inner_finder = inner_finder.get_or_init(|| Substring::new(inner));

    let mut count = 0;
    let mut from = 0;
    while let Some(candidate) = if bytes[from..].starts_with(inner) {
        Some(from)
    } else {
        inner_finder.find(bytes, from)
    } {
        if candidate == 0 {
            from = candidate + inner.len();
            continue;
        }

        let (required_start, character) = if bytes[candidate - 1].is_ascii() {
            (candidate - 1, bytes[candidate - 1] as char)
        } else {
            let start = crate::helpers::prev_char_boundary(bytes, candidate);
            (start, crate::helpers::decode_char(bytes, start).0)
        };
        if !left_required(character) {
            from = candidate + inner.len();
            continue;
        }

        let mut opener_end = required_start;
        while opener_end > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, opener_end);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !left_run(character) {
                break;
            }
            opener_end = previous;
        }
        let Some(opener_start) = opener_end.checked_sub(opener.len()) else {
            from = candidate + inner.len();
            continue;
        };
        if &bytes[opener_start..opener_end] != opener {
            from = candidate + inner.len();
            continue;
        }

        let mut match_start = opener_start;
        while match_start > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, match_start);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !leading(character) {
                break;
            }
            match_start = previous;
        }

        let mut at = candidate + inner.len();
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !right_run(character) {
                break;
            }
            at += width;
        }
        if at >= bytes.len() {
            from = candidate + inner.len();
            continue;
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if !right_required(character) {
            from = candidate + inner.len();
            continue;
        }
        at += width;

        count += 1;
        from =
            crate::helpers::simd::memchr(b'\n', &bytes[at..]).map_or(bytes.len(), |end| at + end);
    }
    count
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
/// Count folded fixed tags containing a greedy attribute assignment.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_folded_tag_attributes<TB, AB, WS, UQ>(
    bytes: &[u8],
    tag_finder: &super::CiFoldedLiteralSet,
    attribute_finder: &super::CiFoldedLiteralSet,
    terminator: u8,
    quotes: &[u8],
    tag_boundary: TB,
    attribute_boundary: AB,
    whitespace: WS,
    unquoted: UQ,
) -> usize
where
    TB: Fn(&[u8], usize) -> bool,
    AB: Fn(&[u8], usize) -> bool,
    WS: Fn(char) -> bool,
    UQ: Fn(char) -> bool,
{
    fn advance(bytes: &[u8], at: usize) -> usize {
        at + crate::helpers::decode_char(bytes, at).1
    }

    fn skip_while<F>(bytes: &[u8], mut at: usize, predicate: &F) -> usize
    where
        F: Fn(char) -> bool,
    {
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !predicate(character) {
                break;
            }
            at += width;
        }
        at
    }

    fn value_end<WS, UQ>(
        bytes: &[u8],
        mut at: usize,
        quotes: &[u8],
        whitespace: &WS,
        unquoted: &UQ,
    ) -> Option<usize>
    where
        WS: Fn(char) -> bool,
        UQ: Fn(char) -> bool,
    {
        at = skip_while(bytes, at, whitespace);
        if bytes.get(at).copied() != Some(b'=') {
            return None;
        }
        at = skip_while(bytes, at + 1, whitespace);
        if let Some(&quote) = bytes.get(at).filter(|byte| quotes.contains(byte)) {
            let value_start = at + 1;
            let relative = crate::helpers::simd::memchr(quote, bytes.get(value_start..)?)?;
            return (relative > 0).then_some(value_start + relative + 1);
        }
        let value_start = at;
        at = skip_while(bytes, at, unquoted);
        (at > value_start).then_some(at)
    }

    let mut count = 0;
    let mut from = 0;
    while let Some((tag_start, tag_end)) = tag_finder.find(bytes, from) {
        if !tag_boundary(bytes, tag_end) {
            from = advance(bytes, tag_start);
            continue;
        }
        let prefix_end = crate::helpers::simd::memchr(terminator, &bytes[tag_end..])
            .map_or(bytes.len(), |relative| tag_end + relative);
        let mut attribute_from = tag_end;
        let mut matched_end = None;
        while let Some((attribute_start, attribute_end)) =
            attribute_finder.find(bytes, attribute_from)
        {
            if attribute_start >= prefix_end {
                break;
            }
            if attribute_boundary(bytes, attribute_start)
                && let Some(end) = value_end(bytes, attribute_end, quotes, &whitespace, &unquoted)
            {
                matched_end = Some(end);
            }
            attribute_from = advance(bytes, attribute_start);
        }
        if let Some(end) = matched_end {
            count += 1;
            from = end;
        } else if prefix_end == bytes.len() {
            break;
        } else {
            from = prefix_end + 1;
        }
    }
    count
}

/// Whether a non-ASCII scalar can case-fold to one of the ASCII lead bytes.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn contains_folded_ascii_lead(bytes: &[u8], lead_mask: u128) -> bool {
    // These are the only non-ASCII simple-fold orbits containing ASCII.
    ((lead_mask >> b's') & 1 != 0 && find_literal(bytes, "ſ".as_bytes()).is_some())
        || ((lead_mask >> b'k') & 1 != 0 && find_literal(bytes, "\u{212a}".as_bytes()).is_some())
}

/// One separator-and-suffix branch after a shared fixed prefix.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct CommonPrefixClassSuffix<'a> {
    /// Separator byte immediately following the shared prefix.
    pub separator: u8,
    /// Fixed suffix following the separator.
    pub suffix: &'a [u8],
}

/// Count two literal languages that cannot overlap each other.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn count_disjoint_suffix_literals<const N: usize, const M: usize>(
    bytes: &[u8],
    first: &[u8; N],
    second: &[u8; M],
) -> usize {
    DisjointSuffixLiterals::new(first, second).count(bytes)
}

/// Count an anchored identifier followed by optional whitespace and a literal.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_anchored_identifier_assignment(
    bytes: &[u8],
    suffix: &[u8],
    rest_scanner: &crate::helpers::RangeScanner,
    first: fn(char) -> bool,
    rest: fn(char) -> bool,
    whitespace: fn(char) -> bool,
) -> usize {
    if suffix.is_empty() || find_literal(bytes, suffix).is_none() || bytes.is_empty() {
        return 0;
    }
    let (character, width) = crate::helpers::decode_char(bytes, 0);
    if !first(character) {
        return 0;
    }
    let mut at = width;
    while at < bytes.len() {
        if bytes[at].is_ascii() {
            let end = rest_scanner
                .find_complement(bytes, at)
                .unwrap_or(bytes.len());
            if end != at {
                at = end;
                continue;
            }
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if !rest(character) {
            break;
        }
        at += width;
    }
    while at < bytes.len() {
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if !whitespace(character) {
            break;
        }
        at += width;
    }
    usize::from(bytes[at..].starts_with(suffix))
}

/// Validate an anchored package requirement prefix.
#[doc(hidden)]
#[inline(never)]
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit in the specialized calling convention"
)]
#[must_use]
pub fn count_anchored_requirement(
    bytes: &[u8],
    extra_open: u8,
    extra_close: u8,
    comparators: &[&[u8]],
    rest_scanner: &crate::helpers::RangeScanner,
    first: fn(char) -> bool,
    rest: fn(char) -> bool,
    extra_body: fn(char) -> bool,
    pre_comparator: fn(char) -> bool,
    post_comparator: fn(char) -> bool,
    value: fn(char) -> bool,
) -> usize {
    if bytes.is_empty() {
        return 0;
    }
    let (character, width) = crate::helpers::decode_char(bytes, 0);
    if !first(character) {
        return 0;
    }
    let mut at = rest_scanner
        .find_complement(bytes, width)
        .unwrap_or(bytes.len());
    while at < bytes.len() {
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if !rest(character) {
            break;
        }
        at += width;
    }
    if bytes.get(at) == Some(&extra_open) {
        at += 1;
        let body_start = at;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !extra_body(character) {
                break;
            }
            at += width;
        }
        if at == body_start || bytes.get(at) != Some(&extra_close) {
            return 0;
        }
        at += 1;
    }
    loop {
        if let Some(comparator) = comparators
            .iter()
            .find(|comparator| bytes[at..].starts_with(comparator))
        {
            at += comparator.len();
            break;
        }
        if at >= bytes.len() {
            return 0;
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if !pre_comparator(character) {
            return 0;
        }
        at += width;
    }
    while at < bytes.len() {
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if value(character) {
            return 1;
        }
        if !post_comparator(character) {
            return 0;
        }
        at += width;
    }
    0
}
