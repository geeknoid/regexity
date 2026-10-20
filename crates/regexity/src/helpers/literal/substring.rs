//! Fixed-needle substring search: [`Substring`].

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

/// Reusable SIMD substring searcher for a fixed needle. Build the
/// `memmem::Finder` once per pattern via `OnceLock` to avoid per-call setup.
#[derive(Debug)]
pub struct Substring {
    finder: memchr::memmem::Finder<'static>,
    single: Option<u8>,
    needle: &'static [u8],
    probe: Option<(u8, usize)>,
}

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

/// One branch in an ASCII anchored edge/pair alternation.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct AsciiEdgePairAlternative {
    /// ASCII membership of the first scalar.
    pub first_mask: u128,
    /// ASCII membership of the second scalar for pair branches.
    pub second_mask: u128,
    /// `0` start, `1` pair, `2` end, `3` end-or-final-terminator.
    pub kind: u8,
}

/// Lookup table for the unanchored two-byte branches of an edge alternation.
#[doc(hidden)]
#[derive(Clone, Debug)]
pub struct AsciiEdgePairTable {
    seconds: [u128; 128],
}

impl AsciiEdgePairTable {
    /// Build the pair lookup once for a generated matcher.
    #[must_use]
    pub fn new(branches: &[AsciiEdgePairAlternative]) -> Self {
        let mut seconds = [0u128; 128];
        for branch in branches {
            for first in 0u8..=127 {
                if branch.first_mask & (1u128 << first) != 0 {
                    seconds[first as usize] |= branch.second_mask;
                }
            }
        }
        Self { seconds }
    }

    #[inline]
    fn matches(&self, first: u8, second: u8) -> bool {
        self.seconds[first as usize] & (1u128 << second) != 0
    }
}

impl Substring {
    /// Build a searcher for a `'static` needle, borrowing it.
    ///
    /// This is what generated code calls: every emitted needle is a byte-string
    /// literal, so it already has the `'static` lifetime the finder wants and
    /// nothing needs to be copied.
    #[must_use]
    pub fn new(needle: &'static [u8]) -> Self {
        let probe = (needle.len() >= 4)
            .then(|| {
                needle
                    .iter()
                    .copied()
                    .enumerate()
                    .min_by_key(|(_, byte)| substring_probe_frequency(*byte))
                    .map(|(offset, byte)| (byte, offset))
            })
            .flatten();
        Self {
            finder: memchr::memmem::Finder::new(needle),
            single: match needle {
                [byte] => Some(*byte),
                _ => None,
            },
            needle,
            probe,
        }
    }

    /// Cache a byte probe for a shared Count prefix of at least two bytes.
    #[doc(hidden)]
    #[must_use]
    pub fn new_count_prefix(needle: &'static [u8]) -> Self {
        let mut finder = Self::new(needle);
        if finder.probe.is_none() && needle.len() >= 2 {
            finder.probe = needle
                .iter()
                .copied()
                .enumerate()
                .min_by_key(|(_, byte)| substring_probe_frequency(*byte))
                .map(|(offset, byte)| (byte, offset));
        }
        finder
    }

    /// Find the needle at or after byte offset `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        if from > bytes.len() {
            return None;
        }
        let haystack = &bytes[from..];
        if let Some(byte) = self.single {
            return memchr::memchr(byte, haystack).map(|index| index + from);
        }
        self.finder.find(haystack).map(|index| index + from)
    }

    /// Count non-overlapping occurrences of a non-empty needle.
    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8], needle_len: usize) -> usize {
        debug_assert!(needle_len > 0);
        if let Some(byte) = self.single {
            return memchr::memchr_iter(byte, bytes).count();
        }
        let mut count = 0;
        let mut from = 0;
        while let Some(start) = self.finder.find(&bytes[from..]) {
            count += 1;
            from += start + needle_len;
        }
        count
    }

    /// Count an exact whole-literal matcher with an adaptively gated probe.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn count_with_probe(&self, bytes: &[u8], needle_len: usize) -> usize {
        if bytes.len() < 1_024 {
            return self.count(bytes, needle_len);
        }
        let sample = &bytes[..bytes.len().min(512)];
        let Some((probe, offset, sample_candidates)) = sampled_probe(self.needle, sample) else {
            return self.count(bytes, needle_len);
        };
        if sample_candidates == 5 {
            return self.count(bytes, needle_len);
        }
        let mut state = super::super::count_kernel::ForwardCount::new();
        let mut candidates = 0;
        let mut previous = None;
        while let Some(found) = state
            .from()
            .checked_add(offset)
            .and_then(|probe_from| memchr::memchr(probe, bytes.get(probe_from..)?))
            .map(|relative| state.from() + offset + relative)
        {
            candidates += 1;
            if candidates == 16 && previous.is_some_and(|previous| found - previous <= 8) {
                // Earlier starts have already been counted or ruled out by the probe.
                return state.finish() + self.count(&bytes[found - offset..], needle_len);
            }
            previous = Some(found);
            let start = found - offset;
            if bytes[start..].starts_with(self.needle) {
                state.accept_nonempty(start, start + needle_len);
            } else {
                state.reject_byte(start);
            }
        }
        state.finish()
    }

    /// Count with a caller-selected probe and dense-candidate fallback.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn count_with_byte_probe(
        &self,
        bytes: &[u8],
        needle_len: usize,
        probe: u8,
        probe_offset: usize,
    ) -> usize {
        if memchr::memchr_iter(probe, &bytes[..bytes.len().min(512)])
            .take(5)
            .count()
            == 5
        {
            return self.count(bytes, needle_len);
        }
        let mut state = super::super::count_kernel::ForwardCount::new();
        let mut candidates = 0;
        let mut previous = None;
        while let Some(found) = state
            .from()
            .checked_add(probe_offset)
            .and_then(|from| memchr::memchr(probe, bytes.get(from..)?))
            .map(|relative| state.from() + probe_offset + relative)
        {
            if candidates == 16 && previous.is_some_and(|previous| found - previous <= 8) {
                return state.finish() + self.count(&bytes[found - probe_offset..], needle_len);
            }
            candidates += 1;
            previous = Some(found);
            let start = found - probe_offset;
            if bytes[start..].starts_with(self.needle) {
                state.accept_nonempty(start, start + needle_len);
            } else {
                state.reject_byte(start);
            }
        }
        state.finish()
    }

    /// Find an explicit structural candidate with an adaptively gated probe.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn find_with_probe(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let Some((probe, offset)) = self.probe else {
            return self.find(bytes, from);
        };
        self.find_with_byte_probe(bytes, from, probe, offset)
    }

    /// Find with a caller-selected probe, falling back when candidates are dense.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn find_with_byte_probe(
        &self,
        bytes: &[u8],
        from: usize,
        probe: u8,
        offset: usize,
    ) -> Option<usize> {
        let sample_end = (from + 512).min(bytes.len());
        if memchr::memchr_iter(probe, bytes.get(from..sample_end)?)
            .take(5)
            .count()
            == 5
        {
            return self.find(bytes, from);
        }
        let mut probe_from = from.checked_add(offset)?;
        let mut candidates = 0;
        let mut previous = None;
        loop {
            let found = probe_from + memchr::memchr(probe, bytes.get(probe_from..)?)?;
            candidates += 1;
            if candidates == 16 && previous.is_some_and(|previous| found - previous <= 8) {
                return self.find(bytes, found - offset);
            }
            previous = Some(found);
            let start = found - offset;
            if bytes[start..].starts_with(self.needle) {
                return Some(start);
            }
            probe_from = found + 1;
        }
    }
}

fn sampled_probe(needle: &[u8], sample: &[u8]) -> Option<(u8, usize, usize)> {
    let mut frequencies = [0u16; 256];
    for &byte in sample {
        frequencies[byte as usize] += 1;
    }

    let mut seen = [false; 256];
    let mut best = None;
    for (offset, &byte) in needle.iter().enumerate() {
        if core::mem::replace(&mut seen[byte as usize], true) {
            continue;
        }
        let candidates = usize::from(frequencies[byte as usize].min(5));
        let key = (candidates, substring_probe_frequency(byte), offset);
        if best.is_none_or(|(_, best_offset, best_candidates)| {
            key < (
                best_candidates,
                substring_probe_frequency(needle[best_offset]),
                best_offset,
            )
        }) {
            best = Some((byte, offset, candidates));
        }
    }
    best
}

/// Count a fixed prefix followed by an optional byte, suffix, and nonempty tail.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_prefix_tails(
    bytes: &[u8],
    finder: &Substring,
    prefix_len: usize,
    optional: Option<u8>,
    suffix: &[u8],
    whitespace: Option<fn(char) -> bool>,
    excluded: u8,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some(start) = finder.find_with_probe(bytes, from) {
        let mut at = start + prefix_len;
        if optional.is_some_and(|byte| bytes.get(at) == Some(&byte)) {
            at += 1;
        }
        if !bytes[at..].starts_with(suffix) {
            from = start + 1;
            continue;
        }
        at += suffix.len();
        let tail_start = at;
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
        } else {
            at = memchr::memchr(excluded, &bytes[at..]).map_or(bytes.len(), |found| at + found);
        }
        if at == tail_start {
            from = start + 1;
            continue;
        }
        count += 1;
        from = at;
    }
    count
}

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
                0 => bytes[at..].starts_with(suffix).then_some(at + suffix.len()),
                1 => (at == bytes.len()).then_some(at),
                2 => crate::helpers::is_end_z(bytes, at, terminator).then_some(at),
                _ => None,
            })
        }
    };
    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(start) = finder.find_with_probe(bytes, from) {
        let mut at = start + prefix_len;
        if let Some(optional) = optional {
            if bytes.get(at) == Some(&optional) {
                at += 1;
            }
        } else if let Some((opener, excluded)) = optional_dot_tail {
            let present = (bytes.get(at) == Some(&opener)).then(|| {
                let body_start = at + 1;
                excluded.map_or(bytes.len(), |excluded| {
                    memchr::memchr(excluded, &bytes[body_start..])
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
    while let Some(offset) = memchr::memchr(separator, &bytes[candidate_from..]) {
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
    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(start) = if opener_len == 1 {
        finder.find(bytes, from)
    } else {
        finder.find_with_byte_probe(bytes, from, probe, probe_offset)
    } {
        let mut at = start + opener_len;
        let mut valid = true;
        for (index, field) in fields.iter().enumerate() {
            let field_start = at;
            let mut field_count = 0usize;
            while at < bytes.len() && field_count < field.max {
                let byte = bytes[at];
                if byte < 0x80 {
                    if (field.ascii_mask >> byte) & 1 == 0 {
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
            let separator = separators[index];
            if separator.is_empty() {
                continue;
            }
            if !bytes[at..].starts_with(separator) && index + 1 == fields.len() {
                while field_count > field.min {
                    at = crate::helpers::prev_char_boundary(bytes, at);
                    field_count -= 1;
                    if bytes[at..].starts_with(separator) {
                        break;
                    }
                }
            }
            if !bytes[at..].starts_with(separator) {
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
    }
    count
}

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
    while let Some(relative) = memchr::memchr(opener, bytes.get(from..).unwrap_or(&[])) {
        let start = from + relative;
        let line_end = memchr::memchr(terminator, &bytes[start + 1..])
            .map_or(bytes.len(), |at| start + 1 + at);
        let last_closer =
            memchr::memrchr(closer, &bytes[start + 1..line_end]).map(|at| start + 1 + at);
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
    while let Some(relative) = memchr::memchr(delimiter, bytes.get(from..).unwrap_or(&[])) {
        let mut at = from + relative + 1;
        loop {
            let event = if escape_active && plain_allows_terminator {
                memchr::memchr2(
                    delimiter,
                    escape.expect("active escape has a byte"),
                    &bytes[at..],
                )
            } else if escape_active {
                memchr::memchr3(
                    delimiter,
                    terminator,
                    escape.expect("active escape has a byte"),
                    &bytes[at..],
                )
            } else {
                memchr::memchr2(delimiter, terminator, &bytes[at..])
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
    while let Some(relative) = memchr::memchr(opener, &bytes[from..]) {
        let start = from + relative;
        let first_body = start + 1;
        let Some(first_offset) = memchr::memchr(first_closer, &bytes[first_body..]) else {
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
        let Some(second_offset) = memchr::memchr(second_closer, &bytes[second_body..]) else {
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
    if bytes
        .get(at)
        .is_some_and(|byte| *byte < 0x80 && (marker_mask >> byte) & 1 != 0)
    {
        at += 1;
    } else {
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
        at += 1;
    }
    let whitespace_start = at;
    at = consume(bytes, at, whitespace_ascii_mask, whitespace);
    usize::from(at > whitespace_start)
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
        if first_end == first_start || !bytes[first_end..].starts_with(middle) {
            from = start + 1;
            continue;
        }
        let second_start = first_end + middle.len();
        let second_end = consume(bytes, second_start, &accepts);
        if second_end == second_start || !bytes[second_end..].starts_with(suffix) {
            from = start + 1;
            continue;
        }
        count += 1;
        from = second_end + suffix.len();
    }
    count
}

fn substring_probe_frequency(byte: u8) -> u16 {
    if byte.is_ascii_uppercase() {
        return 20;
    }
    match byte {
        b'a' | b'b' | b'0' | b'1' | b'_' | b'-' | b' ' => 2_000,
        b'e' | b't' | b'o' | b'i' | b'n' | b's' | b'h' | b'r' => 1_000,
        b'c' | b'u' | b'm' | b'w' | b'd' | b'l' => 500,
        b'f' | b'g' | b'y' | b'p' => 200,
        b'v' | b'k' => 100,
        b'j' | b'x' | b'q' | b'z' => 10,
        b'2'..=b'9' => 100,
        _ => 20,
    }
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
    end_boundary: fn(&[u8], usize) -> bool,
    utf8: bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some((start, candidate_end, pattern)) = set.find_pattern(bytes, from) {
        if !start_boundary(bytes, start) {
            from = if utf8 {
                start + crate::helpers::decode_char(bytes, start).1
            } else {
                start + 1
            };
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

/// One fixed ASCII prefix followed by fixed-width ASCII class atoms.
#[doc(hidden)]
#[derive(Debug)]
pub struct BoundaryFixedClassBranch<'a> {
    /// Fixed prefix used to locate and identify the branch.
    pub prefix: &'a [u8],
    /// One ASCII membership mask per remaining byte.
    pub suffix_masks: &'a [u128],
}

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
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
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
                    bytes[start..].starts_with(branch.prefix)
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

/// Count Unicode-simple-fold literal alternatives accepted by boundaries at both ends.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_folded_boundary_literals(
    bytes: &[u8],
    set: &super::CiFoldedLiteralSet,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
    utf8: bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some((start, candidate_end, candidate_pattern)) =
        set.find_pattern_for_count(bytes, from)
    {
        if !start_boundary(bytes, start) {
            let mut next = if utf8 {
                start + crate::helpers::decode_char(bytes, start).1
            } else {
                start + 1
            };
            while next < bytes.len() && !start_boundary(bytes, next) {
                next += if utf8 {
                    crate::helpers::decode_char(bytes, next).1
                } else {
                    1
                };
            }
            from = next;
            continue;
        }
        let first_pattern = if candidate_pattern == usize::MAX {
            set.folded_at_or_after(bytes, start, 0)
                .map_or(0, |(_, pattern)| pattern)
        } else {
            candidate_pattern
        };
        let mut matched_end = end_boundary(bytes, candidate_end).then_some(candidate_end);
        if matched_end.is_none() {
            let mut pattern = first_pattern + 1;
            while let Some((end, matched_pattern)) = set.folded_at_or_after(bytes, start, pattern) {
                if end_boundary(bytes, end) {
                    matched_end = Some(end);
                    break;
                }
                pattern = matched_pattern + 1;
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

/// A deterministic folded finite set for boundary-wrapped count paths.
#[doc(hidden)]
#[derive(Debug)]
pub struct FoldedBoundaryLiteralSet {
    set: super::CiFoldedLiteralSet,
}

impl FoldedBoundaryLiteralSet {
    /// Build one fixed three-byte ci-Teddy plus the Unicode-fold stream.
    #[must_use]
    pub fn new(literals: &[&str]) -> Self {
        Self {
            set: super::CiFoldedLiteralSet::new_stable_teddy(literals),
        }
    }
}

/// Deterministic exact word-literal set keyed by the first three bytes.
#[doc(hidden)]
#[derive(Debug)]
pub struct StableBoundaryLiteralSet {
    fallback: super::LiteralSet,
    scanner: crate::helpers::RangeScanner,
    patterns: Vec<Box<[u8]>>,
}

impl StableBoundaryLiteralSet {
    /// Build a non-adaptive packed three-byte literal stream.
    #[must_use]
    pub fn new(literals: &[&str]) -> Self {
        let patterns = literals
            .iter()
            .map(|literal| Box::<[u8]>::from(literal.as_bytes()))
            .collect::<Vec<_>>();
        Self {
            fallback: super::LiteralSet::new_nfa(literals, false),
            scanner: crate::helpers::RangeScanner::new(
                &[(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')],
                false,
            ),
            patterns,
        }
    }

    #[inline(always)]
    fn is_word(byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || byte == b'_'
    }

    #[inline(always)]
    fn word_end(&self, bytes: &[u8], from: usize) -> usize {
        self.scanner
            .find_complement(bytes, from)
            .unwrap_or(bytes.len())
    }

    #[inline(never)]
    fn count_ascii_words(&self, bytes: &[u8]) -> usize {
        let mut count = 0;
        let mut from = 0;
        while let Some((start, candidate_end, pattern)) = self.fallback.find_pattern(bytes, from) {
            if start > 0 && Self::is_word(bytes[start - 1]) {
                from = self.word_end(bytes, start);
                continue;
            }
            let mut matched_end = (candidate_end == bytes.len()
                || !Self::is_word(bytes[candidate_end]))
            .then_some(candidate_end);
            if matched_end.is_none() {
                for literal in &self.patterns[pattern + 1..] {
                    if bytes[start..].starts_with(literal) {
                        let end = start + literal.len();
                        if end == bytes.len() || !Self::is_word(bytes[end]) {
                            matched_end = Some(end);
                            break;
                        }
                    }
                }
            }
            if let Some(end) = matched_end {
                count += 1;
                from = end;
            } else {
                from = self.word_end(bytes, candidate_end);
            }
        }
        count
    }
}

/// Count exact ASCII word literals with deterministic three-byte dispatch.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_stable_boundary_literals(
    bytes: &[u8],
    set: &StableBoundaryLiteralSet,
    literals: &[&[u8]],
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
    utf8: bool,
) -> usize {
    if bytes.is_ascii() {
        set.count_ascii_words(bytes)
    } else {
        count_boundary_literals(
            bytes,
            &set.fallback,
            literals,
            start_boundary,
            end_boundary,
            utf8,
        )
    }
}

/// Count deterministic folded finite alternatives accepted by both boundaries.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_stable_folded_boundary_literals(
    bytes: &[u8],
    set: &FoldedBoundaryLiteralSet,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
    utf8: bool,
) -> usize {
    count_folded_boundary_literals(bytes, &set.set, start_boundary, end_boundary, utf8)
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

/// Count a fixed-command record made from whitespace-separated token fields,
/// quoted and parenthesized delimiter-excluding fields, and an optional final
/// bracketed field.
#[doc(hidden)]
#[inline]
#[must_use]
#[allow(clippy::too_many_arguments)]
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
    while from < bytes.len() {
        let start = if dense {
            let mut candidate = from;
            while candidate < bytes.len()
                && (bytes[candidate] != first || !bytes[candidate..].starts_with(command))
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
            from = start + 1;
            continue;
        };
        at = next;
        if !bytes
            .get(at..)
            .is_some_and(|tail| tail.starts_with(token_prefix))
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
        let Some(offset) = memchr::memchr(quote, &bytes[body..]) else {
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
        let Some(separator_offset) = memchr::memchr(group_separator, &bytes[next..]) else {
            return 0;
        };
        let separator = next + separator_offset;
        if separator == next {
            from = start + 1;
            continue;
        }
        let right = separator + 1;
        let Some(close_offset) = memchr::memchr(group_close, &bytes[right..]) else {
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
        let Some(close) =
            memchr::memrchr(optional_close, &bytes[content..]).map(|offset| content + offset)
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

/// Count a fixed-marker record with ASCII fields, an optional bracketed field,
/// and a required nonempty tail ending at a final anchor.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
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

/// Count multiline records centered on a rare fixed marker.
#[doc(hidden)]
#[inline]
#[must_use]
#[allow(clippy::too_many_arguments)]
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
    while let Some(offset) = memchr::memchr(colon, &bytes[candidate_from..]) {
        let colon_at = candidate_from + offset;
        candidate_from = colon_at + 1;
        let content_start =
            memchr::memrchr(line_terminator, &bytes[..colon_at]).map_or(0, |newline| newline + 1);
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
#[allow(clippy::too_many_arguments)]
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
    while let Some(relative) = memchr::memchr(suffix[0], &bytes[candidate_from..]) {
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
#[allow(clippy::too_many_arguments)]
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
    while let Some(relative) = memchr::memchr(open, &bytes[candidate_from..]) {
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
        let marker_start = at;
        at = marker_start;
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
        let Some(relative_close) = memchr::memchr(close, &bytes[body..]) else {
            break;
        };
        let match_end = body + relative_close + 1;
        count += 1;
        from = match_end;
        candidate_from = match_end;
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
    while let Some(offset) = memchr::memchr(suffix_anchor, &bytes[candidate_from..]) {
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
        let content_start = memchr::memrchr(body_excluded, &bytes[match_floor..closing])
            .map_or(match_floor, |newline| match_floor + newline + 1);
        let mut delimiter_from = content_start;
        while let Some(offset) = memchr::memchr(delimiter, &bytes[delimiter_from..closing]) {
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
        let Some(offset) = memchr::memchr(separator, &bytes[from..]) else {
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
        let Some(end_offset) = memchr::memchr(terminator, &bytes[separator_at + 1..]) else {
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
        [a] => memchr::memchr(*a, hay),
        [a, b] => memchr::memchr2(*a, *b, hay),
        [a, b, c] => memchr::memchr3(*a, *b, *c, hay),
        _ => hay.iter().position(|x| stops.contains(x)),
    };
    found.map_or(bytes.len(), |i| from + i)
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
    let final_line = memchr::memrchr(b'\n', bytes).map_or(bytes, |at| &bytes[at + 1..]);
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
    while let Some(relative) = memchr::memchr(opener, &bytes[from..]) {
        let opening = from + relative;
        let Some(relative) = memchr::memchr(closer, &bytes[opening + 1..]) else {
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
    while let Some(offset) = memchr::memchr(delimiter, bytes.get(from..).unwrap_or_default()) {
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
#[allow(clippy::too_many_arguments)]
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
    while let Some(relative) = memchr::memchr(probe, bytes.get(probe_from..).unwrap_or(&[])) {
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

/// Count folded or exact labels followed by whitespace, optional punctuation,
/// and bounded numeric fields.
#[doc(hidden)]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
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
        search_from: &mut [usize; 4],
        cached: &mut [Option<(usize, usize)>; 4],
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
        || probe_finders.len() > 4
        || probe_finders.len() != probe_lengths.len()
        || fields.is_empty()
        || separators.len() + 1 != fields.len()
    {
        return 0;
    }

    let mut count = 0;
    let mut from = 0;
    let mut search_from = [0; 4];
    let mut cached = [None; 4];
    let exact_probe = (!case_insensitive && bytes.len() >= 1_024)
        .then(|| probe_finders[0].probe)
        .flatten()
        .filter(|(probe, _)| {
            memchr::memchr_iter(*probe, &bytes[..bytes.len().min(512)])
                .take(5)
                .count()
                < 5
        });
    let mut exact_probe_from = 0;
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
                    let Some(relative) = memchr::memchr(probe, haystack) else {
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
            from = end;
        } else {
            from = next_start;
        }
    }
    count
}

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
    if memchr::memchr(action_guard, bytes).is_none() {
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

/// Count fixed-command invocations followed by option triplets, an optional
/// user prefix, and a host token.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_command_token_grammar(
    bytes: &[u8],
    keyword: &[u8],
    finder: &Substring,
    whitespace_start: &crate::helpers::RangeScanner,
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
    fn consume_while(
        bytes: &[u8],
        mut at: usize,
        predicate: impl Fn(char) -> bool,
    ) -> (usize, usize) {
        let mut count = 0;
        while let Some((character, next)) = scalar(bytes, at) {
            if !predicate(character) {
                break;
            }
            at = next;
            count += 1;
        }
        (at, count)
    }

    fn host_end(bytes: &[u8], at: usize) -> Option<usize> {
        let first = *bytes.get(at)?;
        if !first.is_ascii_alphanumeric() {
            return None;
        }
        let (end, tail_count) = consume_while(bytes, at + 1, |character| {
            super::super::unicode::is_word_char(character) || matches!(character, '.' | '-')
        });
        (tail_count != 0).then_some(end)
    }

    if keyword.is_empty() {
        return 0;
    }
    if whitespace_start.find(bytes, 0).is_none() {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let Some(start) = finder.find(bytes, from) else {
            break;
        };
        let after_keyword = start + keyword.len();
        let Some(&next_byte) = bytes.get(after_keyword) else {
            break;
        };
        if next_byte < 0x80 && !(next_byte as char).is_whitespace() {
            from = start + 1;
            continue;
        }
        let (mut at, whitespace_count) =
            consume_while(bytes, after_keyword, super::super::unicode::is_space);
        if whitespace_count == 0 {
            from = start + 1;
            continue;
        }

        let mut retry_from = start + 1;
        while bytes.get(at) == Some(&b'-') {
            let option_start = at;
            let (word_end, word_count) =
                consume_while(bytes, at + 1, super::super::unicode::is_word_char);
            let (argument_start, separator_count) =
                consume_while(bytes, word_end, super::super::unicode::is_space);
            let (argument_end, argument_count) =
                consume_while(bytes, argument_start, |character| {
                    !super::super::unicode::is_space(character)
                });
            let (next, trailing_count) =
                consume_while(bytes, argument_end, super::super::unicode::is_space);
            if word_count == 0 || separator_count == 0 || argument_count == 0 || trailing_count == 0
            {
                at = option_start;
                break;
            }
            at = next;
            retry_from = next;
        }

        let mut user_scan = at;
        let mut user_chars = 0;
        let mut user_host = None;
        while let Some((character, next)) = scalar(bytes, user_scan) {
            if super::super::unicode::is_space(character) {
                break;
            }
            if character == '@'
                && user_chars != 0
                && let Some(end) = host_end(bytes, next)
            {
                user_host = Some(end);
            }
            user_scan = next;
            user_chars += 1;
        }
        let end = user_host.or_else(|| host_end(bytes, at));
        if let Some(end) = end {
            count += 1;
            from = end;
        } else {
            from = retry_from;
        }
    }
    count
}

/// Count an end-anchored greedy line grammar around fixed path literals.
#[doc(hidden)]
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
        for &part in opener {
            if part >= 0 {
                if bytes.get(at).copied()? != part as u8 {
                    return None;
                }
                at += 1;
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if character == char::from(terminator) {
                    return None;
                }
                at += width;
            }
        }
        Some(at)
    }

    let end = if end_z && bytes.last() == Some(&terminator) {
        bytes.len() - 1
    } else {
        bytes.len()
    };
    let line_start = memchr::memrchr(terminator, &bytes[..end]).map_or(0, |at| at + 1);
    let line = &bytes[line_start..end];

    if !opener.is_empty() {
        let opener_finder = memchr::memmem::Finder::new(opener_probe);
        let middle_finder = memchr::memmem::Finder::new(middle);
        let mut from = 0;
        while let Some(start) = opener_finder.find(&line[from..]).map(|at| from + at) {
            if opener_end(line, start, opener, terminator)
                .is_some_and(|at| middle_finder.find(&line[at..]).is_some())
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
            [lead] => memchr::memchr(*lead, bytes).is_some(),
            [first, second] => memchr::memchr2(*first, *second, bytes).is_some(),
            [first, second, third] => memchr::memchr3(*first, *second, *third, bytes).is_some(),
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
            memchr::memchr(delimiter, &bytes[from..]).map_or(bytes.len(), |at| from + at)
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
        let Some(close_offset) = memchr::memchr(delimiter, &bytes[body + width..]) else {
            break;
        };
        let close = body + width + close_offset;
        count += 1;
        from = close + 1;
    }
    count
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

#[inline(always)]
fn quoted_token_end(
    bytes: &[u8],
    mut at: usize,
    delimiter: u8,
    escape: u8,
    escaped_forbidden: u8,
) -> Option<usize> {
    loop {
        let offset = memchr::memchr2(delimiter, escape, bytes.get(at..)?)?;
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
fn find_fixed_prefix(
    bytes: &[u8],
    from: usize,
    prefix: &'static [u8],
    finder: &crate::OnceLock<Substring>,
) -> Option<usize> {
    if let Some(offset) = prefix.iter().rposition(|byte| *byte >= 0xc0) {
        let probe = prefix[offset];
        let mut probe_from = from.checked_add(offset)?;
        loop {
            let found = probe_from + memchr::memchr(probe, bytes.get(probe_from..)?)?;
            let start = found - offset;
            if bytes[start..].starts_with(prefix) {
                return Some(start);
            }
            probe_from = found + 1;
        }
    }
    match prefix {
        [byte] => memchr::memchr(*byte, bytes.get(from..)?).map(|offset| from + offset),
        _ => {
            let finder = finder.get_or_init(|| Substring::new(prefix));
            if prefix.len() < 8
                && prefix.len() >= 4
                && let Some((offset, probe)) = prefix
                    .iter()
                    .copied()
                    .enumerate()
                    .min_by_key(|(_, byte)| substring_probe_frequency(*byte))
            {
                finder.find_with_byte_probe(bytes, from, probe, offset)
            } else {
                finder.find_with_probe(bytes, from)
            }
        }
    }
}

#[inline]
fn fixed_literal_present(bytes: &[u8], from: usize, literal: &[u8]) -> bool {
    match literal {
        [byte] => memchr::memchr(*byte, bytes.get(from..).unwrap_or_default()).is_some(),
        _ => bytes
            .get(from..)
            .is_some_and(|tail| memchr::memmem::find(tail, literal).is_some()),
    }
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
    let Some(mut start) = find_fixed_prefix(bytes, 0, prefix, finder) else {
        return 0;
    };
    if let Some(required) = pieces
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
                        .is_some_and(|tail| tail.starts_with(literal))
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
    fn sequence_end(bytes: &[u8], at: usize, pieces: &[FixedFieldPiece]) -> Option<usize> {
        let Some((piece, rest)) = pieces.split_first() else {
            return Some(at);
        };
        match piece {
            FixedFieldPiece::Literal(literal) => bytes
                .get(at..)
                .is_some_and(|tail| tail.starts_with(literal))
                .then(|| at + literal.len())
                .and_then(|end| sequence_end(bytes, end, rest)),
            FixedFieldPiece::Run {
                ascii_mask,
                ascii_only,
                min,
                max,
                predicate,
            } => {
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
                loop {
                    if let Some(matched_end) = sequence_end(bytes, end, rest) {
                        return Some(matched_end);
                    }
                    if count == *min {
                        return None;
                    }
                    end -= 1;
                    while end > at && bytes[end] & 0xc0 == 0x80 {
                        end -= 1;
                    }
                    count -= 1;
                }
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
                        [first] => memchr::memchr(*first, tail),
                        [first, second] => memchr::memchr2(*first, *second, tail),
                        [first, second, third] => memchr::memchr3(*first, *second, *third, tail),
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
                    && bytes.get(at - prefix.len()..at) == Some(prefix)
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
                && bytes.get(at - prefix.len()..at) == Some(prefix)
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

    let Some(mut start) = find_fixed_prefix(bytes, 0, prefix, finder) else {
        return 0;
    };
    if let Some(required) = pieces
        .iter()
        .filter_map(|piece| match piece {
            FixedFieldPiece::Literal(literal) => Some(*literal),
            FixedFieldPiece::Run { .. } => None,
        })
        .max_by_key(|literal| literal.len())
        && !fixed_literal_present(bytes, start + prefix.len(), required)
    {
        return 0;
    }
    let mut count = 0usize;
    let mut from: usize;
    // A mandatory small ASCII field is necessary even when the neighboring
    // greedy fields overlap. Reject its absence before exploring those splits.
    if let Some(mut mask) = pieces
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
            [first] => memchr::memchr(*first, tail),
            [first, second] => memchr::memchr2(*first, *second, tail),
            [first, second, third] => memchr::memchr3(*first, *second, *third, tail),
            _ => None,
        };
        if found.is_none() {
            return 0;
        }
    }
    let mut failed_candidates = 0usize;
    let mut first_failure = 0usize;
    loop {
        if let Some(end) = sequence_end(bytes, start + prefix.len(), pieces) {
            count += 1;
            from = end;
            failed_candidates = 0;
        } else {
            if failed_candidates == 0 {
                first_failure = start;
            }
            failed_candidates += 1;
            if failed_candidates >= 8
                && start.saturating_sub(first_failure) <= prefix.len().saturating_mul(16)
                && matches!(
                    pieces.first(),
                    Some(FixedFieldPiece::Run { min, .. }) if *min > 0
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
            from = start + 1;
        }
        let Some(next) = find_fixed_prefix(bytes, from, prefix, finder) else {
            break;
        };
        start = next;
    }
    count
}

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
#[allow(clippy::too_many_arguments)]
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
                && bytes.get(begin - prefix.len()..begin) == Some(prefix)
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

/// Count boundary-prefixed decimal fields by scanning their fixed marker.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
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
        let tail_start = if tail_excluded <= u16::from(u8::MAX) {
            memchr::memrchr(tail_excluded as u8, &bytes[..candidate_end])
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
        let Some(relative) = memchr::memchr(marker, &bytes[from..search_end]) else {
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
            from = marker_at + 1;
        } else {
            from = marker_at + 1;
        }
    }
    count
}

/// Count boundary-prefixed decimal fields ending at a fixed byte marker.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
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
    while let Some(relative) = memchr::memchr(marker, &bytes[from..]) {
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
        if field_start > 0 && bytes[field_start - 1] == decimal_separator {
            if let Some(mut integer_start) = previous_digit(
                bytes,
                field_start - 1,
                digit_ascii_mask,
                digit_ascii_only,
                digit_predicate,
            ) {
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
        }
        if boundary(bytes, field_start) {
            count += 1;
        }
        from = marker_at + 1;
    }
    count
}

/// Count two greedy fields separated and terminated by fixed literals.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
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

#[inline(always)]
fn fixed_field_branch_end(bytes: &[u8], at: usize, pieces: &[FixedFieldPiece]) -> Option<usize> {
    let Some((piece, rest)) = pieces.split_first() else {
        return Some(at);
    };
    match piece {
        FixedFieldPiece::Literal(literal) => bytes
            .get(at..)
            .is_some_and(|tail| tail.starts_with(literal))
            .then(|| at + literal.len())
            .and_then(|end| fixed_field_branch_end(bytes, end, rest)),
        FixedFieldPiece::Run {
            ascii_mask,
            ascii_only,
            min,
            max,
            predicate,
        } => {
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
            if let Some(matched_end) = fixed_field_branch_end(bytes, end, rest) {
                return Some(matched_end);
            }
            if count == *min {
                return None;
            }
            // Shorter runs end at a consumed scalar, never this disjoint ASCII literal.
            if let Some(FixedFieldPiece::Literal(literal)) = rest.first()
                && literal
                    .first()
                    .is_some_and(|&byte| byte < 0x80 && (ascii_mask >> byte) & 1 == 0)
            {
                return None;
            }
            while count > *min {
                end -= 1;
                while end > at && bytes[end] & 0xc0 == 0x80 {
                    end -= 1;
                }
                count -= 1;
                if let Some(matched_end) = fixed_field_branch_end(bytes, end, rest) {
                    return Some(matched_end);
                }
            }
            None
        }
    }
}

#[inline(always)]
fn fixed_field_branch_start(bytes: &[u8], end: usize, pieces: &[FixedFieldPiece]) -> Option<usize> {
    let Some((piece, rest)) = pieces.split_last() else {
        return Some(end);
    };
    match piece {
        FixedFieldPiece::Literal(literal) => end
            .checked_sub(literal.len())
            .filter(|start| bytes.get(*start..end) == Some(*literal))
            .and_then(|start| fixed_field_branch_start(bytes, start, rest)),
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
            while count >= *min {
                if let Some(start) = fixed_field_branch_start(bytes, begin, rest) {
                    return Some(start);
                }
                if count == *min {
                    break;
                }
                begin += super::super::unicode::decode_char(bytes, begin).1;
                count -= 1;
            }
            None
        }
    }
}

/// Count ordered fixed-opener branches made from literals and deterministic
/// greedy character-class runs.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_fixed_field_sequences(
    bytes: &[u8],
    finder: &super::LiteralSet,
    branches: &[FixedFieldBranch],
) -> usize {
    let mut count = 0usize;
    let mut match_from = 0usize;
    let mut search_from = 0usize;
    while search_from < bytes.len() {
        let Some((start, _)) = finder.find(bytes, search_from) else {
            break;
        };
        let mut matched_end = None;
        for branch in branches {
            let Some(FixedFieldPiece::Literal(anchor)) = branch.pieces.get(branch.anchor_piece)
            else {
                continue;
            };
            if bytes[start..].starts_with(anchor)
                && let Some(match_start) =
                    fixed_field_branch_start(bytes, start, &branch.pieces[..branch.anchor_piece])
                && match_start >= match_from
                && let Some(end) = fixed_field_branch_end(bytes, match_start, branch.pieces)
            {
                matched_end = Some(end);
                break;
            }
        }
        if let Some(end) = matched_end {
            count += 1;
            match_from = end;
            search_from = end;
        } else {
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
pub fn count_fixed_opener_field_sequences(
    bytes: &[u8],
    opener: &'static [u8],
    branches: &[FixedFieldBranch],
    finder: &crate::OnceLock<Substring>,
) -> usize {
    let mut count = 0usize;
    let mut checked_required = false;
    let Some(mut start) = find_fixed_prefix(bytes, 0, opener, finder) else {
        return 0;
    };
    loop {
        let field_start = start + opener.len();
        let matched_end = branches.iter().find_map(|branch| {
            (branch.anchor_piece == 0)
                .then(|| fixed_field_branch_end(bytes, field_start, &branch.pieces[1..]))
                .flatten()
        });
        if let Some(end) = matched_end {
            count += 1;
            let Some(next) = find_fixed_prefix(bytes, end, opener, finder) else {
                break;
            };
            start = next;
        } else {
            if !checked_required {
                checked_required = true;
                if let Some(required) = fixed_field_required_byte(branches)
                    && memchr::memchr(required, &bytes[field_start..]).is_none()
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
#[allow(clippy::too_many_arguments)]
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
            [byte] => {
                memchr::memchr(*byte, &bytes[state.from()..]).map(|offset| state.from() + offset)
            }
            _ => find_fixed_prefix(bytes, state.from(), prefix, finder),
        };
        let Some(start) = start else {
            break;
        };
        if !bytes[start..].starts_with(prefix) {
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
    while let Some(relative) = memchr::memchr(opener, bytes.get(from..).unwrap_or(&[])) {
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
    while let Some(offset) = memchr::memchr(separator, &bytes[segment_start..]) {
        let first_separator = segment_start + offset;
        let candidate_floor = bytes[segment_start..first_separator]
            .iter()
            .rposition(|byte| *byte >= 0x80 || (masks[0] >> *byte) & 1 == 0)
            .map_or(segment_start, |invalid| segment_start + invalid + 1);
        let prefix_limit = first_separator.saturating_sub(minimums[0]);
        let prefix_at = (candidate_floor <= prefix_limit)
            .then(|| memchr::memmem::find(&bytes[candidate_floor..prefix_limit], prefix))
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
    while let Some(offset) = memchr::memmem::find(&bytes[from..], marker) {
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
        while let Some(relative) = memchr::memchr(separator, &bytes[from..]) {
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
        [first] => memchr::memchr(*first, bytes).is_some(),
        [first, second] => memchr::memchr2(*first, *second, bytes).is_some(),
        [first, second, third] => memchr::memchr3(*first, *second, *third, bytes).is_some(),
        _ => unreachable!("chunks contain at most three lead bytes"),
    }) {
        return 0;
    }
    let lead_mask = branches.iter().fold(0u128, |mask, branch| {
        mask | (1u128 << branch.prefix[0].to_ascii_lowercase())
    });
    let mut count = 0;
    let mut from = 0;
    let mut dense_candidates = false;
    while from < bytes.len() {
        let start = if dense_candidates {
            let mut candidate = from;
            while candidate < bytes.len()
                && (bytes[candidate] >= 128
                    || (lead_mask >> bytes[candidate].to_ascii_lowercase()) & 1 == 0)
            {
                candidate += 1;
            }
            candidate
        } else {
            finder
                .find(bytes, from)
                .map_or(bytes.len(), |(start, _)| start)
        };
        if start == bytes.len() {
            break;
        }
        dense_candidates = start - from < 64;
        let folded_lead = bytes[start].to_ascii_lowercase();
        let mut matched_end = None;
        for branch in branches {
            if branch.prefix[0].to_ascii_lowercase() != folded_lead {
                continue;
            }
            let after_prefix = start + branch.prefix.len();
            let Some(&next_byte) = bytes.get(after_prefix) else {
                continue;
            };
            if if branch.whitespace {
                !(next_byte as char).is_whitespace()
            } else {
                (branch.class_mask >> next_byte) & 1 == 0
            } {
                continue;
            }
            let Some(prefix) = bytes[start..].get(..branch.prefix.len()) else {
                continue;
            };
            if !prefix.eq_ignore_ascii_case(branch.prefix) {
                continue;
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
                    continue;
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
            if at - tail_start >= branch.min {
                matched_end = Some(at);
                break;
            }
        }
        if let Some(end) = matched_end {
            count += 1;
            from = end;
        } else {
            from = start + 1;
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
    while let Some(relative) = memchr::memchr2(opener_a, opener_b, &bytes[from..]) {
        let start = from + relative;
        if start + 1 >= bytes.len() {
            break;
        }
        let (next, _) = crate::helpers::decode_char(bytes, start + 1);
        let next = if next == 'ſ' {
            b's'
        } else if next == 'K' {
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

#[inline(never)]
fn contains_byte_parallel(bytes: &[u8], needle: u8) -> bool {
    memchr::memchr(needle, bytes).is_some()
}

fn folded_ascii_prefix_end(bytes: &[u8], start: usize, prefix: &[u8]) -> Option<usize> {
    let mut at = start;
    for &expected in prefix {
        if at >= bytes.len() {
            return None;
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        let folded = if character == 'ſ' {
            b's'
        } else if character == 'K' {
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
    while let Some(keyword_start) = keyword_finder.find(bytes, from) {
        if keyword_start == from || !(bytes[keyword_start - 1] as char).is_whitespace() {
            from = keyword_start + 1;
            continue;
        }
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

/// Count finite keyword phrases separated by Unicode whitespace.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_finite_keyword_phrases<F, S>(
    bytes: &[u8],
    finder: Option<&super::LiteralSet>,
    first: &[&[u8]],
    first_bytes: &[u8],
    optional: &[&[u8]],
    middle: &[&[u8]],
    final_literal: &[u8],
    final_class_mask: u128,
    boundary: F,
    whitespace: S,
) -> usize
where
    F: Fn(&[u8], usize) -> bool,
    S: Fn(char) -> bool,
{
    fn literal_end(bytes: &[u8], at: usize, literals: &[&[u8]]) -> Option<usize> {
        literals
            .iter()
            .find_map(|literal| {
                bytes
                    .get(at..at + literal.len())
                    .filter(|value| *value == *literal)
            })
            .map(|literal| at + literal.len())
    }

    fn whitespace_end<S>(bytes: &[u8], mut at: usize, whitespace: &S) -> Option<usize>
    where
        S: Fn(char) -> bool,
    {
        let start = at;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !whitespace(character) {
                break;
            }
            at += width;
        }
        (at > start).then_some(at)
    }

    let mut state = super::super::count_kernel::ForwardCount::new();
    loop {
        let candidate = if first_bytes.is_empty() {
            finder.and_then(|finder| finder.find(bytes, state.from()))
        } else {
            let start = scan_to(bytes, state.from(), first_bytes);
            (start < bytes.len()).then(|| {
                first
                    .iter()
                    .find_map(|literal| {
                        bytes
                            .get(start..start + literal.len())
                            .filter(|value| *value == *literal)
                            .map(|_| (start, start + literal.len()))
                    })
                    .unwrap_or((start, start))
            })
        };
        let Some((start, first_end)) = candidate else {
            break;
        };
        if first_end == start {
            state.reject_byte(start);
            continue;
        }
        if !boundary(bytes, start) {
            state.reject_byte(start);
            continue;
        }
        let Some(mut at) = whitespace_end(bytes, first_end, &whitespace) else {
            state.reject_byte(start);
            continue;
        };
        if !optional.is_empty()
            && let Some(optional_end) = literal_end(bytes, at, optional)
            && let Some(after_optional) = whitespace_end(bytes, optional_end, &whitespace)
        {
            at = after_optional;
        }
        if !middle.is_empty() {
            let Some(middle_end) = literal_end(bytes, at, middle) else {
                state.reject_byte(start);
                continue;
            };
            let Some(after_middle) = whitespace_end(bytes, middle_end, &whitespace) else {
                state.reject_byte(start);
                continue;
            };
            at = after_middle;
        }
        let end = if !final_literal.is_empty() {
            let Some(end) = bytes
                .get(at..at + final_literal.len())
                .filter(|value| *value == final_literal)
                .map(|_| at + final_literal.len())
            else {
                state.reject_byte(start);
                continue;
            };
            end
        } else {
            if at >= bytes.len() {
                state.reject_byte(start);
                continue;
            }
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !character.is_ascii() || (final_class_mask >> (character as u32)) & 1 == 0 {
                state.reject_byte(start);
                continue;
            }
            at + width
        };
        state.accept_nonempty(start, end);
    }
    state.finish()
}

/// One deterministic field in a branch-specific keyword phrase.
#[doc(hidden)]
#[derive(Debug)]
pub enum KeywordPhrasePiece<'a> {
    /// Ordered finite literal alternatives.
    Literals {
        /// Alternatives in branch priority order.
        values: &'a [&'a [u8]],
        /// Whether Unicode simple folding applies.
        case_insensitive: bool,
    },
    /// A Unicode whitespace run.
    Whitespace { min: usize },
    /// A Unicode character-class run.
    ClassRun { min: usize, max: usize },
}

/// Stable candidate stream for branch-specific keyword phrases.
#[doc(hidden)]
#[derive(Debug)]
pub enum KeywordPhraseCandidateSet {
    /// Fixed first-byte SIMD candidates with ordered exact verification.
    Fixed {
        scanner: crate::helpers::RangeScanner,
        literals: Vec<Box<str>>,
        case_insensitive: bool,
    },
    /// Exact literal candidates.
    Literal(super::LiteralSet),
    /// ASCII-folded SIMD candidates, verified by the phrase parser.
    CiTeddy(super::super::simd::CiTeddy),
    /// Adaptive rare-probe and ci-Teddy candidates.
    AdaptiveTeddy(super::CiFoldedLiteralSet),
    /// Unicode-simple-fold candidates.
    Folded(super::CiFoldedLiteralSet),
    /// Exact UTF-8 literals sharing a small set of lead bytes.
    Utf8Literals {
        leads: Vec<u8>,
        seconds: Vec<u8>,
        literals: Vec<Box<[u8]>>,
    },
}

impl KeywordPhraseCandidateSet {
    /// Build a deterministic first-byte candidate stream.
    #[doc(hidden)]
    #[must_use]
    pub fn new_fixed(literals: &[&str], case_insensitive: bool) -> Self {
        if !case_insensitive {
            return Self::Literal(super::LiteralSet::new(literals, false));
        }
        let mut leads = Vec::new();
        let mut include_high = false;
        for literal in literals {
            let Some(first) = literal.chars().next() else {
                continue;
            };
            if case_insensitive {
                for variant in super::prefilter::case_variants(first) {
                    if variant.is_ascii() {
                        leads.push(variant as u8);
                    } else {
                        include_high = true;
                    }
                }
            } else {
                leads.push(literal.as_bytes()[0]);
            }
        }
        leads.sort_unstable();
        leads.dedup();
        let ranges = leads.iter().map(|byte| (*byte, *byte)).collect::<Vec<_>>();
        Self::Fixed {
            scanner: crate::helpers::RangeScanner::new(&ranges, include_high),
            literals: literals.iter().map(|literal| Box::from(*literal)).collect(),
            case_insensitive,
        }
    }

    /// Build an adaptive case-insensitive candidate prefilter.
    #[doc(hidden)]
    #[must_use]
    pub fn new_adaptive_teddy(literals: &[&str]) -> Self {
        Self::AdaptiveTeddy(super::CiFoldedLiteralSet::new(literals, true))
    }

    /// Build an exact UTF-8 candidate stream.
    #[doc(hidden)]
    #[must_use]
    pub fn new_utf8(literals: &[&[u8]]) -> Self {
        let mut first = literals
            .iter()
            .filter_map(|literal| literal.first().copied())
            .collect::<Vec<_>>();
        first.sort_unstable();
        first.dedup();
        let mut second = literals
            .iter()
            .filter_map(|literal| literal.get(1).copied())
            .collect::<Vec<_>>();
        second.sort_unstable();
        second.dedup();
        Self::Utf8Literals {
            leads: first,
            seconds: second,
            literals: literals
                .iter()
                .map(|literal| literal.to_vec().into_boxed_slice())
                .collect(),
        }
    }

    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        match self {
            Self::Fixed {
                scanner,
                literals,
                case_insensitive,
            } => {
                let mut at = from;
                while let Some(start) = scanner.find(bytes, at) {
                    for (pattern, literal) in literals.iter().enumerate() {
                        let end = start + literal.len();
                        if end <= bytes.len()
                            && ((!case_insensitive && bytes[start..end] == *literal.as_bytes())
                                || (*case_insensitive
                                    && bytes[start..end].eq_ignore_ascii_case(literal.as_bytes())))
                        {
                            return Some((start, end, pattern));
                        }
                        if *case_insensitive {
                            let mut end = start;
                            let mut matched = true;
                            for expected in literal.chars() {
                                if end >= bytes.len() {
                                    matched = false;
                                    break;
                                }
                                let (actual, width) = crate::helpers::decode_char(bytes, end);
                                if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                                    matched = false;
                                    break;
                                }
                                end += width;
                            }
                            if matched {
                                return Some((start, end, pattern));
                            }
                        }
                    }
                    at = start + crate::helpers::decode_char(bytes, start).1;
                }
                None
            }
            Self::Literal(set) => set.find_pattern(bytes, from),
            Self::CiTeddy(set) => set.find_pattern(bytes, from),
            Self::AdaptiveTeddy(probes) => probes.find_pattern_for_count(bytes, from),
            Self::Folded(set) => set.find_pattern_for_count(bytes, from),
            Self::Utf8Literals {
                leads,
                seconds,
                literals,
            } => {
                let mut at = from;
                loop {
                    let relative = match leads.as_slice() {
                        [first] => memchr::memchr(*first, bytes.get(at..)?),
                        [first, second] => memchr::memchr2(*first, *second, bytes.get(at..)?),
                        [first, second, third] => {
                            memchr::memchr3(*first, *second, *third, bytes.get(at..)?)
                        }
                        _ => bytes
                            .get(at..)?
                            .iter()
                            .position(|byte| leads.contains(byte)),
                    }?;
                    let start = at + relative;
                    if !bytes
                        .get(start + 1)
                        .is_some_and(|byte| seconds.contains(byte))
                    {
                        at = start + 1;
                        continue;
                    }
                    if let Some((pattern, literal)) = literals
                        .iter()
                        .enumerate()
                        .find(|(_, literal)| bytes[start..].starts_with(literal))
                    {
                        return Some((start, start + literal.len(), pattern));
                    }
                    at = start + 1;
                }
            }
        }
    }
}

/// One ordered branch in a deterministic keyword phrase.
#[doc(hidden)]
#[derive(Debug)]
pub struct KeywordPhraseBranch<'a> {
    /// Fields in matching order.
    pub pieces: &'a [KeywordPhrasePiece<'a>],
    /// Candidate-set indexes that can select this branch.
    pub first_patterns: &'a [usize],
}

/// Count branch-specific keyword phrases from compact first-keyword candidates.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_keyword_phrase_sequences(
    bytes: &[u8],
    candidates: &KeywordPhraseCandidateSet,
    branches: &[KeywordPhraseBranch<'_>],
    whitespace: fn(char) -> bool,
    class: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    fn literal_end(
        bytes: &[u8],
        at: usize,
        literal: &[u8],
        case_insensitive: bool,
    ) -> Option<usize> {
        if !case_insensitive {
            return bytes
                .get(at..at + literal.len())
                .is_some_and(|value| value == literal)
                .then_some(at + literal.len());
        }
        let fixed_end = at.saturating_add(literal.len());
        if fixed_end <= bytes.len() && bytes[at..fixed_end].eq_ignore_ascii_case(literal) {
            return Some(fixed_end);
        }
        let mut end = at;
        for &expected in literal {
            if end >= bytes.len() {
                return None;
            }
            let (found, width) = crate::helpers::decode_char(bytes, end);
            if !crate::helpers::backref::eq_ignore_case(found, expected as char) {
                return None;
            }
            end += width;
        }
        Some(end)
    }

    let mut count = 0usize;
    let mut from = 0usize;
    while let Some((start, candidate_end, candidate_pattern)) = candidates.find(bytes, from) {
        if !start_boundary(bytes, start) {
            let mut next = start + crate::helpers::decode_char(bytes, start).1;
            while next < bytes.len() && !start_boundary(bytes, next) {
                next += crate::helpers::decode_char(bytes, next).1;
            }
            from = next;
            continue;
        }
        let mut matched_end = None;
        'branches: for branch in branches {
            if candidate_pattern != usize::MAX
                && !branch.first_patterns.contains(&candidate_pattern)
            {
                continue;
            }
            let mut at = start;
            for (piece_index, piece) in branch.pieces.iter().enumerate() {
                match piece {
                    KeywordPhrasePiece::Literals {
                        values: literals,
                        case_insensitive,
                    } => {
                        if piece_index == 0 && candidate_pattern != usize::MAX {
                            if *case_insensitive {
                                at = candidate_end;
                                continue;
                            }
                            let Some(end) = literals
                                .iter()
                                .find_map(|literal| literal_end(bytes, at, literal, false))
                            else {
                                continue 'branches;
                            };
                            if end != candidate_end {
                                continue 'branches;
                            }
                            at = end;
                            continue;
                        }
                        let Some(end) = literals
                            .iter()
                            .find_map(|literal| literal_end(bytes, at, literal, *case_insensitive))
                        else {
                            continue 'branches;
                        };
                        at = end;
                    }
                    KeywordPhrasePiece::Whitespace { min } => {
                        let mut consumed = 0usize;
                        while at < bytes.len() {
                            let (character, width) = crate::helpers::decode_char(bytes, at);
                            if !whitespace(character) {
                                break;
                            }
                            at += width;
                            consumed += 1;
                        }
                        if consumed < *min {
                            continue 'branches;
                        }
                    }
                    KeywordPhrasePiece::ClassRun { min, max } => {
                        let mut consumed = 0usize;
                        while consumed < *max && at < bytes.len() {
                            let (character, width) = crate::helpers::decode_char(bytes, at);
                            if !class(character) {
                                break;
                            }
                            at += width;
                            consumed += 1;
                        }
                        if consumed < *min {
                            continue 'branches;
                        }
                    }
                }
            }
            if end_boundary(bytes, at) {
                matched_end = Some(at);
                break;
            }
        }
        if let Some(end) = matched_end {
            count += 1;
            from = end;
        } else {
            from = start + crate::helpers::decode_char(bytes, start).1;
        }
    }
    count
}

/// One exact phrase with an optional greedy Unicode-whitespace tail.
#[doc(hidden)]
#[derive(Debug)]
pub struct DeterministicPhraseBranch {
    /// Exact phrase bytes.
    pub literal: &'static [u8],
    /// Minimum trailing whitespace scalars.
    pub whitespace_min: usize,
    /// Whether trailing whitespace is consumed greedily without a maximum.
    pub whitespace_unbounded: bool,
}

/// Fixed candidate stream and ordered branches for deterministic phrases.
#[doc(hidden)]
#[derive(Debug)]
pub struct DeterministicPhraseSet<const N: usize> {
    scanner: crate::helpers::FixedByteSetScanner<N>,
    opener_index: [u8; 128],
    group_starts: [usize; N],
    group_lens: [usize; N],
    common_lens: [usize; N],
    candidate_offset: usize,
    common_finders: Option<Vec<Substring>>,
    branches: Vec<DeterministicPhraseBranch>,
}

impl<const N: usize> DeterministicPhraseSet<N> {
    /// Build a deterministic phrase set grouped by opener byte.
    #[must_use]
    pub fn new(openers: [u8; N], branches: &[DeterministicPhraseBranch]) -> Self {
        let mut grouped = Vec::with_capacity(branches.len());
        let mut opener_index = [u8::MAX; 128];
        let mut group_starts = [0usize; N];
        let mut group_lens = [0usize; N];
        let mut common_lens = [0usize; N];
        for (index, &opener) in openers.iter().enumerate() {
            group_starts[index] = grouped.len();
            grouped.extend(
                branches
                    .iter()
                    .filter(|branch| branch.literal[0] == opener)
                    .map(|branch| DeterministicPhraseBranch {
                        literal: branch.literal,
                        whitespace_min: branch.whitespace_min,
                        whitespace_unbounded: branch.whitespace_unbounded,
                    }),
            );
            group_lens[index] = grouped.len() - group_starts[index];
            let group = &grouped[group_starts[index]..];
            common_lens[index] = (1..=group
                .iter()
                .map(|branch| branch.literal.len())
                .min()
                .unwrap())
                .take_while(|&length| {
                    group
                        .iter()
                        .all(|branch| branch.literal[..length] == group[0].literal[..length])
                })
                .last()
                .unwrap_or(1);
        }
        let candidate_offset = (0..common_lens.iter().copied().min().unwrap_or(1))
            .rev()
            .find(|&offset| {
                let mut seen = [false; 128];
                (0..N).all(|index| {
                    let byte = grouped[group_starts[index]].literal[offset];
                    byte.is_ascii()
                        && !byte.is_ascii_whitespace()
                        && !core::mem::replace(&mut seen[byte as usize], true)
                })
            })
            .unwrap_or(0);
        let candidate_bytes =
            core::array::from_fn(|index| grouped[group_starts[index]].literal[candidate_offset]);
        let required_seconds = core::array::from_fn(|index| {
            let common_len = common_lens[index];
            if candidate_offset + 1 < common_len {
                grouped[group_starts[index]].literal[candidate_offset + 1]
            } else {
                0
            }
        });
        for (index, &candidate) in candidate_bytes.iter().enumerate() {
            opener_index[candidate as usize] = index as u8;
        }
        let common_finders = (common_lens.iter().copied().min().unwrap_or(0) >= 6).then(|| {
            (0..N)
                .map(|index| {
                    let literal = grouped[group_starts[index]].literal;
                    Substring::new(&literal[..common_lens[index]])
                })
                .collect()
        });
        Self {
            scanner: crate::helpers::FixedByteSetScanner::new_with_required_seconds(
                candidate_bytes,
                required_seconds,
            ),
            opener_index,
            group_starts,
            group_lens,
            common_lens,
            candidate_offset,
            common_finders,
            branches: grouped,
        }
    }
}

/// Count exact deterministic phrases from one fixed candidate stream.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_deterministic_phrases<const N: usize>(
    bytes: &[u8],
    set: &DeterministicPhraseSet<N>,
    whitespace: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    if let Some(finders) = &set.common_finders {
        let mut next: [Option<usize>; N] =
            core::array::from_fn(|index| finders[index].find(bytes, 0));
        loop {
            let Some((opener_index, start)) = next
                .iter()
                .enumerate()
                .filter_map(|(index, &start)| start.map(|start| (index, start)))
                .min_by_key(|&(index, start)| (start, index))
            else {
                break;
            };
            if let Some(end) = deterministic_phrase_end(
                bytes,
                set,
                opener_index,
                start,
                whitespace,
                start_boundary,
                end_boundary,
            ) {
                count += 1;
                for index in 0..N {
                    // Future hits remain valid, and exhausted streams stay exhausted.
                    if next[index].is_some_and(|candidate| candidate < end) {
                        next[index] = finders[index].find(bytes, end);
                    }
                }
            } else {
                next[opener_index] = finders[opener_index].find(bytes, start + 1);
            }
        }
        return count;
    }
    let mut candidates = set.scanner.matches(bytes);
    while let Some(candidate) = candidates.next() {
        let Some(start) = candidate.checked_sub(set.candidate_offset) else {
            continue;
        };
        let opener_index = set.opener_index[bytes[candidate] as usize] as usize;
        if let Some(end) = deterministic_phrase_end(
            bytes,
            set,
            opener_index,
            start,
            whitespace,
            start_boundary,
            end_boundary,
        ) {
            count += 1;
            candidates.advance_to(end.saturating_add(set.candidate_offset).min(bytes.len()));
        }
    }
    count
}

#[inline(always)]
fn deterministic_phrase_end<const N: usize>(
    bytes: &[u8],
    set: &DeterministicPhraseSet<N>,
    opener_index: usize,
    start: usize,
    whitespace: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> Option<usize> {
    if !start_boundary(bytes, start) {
        return None;
    }
    let first = set.group_starts[opener_index];
    let group = &set.branches[first..first + set.group_lens[opener_index]];
    let common_len = set.common_lens[opener_index];
    if !bytes[start..].starts_with(&group[0].literal[..common_len]) {
        return None;
    }
    group.iter().find_map(|branch| {
        if !bytes[start + common_len..].starts_with(&branch.literal[common_len..]) {
            return None;
        }
        let mut end = start + branch.literal.len();
        let mut consumed = 0;
        if branch.whitespace_unbounded {
            while end < bytes.len() {
                let (character, width) = crate::helpers::decode_char(bytes, end);
                if !whitespace(character) {
                    break;
                }
                end += width;
                consumed += 1;
            }
        }
        (consumed >= branch.whitespace_min && end_boundary(bytes, end)).then_some(end)
    })
}

/// Fixed suffix and ordered finite prefixes separated by Unicode whitespace.
#[doc(hidden)]
#[derive(Debug)]
pub struct SharedSuffixPhraseSet {
    prefixes: Vec<Box<[u8]>>,
    suffix: Box<[u8]>,
    finder: Substring,
    whitespace_min: usize,
}

impl SharedSuffixPhraseSet {
    /// Build a shared-suffix phrase parser.
    #[must_use]
    pub fn new(prefixes: &[&[u8]], suffix: &'static [u8], whitespace_min: usize) -> Self {
        Self {
            prefixes: prefixes
                .iter()
                .map(|prefix| prefix.to_vec().into_boxed_slice())
                .collect(),
            suffix: suffix.into(),
            finder: Substring::new(suffix),
            whitespace_min,
        }
    }
}

/// Count shared-suffix phrases by scanning the suffix once and parsing backward.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_shared_suffix_phrases(
    bytes: &[u8],
    set: &SharedSuffixPhraseSet,
    whitespace: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    while let Some(suffix_start) = set.finder.find(bytes, from) {
        let end = suffix_start + set.suffix.len();
        if !end_boundary(bytes, end) {
            from = suffix_start + 1;
            continue;
        }
        let mut prefix_end = suffix_start;
        let mut spaces = 0;
        while prefix_end > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, prefix_end);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !whitespace(character) {
                break;
            }
            prefix_end = previous;
            spaces += 1;
        }
        if spaces < set.whitespace_min {
            from = suffix_start + 1;
            continue;
        }
        let matched_start = set
            .prefixes
            .iter()
            .filter_map(|prefix| {
                let start = prefix_end.checked_sub(prefix.len())?;
                (bytes[start..prefix_end] == **prefix && start_boundary(bytes, start))
                    .then_some(start)
            })
            .min();
        if matched_start.is_some() {
            count += 1;
            from = end;
        } else {
            from = suffix_start + 1;
        }
    }
    count
}

/// A keyword, whitespace, optional fixed marker, and greedy class field.
#[doc(hidden)]
#[derive(Debug)]
pub struct KeywordClassRecordSet {
    keywords: Vec<Box<str>>,
    case_insensitive: bool,
    whitespace_min: usize,
    middle: Box<[u8]>,
    middle_finder: Option<Substring>,
    class_scanner: crate::helpers::RangeScanner,
    keyword_finder: Option<crate::helpers::CiFoldedLiteralSet>,
    class_ascii_mask: u128,
}

impl KeywordClassRecordSet {
    /// Build a deterministic keyword/class record scanner.
    #[must_use]
    pub fn new(
        keywords: &[&str],
        case_insensitive: bool,
        whitespace_min: usize,
        middle: &'static [u8],
        ascii_mask: u128,
        include_high: bool,
    ) -> Self {
        let mut ranges: Vec<(u8, u8)> = Vec::new();
        let mut byte = 0u8;
        while byte < 128 {
            if (ascii_mask >> byte) & 1 == 0 {
                byte += 1;
                continue;
            }
            let start = byte;
            while byte < 127 && (ascii_mask >> (byte + 1)) & 1 != 0 {
                byte += 1;
            }
            ranges.push((start, byte));
            byte += 1;
        }
        Self {
            keywords: keywords.iter().map(|keyword| Box::from(*keyword)).collect(),
            case_insensitive,
            whitespace_min,
            middle: middle.into(),
            middle_finder: (!middle.is_empty()).then(|| Substring::new(middle)),
            class_scanner: crate::helpers::RangeScanner::new(&ranges, include_high),
            keyword_finder: (middle.is_empty() && case_insensitive)
                .then(|| crate::helpers::CiFoldedLiteralSet::new(keywords, false)),
            class_ascii_mask: ascii_mask,
        }
    }

    fn keyword_start(&self, bytes: &[u8], end: usize) -> Option<usize> {
        self.keywords.iter().find_map(|keyword| {
            if let Some(start) = end.checked_sub(keyword.len()) {
                let exact = &bytes[start..end];
                if (!self.case_insensitive && exact == keyword.as_bytes())
                    || (self.case_insensitive && exact.eq_ignore_ascii_case(keyword.as_bytes()))
                {
                    return Some(start);
                }
                if exact.is_ascii() {
                    return None;
                }
            }
            if !self.case_insensitive {
                return None;
            }
            let mut at = end;
            for expected in keyword.chars().rev() {
                if at == 0 {
                    return None;
                }
                let previous = crate::helpers::prev_char_boundary(bytes, at);
                let (actual, _) = crate::helpers::decode_char(bytes, previous);
                if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                    return None;
                }
                at = previous;
            }
            Some(at)
        })
    }

    fn keyword_end(&self, bytes: &[u8], start: usize, keyword: &str) -> Option<usize> {
        let fixed_end = start.checked_add(keyword.len())?;
        if let Some(exact) = bytes.get(start..fixed_end) {
            if (!self.case_insensitive && exact == keyword.as_bytes())
                || (self.case_insensitive && exact.eq_ignore_ascii_case(keyword.as_bytes()))
            {
                return Some(fixed_end);
            }
            if exact.is_ascii() {
                return None;
            }
        }
        if !self.case_insensitive {
            return None;
        }
        let mut at = start;
        for expected in keyword.chars() {
            let (actual, width) = crate::helpers::decode_char(bytes, at);
            if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                return None;
            }
            at += width;
        }
        Some(at)
    }
}

/// Count deterministic keyword/class records.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn count_keyword_class_records(
    bytes: &[u8],
    set: &KeywordClassRecordSet,
    whitespace: fn(char) -> bool,
    class: fn(char) -> bool,
    start_boundary: fn(&[u8], usize) -> bool,
    end_boundary: fn(&[u8], usize) -> bool,
) -> usize {
    let mut count = 0;
    let mut from = 0;
    if let Some(finder) = &set.keyword_finder
        && (!bytes.is_ascii()
            || bytes[..bytes.len().min(256)]
                .iter()
                .filter(|&&byte| byte < 128 && (set.class_ascii_mask >> byte) & 1 != 0)
                .take(17)
                .count()
                == 17)
    {
        while let Some((start, _)) = finder.find_for_count(bytes, from) {
            let matched_end = set.keywords.iter().find_map(|keyword| {
                let keyword_end = set.keyword_end(bytes, start, keyword)?;
                let mut field_start = keyword_end;
                let mut spaces = 0;
                while field_start < bytes.len() {
                    let (character, width) = crate::helpers::decode_char(bytes, field_start);
                    if !whitespace(character) {
                        break;
                    }
                    field_start += width;
                    spaces += 1;
                }
                if spaces < set.whitespace_min {
                    return None;
                }
                let mut end = field_start;
                while end < bytes.len() {
                    let (character, width) = crate::helpers::decode_char(bytes, end);
                    if !class(character) {
                        break;
                    }
                    end += width;
                }
                (end != field_start && start_boundary(bytes, start) && end_boundary(bytes, end))
                    .then_some(end)
            });
            if let Some(end) = matched_end {
                count += 1;
                from = end;
            } else {
                from = start + 1;
            }
        }
        return count;
    }
    loop {
        let (field_start, marker_start) = if let Some(finder) = &set.middle_finder {
            let Some(marker_start) = finder.find(bytes, from) else {
                break;
            };
            (marker_start + set.middle.len(), marker_start)
        } else {
            let Some(field_start) = set.class_scanner.find(bytes, from) else {
                break;
            };
            (field_start, field_start)
        };
        let mut end = field_start;
        let mut fields = 0;
        while end < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, end);
            if !class(character) {
                break;
            }
            end += width;
            fields += 1;
        }
        if fields == 0 {
            from = marker_start + 1;
            continue;
        }
        let mut keyword_end = marker_start;
        let mut spaces = 0;
        while keyword_end > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, keyword_end);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !whitespace(character) {
                break;
            }
            keyword_end = previous;
            spaces += 1;
        }
        let Some(start) = (spaces >= set.whitespace_min)
            .then(|| set.keyword_start(bytes, keyword_end))
            .flatten()
        else {
            from = if set.middle.is_empty() {
                end
            } else {
                marker_start + 1
            };
            continue;
        };
        if start_boundary(bytes, start) && end_boundary(bytes, end) {
            count += 1;
            from = end;
        } else {
            from = marker_start + 1;
        }
    }
    count
}

/// One fixed-literal record parsed backward from its final literal.
#[doc(hidden)]
#[derive(Debug)]
pub struct ReverseLiteralRecord {
    literals: Vec<Box<[u8]>>,
    whitespace_mins: Vec<usize>,
    terminal: Substring,
}

impl ReverseLiteralRecord {
    /// Build a reverse record from ordered literals and intervening whitespace minima.
    #[must_use]
    pub fn new(literals: &'static [&'static [u8]], whitespace_mins: &[usize]) -> Self {
        assert!(!literals.is_empty() && whitespace_mins.len() + 1 == literals.len());
        Self {
            literals: literals.iter().map(|literal| Box::from(*literal)).collect(),
            whitespace_mins: whitespace_mins.to_vec(),
            terminal: Substring::new(literals[literals.len() - 1]),
        }
    }
}

/// Count fixed-literal records by scanning their terminal literals and parsing backward.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_reverse_literal_records(
    bytes: &[u8],
    records: &[ReverseLiteralRecord],
    whitespace: fn(char) -> bool,
) -> usize {
    fn next(
        bytes: &[u8],
        record: &ReverseLiteralRecord,
        mut from: usize,
        whitespace: fn(char) -> bool,
    ) -> Option<(usize, usize)> {
        while let Some(anchor) = record.terminal.find(bytes, from) {
            let end = anchor + record.literals.last()?.len();
            let mut position = anchor;
            let mut valid = true;
            for index in (0..record.literals.len() - 1).rev() {
                let mut spaces = 0;
                while position > 0 {
                    let previous = crate::helpers::prev_char_boundary(bytes, position);
                    let (character, _) = crate::helpers::decode_char(bytes, previous);
                    if !whitespace(character) {
                        break;
                    }
                    position = previous;
                    spaces += 1;
                }
                let literal = &record.literals[index];
                if spaces < record.whitespace_mins[index]
                    || position < literal.len()
                    || bytes[position - literal.len()..position] != **literal
                {
                    valid = false;
                    break;
                }
                position -= literal.len();
            }
            if valid {
                return Some((position, end));
            }
            from = anchor + 1;
        }
        None
    }

    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let Some((_, end, _)) = records
            .iter()
            .enumerate()
            .filter_map(|(priority, record)| {
                next(bytes, record, from, whitespace).map(|(start, end)| (start, end, priority))
            })
            .min_by_key(|&(start, _, priority)| (start, priority))
        else {
            break;
        };
        count += 1;
        from = end;
    }
    count
}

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
    while let Some(offset) = memchr::memchr(opener, &bytes[from..]) {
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
        let Some(offset) = memchr::memchr(closer, &bytes[body_start..]) else {
            break;
        };
        count += 1;
        from = body_start + offset + 1;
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
    if memchr::memchr(repeated, bytes).is_none() {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let start = if bytes[from] == b'\n' {
            from
        } else {
            let Some(relative) = memchr::memchr(b'\n', &bytes[from..]) else {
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
        .is_some_and(|first| memchr::memchr(*first, bytes).is_none())
    {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    while from < bytes.len() {
        let start = if from == 0 || bytes[from - 1] == terminator {
            from
        } else {
            let Some(relative) = memchr::memchr(terminator, &bytes[from..]) else {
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
        if !bytes
            .get(start..at)
            .is_some_and(|candidate| candidate == prefix)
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

        let mut at = 0;
        if leading_separator.is_some_and(|separator| bytes.first() == Some(&separator)) {
            at = 1;
        }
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

/// Validate an anchored sequence of class runs separated or terminated by
/// ASCII punctuation.
#[doc(hidden)]
#[inline]
#[must_use]
#[allow(clippy::too_many_arguments)]
pub fn count_anchored_class_segments(
    bytes: &[u8],
    first_mask: u128,
    tail_mask: u128,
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
            while at < body_end {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                let matches = if character.is_ascii() {
                    (tail_mask >> character as u8) & 1 != 0
                } else {
                    tail(character)
                };
                if !matches {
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
    usize::from(at < body_end && memchr::memchr(b'\n', &bytes[at..body_end]).is_none())
}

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
        at <= body_end && memchr::memchr(b'\n', &bytes[at..body_end]).is_none()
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
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !predicate(character) {
                break;
            }
            at += width;
        }
        at
    }

    fn consume_reverse(bytes: &[u8], mut at: usize, predicate: fn(char) -> bool) -> usize {
        while at > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, at);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !predicate(character) {
                break;
            }
            at = previous;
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
        if let Some(last_newline) = memchr::memrchr(b'\n', &bytes[..at]) {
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
                if memchr::memchr(*excluded, &bytes[at..body_end]).is_some() {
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
        && memchr::memchr2(lead.to_ascii_lowercase(), lead.to_ascii_uppercase(), bytes).is_none()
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
            memchr::memmem::find(&bytes[from..], marker).map(|relative| from + relative)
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
                    && let Some(relative) = memchr::memchr(b'>', &bytes[at + width..])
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
    while let Some(relative) = memchr::memchr(b'<', &bytes[from..]) {
        let begin = from + relative;
        let name_start = after_namespace(bytes, begin + 1, &open_namespace);
        let Some(body_start) = open_end(bytes, name_start, open_tags, &whitespace) else {
            from = begin + 1;
            continue;
        };

        let mut close_from = body_start;
        let end = loop {
            let Some(relative) = memchr::memchr(b'<', &bytes[close_from..]) else {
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
    while let Some(relative) = memchr::memchr(b'<', &bytes[from..]) {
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
#[allow(clippy::too_many_arguments)]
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
    while let Some(relative) = memchr::memchr(opener, &bytes[from..]) {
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
        let Some(relative) = memchr::memchr(inner_close, &bytes[at + 1..]) else {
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

/// Count a fixed opener and suffix around an internal literal separated by
/// Unicode-whitespace runs.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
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
    if !fixed_literal_present(bytes, 0, literal) || !fixed_literal_present(bytes, 0, suffix) {
        return 0;
    }
    let mut count = 0;
    let mut from = 0;
    loop {
        let start = match opener {
            [byte] => memchr::memchr(*byte, &bytes[from..]).map(|offset| from + offset),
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
        if leading_count < leading_min || !bytes[at..].starts_with(literal) {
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
        if trailing_count >= trailing_min && bytes[at..].starts_with(suffix) {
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
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !whitespace(character) {
                break;
            }
            at += width;
        }
        let field_start = at;
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !field(character) {
                break;
            }
            at += width;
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
    digit_start
        .checked_sub(prefix.len())
        .and_then(|start| bytes.get(start..digit_start))
        .is_some_and(|candidate| candidate == prefix) as usize
}

/// Count an ASCII folded label followed by fixed-width numeric groups.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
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
                if !bytes
                    .get(at)
                    .is_some_and(|byte| (digit_mask >> *byte) & 1 != 0)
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

/// Count fixed prefix/class/final-literal records by probing the final literal.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_suffix_class_fields<FIELD>(
    bytes: &[u8],
    prefix: &[u8],
    suffix: &[u8],
    field_ascii_mask: u128,
    field: FIELD,
) -> usize
where
    FIELD: Fn(char) -> bool,
{
    if suffix.is_empty() {
        return 0;
    }
    let finder = memchr::memmem::Finder::new(suffix);
    let mut count = 0;
    let mut from = 0;
    while let Some(suffix_start) = finder.find(&bytes[from..]).map(|relative| from + relative) {
        let suffix_end = suffix_start + suffix.len();
        let mut field_start = suffix_start;
        while field_start > 0 {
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
                .and_then(|start| bytes.get(start..field_start))
                .is_some_and(|candidate| candidate == prefix);
        if matched {
            count += 1;
            from = suffix_end;
        } else {
            // A rejected suffix can overlap the next complete candidate.
            from = suffix_start + 1;
        }
    }
    count
}

/// Count folded one-class tokens between dialect-specific boundaries.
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
    debug_assert!(bytes.is_ascii());
    let mut state = super::super::count_kernel::ForwardCount::new();
    while state.from() < bytes.len() {
        let relative = match first_bytes {
            [first] => memchr::memchr(*first, &bytes[state.from()..]),
            [first, second] => memchr::memchr2(*first, *second, &bytes[state.from()..]),
            [first, second, third] => {
                memchr::memchr3(*first, *second, *third, &bytes[state.from()..])
            }
            _ => bytes[state.from()..]
                .iter()
                .position(|byte| (first_mask >> *byte) & 1 != 0),
        };
        let Some(start) = relative.map(|relative| state.from() + relative) else {
            break;
        };
        let end = start + 2;
        if bytes
            .get(start + 1)
            .is_some_and(|byte| (second_mask >> *byte) & 1 != 0)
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
    let mut from = from;
    while let Some(start) = prefix.find(bytes, from) {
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
            from = start + 1;
            continue;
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
        if end == bytes.len()
            || (end_z && bytes.get(end) == Some(&terminator) && end + 1 == bytes.len())
        {
            return Some((start, end, field_start, field_end));
        }
        from = start + 1;
    }
    None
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
            [a] => memchr::memchr(*a, remaining),
            [a, b] => memchr::memchr2(*a, *b, remaining),
            [a, b, c] => memchr::memchr3(*a, *b, *c, remaining),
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

/// Find a boundary-delimited Unicode word whose final ASCII character is
/// fixed, without restarting a word matcher at each position in the haystack.
#[doc(hidden)]
#[must_use]
pub fn find_word_ending_literal(bytes: &[u8], from: usize, suffix: u8) -> Option<(usize, usize)> {
    let mut search = from;
    while let Some(relative) = memchr::memchr(suffix, bytes.get(search..)?) {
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
        .and_then(|byte| memchr::memchr(byte, remaining))
        .map_or(bytes.len(), |relative| from + relative);
    Some((from, end))
}

/// A Unicode-folded prefix with an ASCII-only fold-stable search anchor.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct FoldedPrefixBranch {
    /// Canonical characters to verify after finding the anchor.
    pub literal: &'static str,
    /// A substring whose entire simple-fold orbit is ASCII.
    pub anchor: &'static str,
    /// Number of characters before the anchor in `literal`.
    pub leading_chars: usize,
    /// Initial UTF-8 bytes of non-ASCII simple-fold variants in `literal`.
    pub unicode_leads: &'static [u8],
}

/// SIMD candidate scanners for a set of folded literal prefixes.
#[doc(hidden)]
#[derive(Debug)]
pub struct FoldedPrefixSearcher {
    branches: Vec<(FoldedPrefixBranch, crate::helpers::CiSubstring)>,
    teddy: Option<crate::helpers::CiTeddy>,
    ascii_teddy: Option<crate::helpers::CiTeddy>,
    ascii_single: Option<crate::helpers::CiSubstring>,
    unicode_leads: Vec<u8>,
    max_anchor_offset_bytes: usize,
}

impl FoldedPrefixSearcher {
    /// Build the candidate scanners once for a generated matcher.
    #[must_use]
    pub fn new(branches: &[FoldedPrefixBranch]) -> Self {
        let mut fingerprints = Vec::new();
        let distinct = branches.iter().all(|branch| {
            let Some(&[first, second, third]) = branch.anchor.as_bytes().get(..3) else {
                return false;
            };
            let fingerprint = [
                first.to_ascii_lowercase(),
                second.to_ascii_lowercase(),
                third.to_ascii_lowercase(),
            ];
            if fingerprints.contains(&fingerprint) {
                return false;
            }
            fingerprints.push(fingerprint);
            true
        });
        let teddy = (distinct && branches.len() > 1)
            .then(|| {
                let anchors = branches
                    .iter()
                    .map(|branch| branch.anchor)
                    .collect::<Vec<_>>();
                crate::helpers::CiTeddy::new(&anchors)
            })
            .flatten();
        let ascii_teddy = (branches.len() > 1)
            .then(|| {
                let literals = branches
                    .iter()
                    .map(|branch| branch.literal)
                    .collect::<Vec<_>>();
                crate::helpers::CiTeddy::new(&literals)
            })
            .flatten();
        let ascii_single = branches
            .first()
            .filter(|_| branches.len() == 1)
            .map(|branch| crate::helpers::CiSubstring::new(branch.literal));
        let mut unicode_leads = Vec::new();
        for branch in branches {
            for &lead in branch.unicode_leads {
                if !unicode_leads.contains(&lead) {
                    unicode_leads.push(lead);
                }
            }
        }
        Self {
            branches: branches
                .iter()
                .map(|branch| (*branch, crate::helpers::CiSubstring::new(branch.anchor)))
                .collect(),
            teddy,
            ascii_teddy,
            ascii_single,
            unicode_leads,
            max_anchor_offset_bytes: branches
                .iter()
                .map(|branch| branch.leading_chars.saturating_mul(4))
                .max()
                .unwrap_or(0),
        }
    }

    /// Count non-overlapping matches with an ASCII-folded fast path when the
    /// input lacks every Unicode variant of a prefix character.
    #[must_use]
    pub fn count(&self, bytes: &[u8], tail_mask: u128, tail: Option<fn(char) -> bool>) -> usize {
        let ascii_complete = self
            .unicode_leads
            .iter()
            .all(|lead| memchr::memchr(*lead, bytes).is_none());
        let mut count = 0;
        let mut from = 0;
        loop {
            let found = if ascii_complete {
                self.find_ascii(bytes, from, tail_mask, tail)
            } else {
                find_folded_prefix(bytes, from, self, tail_mask, tail)
            };
            let Some((_, end)) = found else {
                break;
            };
            count += 1;
            from = end;
        }
        count
    }

    fn find_ascii(
        &self,
        bytes: &[u8],
        from: usize,
        tail_mask: u128,
        tail: Option<fn(char) -> bool>,
    ) -> Option<(usize, usize)> {
        let mut search = from;
        loop {
            let (start, prefix_end) = if let Some(teddy) = &self.ascii_teddy {
                let (start, end, _) = teddy.find_pattern(bytes, search)?;
                (start, end)
            } else if let Some(single) = &self.ascii_single {
                let start = single.find(bytes, search)?;
                (start, start + self.branches[0].0.literal.len())
            } else {
                return find_folded_prefix(bytes, from, self, tail_mask, tail);
            };
            if let Some(end) = folded_tail_end(bytes, prefix_end, tail_mask, tail) {
                return Some((start, end));
            }
            search = start + 1;
        }
    }
}

#[inline]
fn folded_tail_end(
    bytes: &[u8],
    prefix_end: usize,
    tail_mask: u128,
    tail: Option<fn(char) -> bool>,
) -> Option<usize> {
    let Some(contains) = tail else {
        return Some(prefix_end);
    };
    let mut end = prefix_end;
    while end < bytes.len() {
        let (matches, width) = if bytes[end].is_ascii() {
            ((tail_mask >> bytes[end]) & 1 != 0, 1)
        } else {
            let (character, width) = crate::helpers::decode_char(bytes, end);
            (contains(character), width)
        };
        if !matches {
            break;
        }
        end += width;
    }
    (end > prefix_end).then_some(end)
}

/// An exact ASCII literal prefix set, optionally followed by a greedy class
/// and a fixed suffix.
#[doc(hidden)]
#[derive(Debug)]
pub struct LiteralRunSearcher {
    prefixes: Vec<&'static [u8]>,
    first_bytes: Vec<u8>,
    suffix: &'static [u8],
}

impl LiteralRunSearcher {
    /// Build a first-byte candidate scanner for the generated literals.
    #[must_use]
    pub fn new(prefixes: &[&'static str], suffix: &'static str) -> Self {
        Self {
            prefixes: prefixes.iter().map(|prefix| prefix.as_bytes()).collect(),
            first_bytes: prefixes.iter().map(|prefix| prefix.as_bytes()[0]).collect(),
            suffix: suffix.as_bytes(),
        }
    }

    /// Find the next leftmost match without restarting a regex engine at each byte.
    #[must_use]
    pub fn find(
        &self,
        bytes: &[u8],
        from: usize,
        class_mask: u128,
        class: Option<fn(char) -> bool>,
    ) -> Option<(usize, usize)> {
        let mut search = from;
        loop {
            let remaining = bytes.get(search..)?;
            let relative = match self.first_bytes.as_slice() {
                [a] => memchr::memchr(*a, remaining),
                [a, b] => memchr::memchr2(*a, *b, remaining),
                [a, b, c] => memchr::memchr3(*a, *b, *c, remaining),
                _ => None,
            }?;
            let start = search + relative;
            for &prefix in &self.prefixes {
                if bytes[start..].starts_with(prefix)
                    && let Some(end) =
                        folded_tail_end(bytes, start + prefix.len(), class_mask, class)
                    && bytes[end..].starts_with(self.suffix)
                {
                    return Some((start, end + self.suffix.len()));
                }
            }
            search = start + 1;
        }
    }

    /// Count non-overlapping matches using the same candidate scanner.
    #[must_use]
    pub fn count(&self, bytes: &[u8], class_mask: u128, class: Option<fn(char) -> bool>) -> usize {
        let mut count = 0;
        let mut from = 0;
        while let Some((_, end)) = self.find(bytes, from, class_mask, class) {
            count += 1;
            from = end;
        }
        count
    }
}

/// Search folded prefixes through stable SIMD anchors, then validate any
/// Unicode variants and the optional greedy nonempty class run.
#[doc(hidden)]
#[must_use]
pub fn find_folded_prefix(
    bytes: &[u8],
    from: usize,
    prefixes: &FoldedPrefixSearcher,
    tail_mask: u128,
    tail: Option<fn(char) -> bool>,
) -> Option<(usize, usize)> {
    fn prefix_end(bytes: &[u8], start: usize, literal: &str) -> Option<usize> {
        if let Some(end) = start.checked_add(literal.len())
            && let Some(found) = bytes.get(start..end)
            && found.is_ascii()
        {
            return found
                .eq_ignore_ascii_case(literal.as_bytes())
                .then_some(end);
        }
        let mut at = start;
        for expected in literal.chars() {
            if at >= bytes.len() {
                return None;
            }
            let (actual, width) = crate::helpers::decode_char(bytes, at);
            if !crate::helpers::backref::eq_ignore_case(actual, expected) {
                return None;
            }
            at += width;
        }
        Some(at)
    }

    fn confirm(
        bytes: &[u8],
        from: usize,
        anchor_at: usize,
        branch: FoldedPrefixBranch,
        tail_mask: u128,
        tail: Option<fn(char) -> bool>,
    ) -> Option<(usize, usize)> {
        let mut start = anchor_at;
        for _ in 0..branch.leading_chars {
            if start == 0 {
                return None;
            }
            start = crate::helpers::prev_char_boundary(bytes, start);
        }
        if start < from {
            return None;
        }
        let prefix_end = prefix_end(bytes, start, branch.literal)?;
        let end = folded_tail_end(bytes, prefix_end, tail_mask, tail)?;
        Some((start, end))
    }

    bytes.get(from..)?;
    if let Some(teddy) = &prefixes.teddy {
        let mut search = from;
        let mut best = None;
        while let Some((anchor_at, _, branch)) = teddy.find_pattern(bytes, search) {
            if best.is_some_and(|(start, _): (usize, usize)| {
                anchor_at > start.saturating_add(prefixes.max_anchor_offset_bytes)
            }) {
                break;
            }
            if let Some(found) = confirm(
                bytes,
                from,
                anchor_at,
                prefixes.branches[branch].0,
                tail_mask,
                tail,
            ) && best.is_none_or(|(start, _): (usize, usize)| found.0 < start)
            {
                best = Some(found);
            }
            search = anchor_at + 1;
        }
        return best;
    }
    let mut best = None;
    for (branch, scanner) in &prefixes.branches {
        let mut search = from;
        // An earlier start puts its anchor at most four bytes per leading
        // scalar later. Only candidate scanning is bounded, not confirmation.
        let limit = best.map_or(bytes.len(), |(start, _): (usize, usize)| {
            start
                .saturating_add(branch.leading_chars.saturating_mul(4))
                .saturating_add(branch.anchor.len())
                .min(bytes.len())
        });
        while let Some(anchor_at) = scanner.find(&bytes[..limit], search) {
            if let Some((start, end)) = confirm(bytes, from, anchor_at, *branch, tail_mask, tail) {
                if best.is_none_or(|(earlier, _)| start < earlier) {
                    best = Some((start, end));
                }
                break;
            }
            search = anchor_at + 1;
        }
    }
    best
}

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

/// Find the final occurrence of a required byte at or after `from`.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn last_byte_from(bytes: &[u8], from: usize, byte: u8) -> Option<usize> {
    memchr::memrchr(byte, bytes.get(from..)?).map(|offset| from + offset)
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

/// Find a Unicode whitespace/word/whitespace record whose description consumes
/// the rest of the haystack.
#[doc(hidden)]
#[must_use]
pub fn find_end_description_record(
    bytes: &[u8],
    from: usize,
    word: fn(char) -> bool,
    space: fn(char) -> bool,
) -> Option<(usize, usize, usize, usize, usize)> {
    let ascii_space = |byte: u8| byte.is_ascii_whitespace() || byte == b'\x0b';
    let mut at = from;
    while at < bytes.len() {
        let start = at;
        while at < bytes.len() {
            if bytes[at].is_ascii() {
                if !ascii_space(bytes[at]) {
                    break;
                }
                at += 1;
                continue;
            }
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !space(character) {
                break;
            }
            at += width;
        }
        let name_start = at;
        at = crate::helpers::find_ascii_word_end(bytes, at);
        while at < bytes.len() {
            let (character, width) = crate::helpers::decode_char(bytes, at);
            if !word(character) {
                break;
            }
            at += width;
            at = crate::helpers::find_ascii_word_end(bytes, at);
        }
        let name_end = at;
        if name_end > name_start && at < bytes.len() {
            let (is_space, width) = if bytes[at].is_ascii() {
                (ascii_space(bytes[at]), 1)
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                (space(character), width)
            };
            if is_space {
                at += width;
                while at < bytes.len() {
                    if bytes[at].is_ascii() {
                        if !ascii_space(bytes[at]) {
                            break;
                        }
                        at += 1;
                        continue;
                    }
                    let (character, width) = crate::helpers::decode_char(bytes, at);
                    if !space(character) {
                        break;
                    }
                    at += width;
                }
                return Some((start, name_start, name_end, at, bytes.len()));
            }
        }
        if name_end > name_start
            && at < bytes.len()
            && bytes[at].is_ascii()
            && !bytes[at].is_ascii_alphanumeric()
            && bytes[at] != b'_'
            && !ascii_space(bytes[at])
        {
            at += 1;
        }
        if at == name_start && at < bytes.len() {
            at += if bytes[at].is_ascii() {
                1
            } else {
                crate::helpers::decode_char(bytes, at).1
            };
        }
    }
    None
}

/// Find a path with an optional home, drive, or word-like prefix and a
/// greedy slash-separated suffix.
#[doc(hidden)]
#[must_use]
pub fn find_optional_path(
    bytes: &[u8],
    from: usize,
    drive: fn(char) -> bool,
    word: fn(char) -> bool,
) -> Option<(usize, usize, Option<(usize, usize)>)> {
    if scan_to(bytes, from, b"/\\") == bytes.len() {
        return None;
    }
    let separator = |byte| matches!(byte, b'/' | b'\\');
    let prefix_byte =
        |byte: u8| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'.' | b'*' | b'-');
    let end_of_path = |mut at: usize| {
        while at < bytes.len() {
            if bytes[at].is_ascii() {
                if !separator(bytes[at]) && !prefix_byte(bytes[at]) {
                    break;
                }
                at += 1;
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !word(character) {
                    break;
                }
                at += width;
            }
        }
        at
    };

    let mut at = from;
    while at < bytes.len() {
        if separator(bytes[at]) {
            return Some((at, end_of_path(at + 1), None));
        }
        if bytes[at] == b'~' && bytes.get(at + 1).is_some_and(|byte| separator(*byte)) {
            return Some((at, end_of_path(at + 2), Some((at, at + 1))));
        }
        let (character, width) = crate::helpers::decode_char(bytes, at);
        if drive(character)
            && bytes.get(at + width) == Some(&b':')
            && bytes
                .get(at + width + 1)
                .is_some_and(|byte| separator(*byte))
            && (at == 0 || {
                let previous = crate::helpers::prev_char_boundary(bytes, at);
                !crate::helpers::is_word_char(crate::helpers::decode_char(bytes, previous).0)
            })
        {
            return Some((at, end_of_path(at + width + 2), Some((at, at + width + 1))));
        }
        let is_prefix = if bytes[at].is_ascii() {
            prefix_byte(bytes[at])
        } else {
            word(character)
        };
        if is_prefix {
            let start = at;
            at += width;
            while at < bytes.len() {
                if bytes[at].is_ascii() {
                    if !prefix_byte(bytes[at]) {
                        break;
                    }
                    at += 1;
                } else {
                    let (character, width) = crate::helpers::decode_char(bytes, at);
                    if !word(character) {
                        break;
                    }
                    at += width;
                }
            }
            if at < bytes.len() && separator(bytes[at]) {
                return Some((start, end_of_path(at + 1), Some((start, at))));
            }
            if bytes.get(at) == Some(&b':')
                && bytes.get(at + 1).is_some_and(|byte| separator(*byte))
            {
                let last = crate::helpers::prev_char_boundary(bytes, at);
                let (character, _) = crate::helpers::decode_char(bytes, last);
                if drive(character)
                    && (last == 0 || {
                        let previous = crate::helpers::prev_char_boundary(bytes, last);
                        !crate::helpers::is_word_char(
                            crate::helpers::decode_char(bytes, previous).0,
                        )
                    })
                {
                    return Some((last, end_of_path(at + 2), Some((last, at + 1))));
                }
            }
        } else {
            at += width;
        }
    }
    None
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
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_class_runs(
    bytes: &[u8],
    first_mask: u128,
    tail_mask: u128,
    first: fn(char) -> bool,
    tail: fn(char) -> bool,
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
        let mut end = start + first_width;
        if ascii {
            while bytes
                .get(end)
                .is_some_and(|byte| (tail_mask >> *byte) & 1 != 0)
            {
                end += 1;
            }
        } else {
            while end < bytes.len() {
                let (character, width) = crate::helpers::decode_char(bytes, end);
                if !tail(character) {
                    break;
                }
                end += width;
            }
        }
        count += 1;
        from = end;
    }
    count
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
    loop {
        let Some((branch, start)) = next
            .iter()
            .enumerate()
            .filter_map(|(branch, &start)| start.map(|start| (branch, start)))
            .min_by_key(|&(branch, start)| (start, branch))
        else {
            break;
        };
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

/// Count ASCII two-scalar and independently anchored one-scalar alternatives.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_ascii_edge_pairs(
    bytes: &[u8],
    candidates: &crate::helpers::RangeScanner,
    branches: &[AsciiEdgePairAlternative],
    pairs: &AsciiEdgePairTable,
    terminator: u8,
) -> usize {
    debug_assert!(bytes.is_ascii());
    if bytes.is_empty() {
        return 0;
    }
    let mut state = super::super::count_kernel::ForwardCount::new();
    let mut dense = false;
    let mut candidate_count = 0usize;
    let mut first_candidate = 0usize;
    while state.from() < bytes.len() {
        let start = if state.from() == 0 || dense {
            state.from()
        } else {
            let Some(start) = candidates.find(bytes, state.from()) else {
                break;
            };
            candidate_count += 1;
            if candidate_count == 1 {
                first_candidate = start;
            } else if candidate_count == 8 && start - first_candidate <= 16 {
                dense = true;
            }
            start
        };
        let byte = bytes[start];
        let first_bit = 1u128 << byte;
        let mut matched_end = None;
        let edge_position = start == 0
            || start + 1 == bytes.len()
            || (start + 2 == bytes.len() && bytes.get(start + 1) == Some(&terminator));
        if !edge_position {
            if bytes
                .get(start + 1)
                .is_some_and(|&second| pairs.matches(byte, second))
            {
                state.accept_nonempty(start, start + 2);
            } else {
                state.reject_byte(start);
            }
            continue;
        }
        for branch in branches {
            if branch.first_mask & first_bit == 0 {
                continue;
            }
            let first_end = start + 1;
            let accepted = match branch.kind {
                0 => (start == 0).then_some(first_end),
                1 => bytes.get(first_end).and_then(|second| {
                    (branch.second_mask & (1u128 << *second) != 0).then_some(first_end + 1)
                }),
                2 => (first_end == bytes.len()).then_some(first_end),
                3 => (first_end == bytes.len()
                    || (first_end + 1 == bytes.len() && bytes.get(first_end) == Some(&terminator)))
                .then_some(first_end),
                _ => None,
            };
            if accepted.is_some() {
                matched_end = accepted;
                break;
            }
        }
        if let Some(end) = matched_end {
            state.accept_nonempty(start, end);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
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
    while let Some(start) = memchr::memchr(prefix, &bytes[from..]).map(|relative| from + relative) {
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
#[allow(clippy::too_many_arguments)]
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
    while let Some(start) =
        memchr::memchr2(first, folded_first, &bytes[from..]).map(|relative| from + relative)
    {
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
            .is_some_and(|digits| digits.iter().all(|byte| (b'0'..=b'9').contains(byte)))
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

/// Count one anchored bounded marker run, required Unicode whitespace, a
/// folded finite keyword, and optional trailing whitespace.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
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
#[allow(clippy::too_many_arguments)]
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
        let Some(relative) = memchr::memchr(first_excluded, &bytes[first_start..]) else {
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
        let Some(relative) = memchr::memchr(second_excluded, &bytes[second_start..]) else {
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

/// Count a fixed record containing two Unicode-word fields separated by
/// required Unicode whitespace and fixed literals.
#[doc(hidden)]
#[inline(never)]
#[must_use]
#[allow(clippy::too_many_arguments)]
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
        if whitespace_count == 0 || !bytes[at..].starts_with(first_prefix) {
            from = start + 1;
            continue;
        }
        at += first_prefix.len();
        let (word_end, word_count) = consume(bytes, at, &word);
        let (space_end, second_whitespace_count) = consume(bytes, word_end, &whitespace);
        if word_count == 0
            || second_whitespace_count == 0
            || !bytes[space_end..].starts_with(middle)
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
        memchr::memchr(*opener, bytes).is_some()
    } else {
        memchr::memmem::find(bytes, opener).is_some()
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

        let mut _match_start = opener_start;
        while _match_start > 0 {
            let previous = crate::helpers::prev_char_boundary(bytes, _match_start);
            let (character, _) = crate::helpers::decode_char(bytes, previous);
            if !leading(character) {
                break;
            }
            _match_start = previous;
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
        from = memchr::memchr(b'\n', &bytes[at..]).map_or(bytes.len(), |end| at + end);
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
            let relative = memchr::memchr(quote, bytes.get(value_start..)?)?;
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
        let prefix_end = memchr::memchr(terminator, &bytes[tag_end..])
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
            memchr::memchr(*byte, &bytes[from..]).map(|relative| from + relative)
        } else {
            memchr::memmem::find(&bytes[from..], literal).map(|relative| from + relative)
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
            memchr::memchr(*byte, &bytes[from..]).map(|relative| from + relative)
        } else {
            memchr::memmem::find(&bytes[from..], literal).map(|relative| from + relative)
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

/// Whether a non-ASCII scalar can case-fold to one of the ASCII lead bytes.
#[doc(hidden)]
#[must_use]
pub fn contains_folded_ascii_lead(bytes: &[u8], lead_mask: u128) -> bool {
    // These are the only non-ASCII simple-fold orbits containing ASCII.
    ((lead_mask >> b's') & 1 != 0 && memchr::memmem::find(bytes, "ſ".as_bytes()).is_some())
        || ((lead_mask >> b'k') & 1 != 0 && memchr::memmem::find(bytes, "K".as_bytes()).is_some())
}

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
        if memchr::memchr_iter(*byte, sample).nth(15).is_some() {
            for candidate in 0..bytes.len() {
                if bytes[candidate] == *byte {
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

/// Count anchored records with optional bracket and label prefixes followed by
/// fixed-width numeric fields.
#[doc(hidden)]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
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
        if bytes[at..].starts_with(bracket_open) {
            let body_start = at + bracket_open.len();
            if let Some(relative) = memchr::memmem::find(&bytes[body_start..], bracket_close) {
                let close = body_start + relative;
                let tail = close + bracket_close.len();
                if close > body_start && bytes[tail..].starts_with(bracket_suffix) {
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
            } else {
                let (character, width) = crate::helpers::decode_char(bytes, at);
                if !label(character) {
                    break;
                }
                at += width;
            }
        }
        if at > label_start && bytes[at..].starts_with(label_suffix) {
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
                if !bytes[at..].starts_with(separator) {
                    valid = false;
                    break;
                }
                at += separator.len();
            }
        }
        if valid && bytes[at..].starts_with(suffix) {
            count += 1;
        }
        if !multiline {
            break;
        }
        let Some(relative) = memchr::memchr(terminator, &bytes[line_start..]) else {
            break;
        };
        line_start += relative + 1;
        if line_start >= bytes.len() {
            break;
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

/// One separator-and-suffix branch after a shared fixed prefix.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct CommonPrefixClassSuffix<'a> {
    /// Separator byte immediately following the shared prefix.
    pub separator: u8,
    /// Fixed suffix following the separator.
    pub suffix: &'a [u8],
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
                && bytes[branch_start + 1..].starts_with(branch.suffix))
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

/// Count two literal languages that cannot overlap each other.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_disjoint_suffix_literals<const N: usize, const M: usize>(
    bytes: &[u8],
    first: &[u8; N],
    second: &[u8; M],
) -> usize {
    fn count<const N: usize>(bytes: &[u8], literal: &[u8; N]) -> usize {
        let Some((&suffix, prefix)) = literal.split_last() else {
            return 0;
        };
        memchr::memchr_iter(suffix, bytes)
            .filter(|&end| end >= prefix.len() && bytes[end - prefix.len()..end] == *prefix)
            .count()
    }

    if let (Some((&suffix, first_prefix)), Some((_, second_prefix))) =
        (first.split_last(), second.split_last())
        && first.last() == second.last()
    {
        return memchr::memchr_iter(suffix, bytes)
            .map(|end| {
                usize::from(
                    end >= first_prefix.len()
                        && bytes[end - first_prefix.len()..end] == *first_prefix,
                ) + usize::from(
                    end >= second_prefix.len()
                        && bytes[end - second_prefix.len()..end] == *second_prefix,
                )
            })
            .sum();
    }
    count(bytes, first) + count(bytes, second)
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
    if suffix.is_empty() || memchr::memmem::find(bytes, suffix).is_none() || bytes.is_empty() {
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

/// Validate an anchored package requirement prefix.
#[doc(hidden)]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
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

/// Count fixed-opener deterministic numeric token sequences.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_numeric_token_sequences(
    bytes: &[u8],
    prefix: &[u8],
    optional_prefix: &[u8],
    fields: &[NumericTokenField<'_>],
    tail: Option<NumericTokenTail<'_>>,
    suffix: &[u8],
    anchor: u8,
    terminator: u8,
) -> usize {
    fn consume(
        bytes: &[u8],
        mut at: usize,
        min: usize,
        max: usize,
        predicate: fn(char) -> bool,
    ) -> Option<usize> {
        let mut count = 0;
        while at < bytes.len() && count < max {
            if bytes[at].is_ascii_digit() {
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

    if prefix.is_empty() || fields.is_empty() {
        return 0;
    }
    for field in fields {
        if !field.separator.is_empty()
            && !field.group_optional
            && !field.separator_optional
            && memchr::memmem::find(bytes, field.separator).is_none()
        {
            return 0;
        }
    }
    if !suffix.is_empty() && memchr::memmem::find(bytes, suffix).is_none() {
        return 0;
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
    let mut record = |start| {
        if start >= from
            && let Some(end) = match_end(start)
        {
            count += 1;
            from = end;
        }
    };
    if let [byte] = prefix {
        for start in memchr::memchr_iter(*byte, bytes) {
            let mut first = start + 1;
            if !optional_prefix.is_empty() && bytes[first..].starts_with(optional_prefix) {
                first += optional_prefix.len();
            }
            if !bytes
                .get(first)
                .is_some_and(|byte| byte.is_ascii() && !byte.is_ascii_digit())
            {
                record(start);
            }
        }
    } else {
        let (probe_offset, probe) = prefix
            .iter()
            .copied()
            .enumerate()
            .min_by_key(|(_, byte)| substring_probe_frequency(*byte))
            .expect("non-empty prefix");
        let sample = &bytes[..bytes.len().min(512)];
        let sparse_probe = memchr::memchr_iter(probe, sample).take(5).count() < 5;
        let finder = memchr::memmem::Finder::new(prefix);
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
        if sparse_probe {
            let mut probe_from = probe_offset;
            while let Some(relative) =
                memchr::memchr(probe, bytes.get(probe_from..).unwrap_or_default())
            {
                let found = probe_from + relative;
                let start = found - probe_offset;
                if bytes[start..].starts_with(prefix) {
                    try_record(start);
                }
                probe_from = found + 1;
            }
        } else {
            let mut candidate_from = 0;
            while let Some(relative) = finder.find(&bytes[candidate_from..]) {
                let start = candidate_from + relative;
                try_record(start);
                candidate_from = start + 1;
            }
        }
    }
    count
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
    while let Some(relative) = memchr::memchr(separator, bytes.get(from..).unwrap_or(&[])) {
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

/// Tail accepted after a literal placeholder opener.
#[doc(hidden)]
#[derive(Debug)]
pub enum PlaceholderTail {
    /// Consume bytes up to the first excluded byte, then require `terminator`.
    Excluded {
        /// Byte excluded from the body.
        excluded: u8,
        /// Literal closer beginning with `excluded`.
        terminator: &'static [u8],
    },
    /// Consume a required class byte and then a greedy class run.
    Class {
        /// Membership mask for the first tail byte.
        first_mask: u128,
        /// Membership mask for the remaining tail bytes.
        rest_mask: u128,
        /// Minimum number of remaining tail bytes.
        rest_min: usize,
        /// Maximum number of remaining tail bytes.
        rest_max: usize,
        /// Literal required after the greedy class run.
        terminator: &'static [u8],
    },
}

/// One literal opener and branch-specific placeholder tail.
#[doc(hidden)]
#[derive(Debug)]
pub struct PlaceholderBranch {
    /// Literal bytes required at the candidate start.
    pub prefix: &'static [u8],
    /// Tail accepted after `prefix`.
    pub tail: PlaceholderTail,
}

/// Fixed candidate scanner and precomputed branch groups for placeholder alternatives.
#[doc(hidden)]
#[derive(Debug)]
pub struct PlaceholderScanner<const N: usize> {
    scanner: super::super::simd::FixedByteSetScanner<N>,
    opener_index: [u8; 128],
    group_starts: [usize; N],
    group_lens: [usize; N],
    second_masks: [u128; N],
    second_required: [bool; N],
}

impl<const N: usize> PlaceholderScanner<N> {
    /// Build fixed opener and branch metadata once.
    #[must_use]
    pub fn new(openers: [u8; N], branches: &[PlaceholderBranch]) -> Self {
        let mut opener_index = [u8::MAX; 128];
        let mut group_starts = [0usize; N];
        let mut group_lens = [0usize; N];
        let mut second_masks = [0u128; N];
        let mut second_required = [true; N];
        let mut required_seconds = [0u8; N];
        for (index, &opener) in openers.iter().enumerate() {
            opener_index[opener as usize] = index as u8;
            let first = branches.partition_point(|branch| branch.prefix[0] < opener);
            let len = branches[first..].partition_point(|branch| branch.prefix[0] == opener);
            group_starts[index] = first;
            group_lens[index] = len;
            for branch in &branches[first..first + len] {
                if let Some(&second) = branch.prefix.get(1) {
                    second_masks[index] |= 1u128 << second;
                } else {
                    second_required[index] = false;
                }
            }
            if second_required[index] && second_masks[index].count_ones() == 1 {
                required_seconds[index] = second_masks[index].trailing_zeros() as u8;
            }
        }
        Self {
            scanner: super::super::simd::FixedByteSetScanner::new_with_required_seconds(
                openers,
                required_seconds,
            ),
            opener_index,
            group_starts,
            group_lens,
            second_masks,
            second_required,
        }
    }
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
                let Some(offset) = memchr::memchr(branch.closer_byte, &bytes[at..]) else {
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
                memchr::memmem::find(&bytes[from..], branch.opener).map(|offset| from + offset)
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
        return openers.find(bytes, from).map(|(start, _)| start);
    } else {
        branches
            .iter()
            .enumerate()
            .filter(|(index, _)| exhausted & (1u64 << index) == 0)
            .filter_map(|(_, branch)| {
                memchr::memmem::find(&bytes[from..], branch.opener).map(|offset| from + offset)
            })
            .min()
    }
}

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
    while let Some(start) =
        find_deterministic_delimited_candidate(bytes, from, openers, branches, exhausted)
    {
        let mut matched = None;
        for (index, branch) in branches.iter().enumerate() {
            if exhausted & (1u64 << index) != 0
                || !bytes[start..]
                    .get(..branch.opener.len())
                    .is_some_and(|candidate| {
                        if branch.folded_opener {
                            candidate.eq_ignore_ascii_case(branch.opener)
                        } else {
                            candidate == branch.opener
                        }
                    })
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
                            if !contains_delimited_literal(&bytes[at..], literal, *folded) {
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
                        let Some(offset) = memchr::memchr(*excluded, &bytes[at..]) else {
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

#[inline(always)]
fn find_deterministic_delimited_candidate(
    bytes: &[u8],
    from: usize,
    openers: &super::LiteralSet,
    branches: &[DeterministicDelimitedBranch],
    exhausted: u64,
) -> Option<usize> {
    if exhausted == 0 {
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

#[inline(always)]
fn contains_delimited_literal(bytes: &[u8], literal: &[u8], folded: bool) -> bool {
    find_delimited_literal(bytes, literal, folded).is_some()
}

#[inline(always)]
fn find_delimited_literal(bytes: &[u8], literal: &[u8], folded: bool) -> Option<usize> {
    if !folded {
        return memchr::memmem::find(bytes, literal);
    }
    let first = *literal.first()?;
    let lower = first.to_ascii_lowercase();
    let upper = first.to_ascii_uppercase();
    let mut from = 0;
    loop {
        let relative = if lower == upper {
            memchr::memchr(lower, &bytes[from..])
        } else {
            memchr::memchr2(lower, upper, &bytes[from..])
        }?;
        let start = from + relative;
        if bytes[start..]
            .get(..literal.len())
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(literal))
        {
            return Some(start);
        }
        from = start + 1;
    }
}

/// Count placeholder/template alternatives from merged opener candidates.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_placeholders(
    bytes: &[u8],
    first_bytes: &[u8],
    branches: &[PlaceholderBranch],
) -> usize {
    count_placeholders_with(bytes, branches, |haystack| {
        find_placeholder_candidate(haystack, first_bytes)
    })
}

/// Deterministic fixed-byte-set variant of [`count_placeholders`].
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_placeholders_fixed<const N: usize>(
    bytes: &[u8],
    scanner: &PlaceholderScanner<N>,
    branches: &[PlaceholderBranch],
) -> usize {
    let mut count = 0;
    let mut missing_excluded = 0u128;
    let mut candidates = scanner.scanner.matches(bytes);
    while let Some(start) = candidates.next() {
        let candidate = bytes[start];
        let opener_index = scanner.opener_index[candidate as usize] as usize;
        if scanner.second_required[opener_index]
            && bytes.get(start + 1).is_none_or(|&second| {
                second >= 128 || scanner.second_masks[opener_index] >> second & 1 == 0
            })
        {
            candidates.advance_to(start + 1);
            continue;
        }
        let first = scanner.group_starts[opener_index];
        let group = &branches[first..first + scanner.group_lens[opener_index]];
        if let Some(end) = placeholder_end_in_group(bytes, start, group, &mut missing_excluded) {
            count += 1;
            candidates.advance_to(end);
        } else {
            candidates.advance_to(start + 1);
        }
    }
    count
}

#[inline(always)]
fn count_placeholders_with(
    bytes: &[u8],
    branches: &[PlaceholderBranch],
    mut find: impl FnMut(&[u8]) -> Option<usize>,
) -> usize {
    let mut state = super::super::count_kernel::ForwardCount::new();
    let mut missing_excluded = 0u128;
    while state.from() < bytes.len() {
        let Some(offset) = find(&bytes[state.from()..]) else {
            break;
        };
        let start = state.from() + offset;
        let candidate_byte = bytes[start];
        let first_branch = branches.partition_point(|branch| branch.prefix[0] < candidate_byte);
        let group_len =
            branches[first_branch..].partition_point(|branch| branch.prefix[0] == candidate_byte);
        let group = &branches[first_branch..first_branch + group_len];
        if let Some(end) = placeholder_end_in_group(bytes, start, group, &mut missing_excluded) {
            state.accept_nonempty(start, end);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}

#[inline(always)]
fn placeholder_end_in_group(
    bytes: &[u8],
    start: usize,
    branches: &[PlaceholderBranch],
    missing_excluded: &mut u128,
) -> Option<usize> {
    for branch in branches {
        if bytes[start..].starts_with(branch.prefix)
            && let Some(end) = placeholder_tail_end(
                bytes,
                start + branch.prefix.len(),
                &branch.tail,
                missing_excluded,
            )
        {
            return Some(end);
        }
    }
    None
}

#[inline(always)]
fn find_placeholder_candidate(bytes: &[u8], first_bytes: &[u8]) -> Option<usize> {
    match first_bytes {
        [first] => memchr::memchr(*first, bytes),
        [first, second] => memchr::memchr2(*first, *second, bytes),
        [first, second, third] => memchr::memchr3(*first, *second, *third, bytes),
        _ => bytes.iter().position(|byte| first_bytes.contains(byte)),
    }
}

#[inline(always)]
fn placeholder_tail_end(
    bytes: &[u8],
    start: usize,
    tail: &PlaceholderTail,
    missing_excluded: &mut u128,
) -> Option<usize> {
    match tail {
        PlaceholderTail::Excluded {
            excluded,
            terminator,
        } => {
            let bit = 1u128 << excluded;
            if *missing_excluded & bit != 0 {
                return None;
            }
            let Some(offset) = memchr::memchr(*excluded, bytes.get(start..)?) else {
                *missing_excluded |= bit;
                return None;
            };
            let terminator_start = start + offset;
            bytes[terminator_start..]
                .starts_with(terminator)
                .then_some(terminator_start + terminator.len())
        }
        PlaceholderTail::Class {
            first_mask,
            rest_mask,
            rest_min,
            rest_max,
            terminator,
        } => {
            let first = *bytes.get(start)?;
            if first >= 128 || (first_mask >> first) & 1 == 0 {
                return None;
            }
            let minimum_end = start.checked_add(1 + rest_min)?;
            let mut at = start + 1;
            let mut consumed = 0;
            while at < bytes.len() && consumed < *rest_max {
                let byte = bytes[at];
                if byte >= 128 || (rest_mask >> byte) & 1 == 0 {
                    break;
                }
                at += 1;
                consumed += 1;
            }
            if consumed < *rest_min {
                return None;
            }
            if terminator.is_empty() {
                return Some(at);
            }
            loop {
                if at >= minimum_end && bytes[at..].starts_with(terminator) {
                    return Some(at + terminator.len());
                }
                if at == minimum_end {
                    return None;
                }
                at -= 1;
            }
        }
    }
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
    match first_bytes {
        [first] => count_prefixed_class_tails_with(bytes, branches, |haystack| {
            memchr::memchr(*first, haystack)
        }),
        [first, second] => count_prefixed_class_tails_with(bytes, branches, |haystack| {
            memchr::memchr2(*first, *second, haystack)
        }),
        [first, second, third] => count_prefixed_class_tails_with(bytes, branches, |haystack| {
            memchr::memchr3(*first, *second, *third, haystack)
        }),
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
    let mut state = super::super::count_kernel::ForwardCount::new();
    while state.from() < bytes.len() {
        let Some(offset) = memchr::memchr2(first, second, &bytes[state.from()..]) else {
            break;
        };
        let start = state.from() + offset;
        let group = if bytes[start] == first {
            &branches[..second_group]
        } else {
            &branches[second_group..]
        };
        if let Some(end) = prefixed_class_tail_end_in_group(bytes, group, start) {
            state.accept_nonempty(start, end);
        } else {
            state.reject_byte(start);
        }
    }
    state.finish()
}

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
    )
}

#[inline(always)]
fn prefixed_class_tail_end_in_group(
    bytes: &[u8],
    branches: &[PrefixedClassTail],
    start: usize,
) -> Option<usize> {
    for branch in branches {
        if !bytes[start + 1..].starts_with(&branch.prefix[1..]) {
            continue;
        }
        let mut at = start + branch.prefix.len();
        let mut consumed = 0;
        while at < bytes.len() && consumed < branch.max {
            let byte = bytes[at];
            if byte >= 128 || (branch.class_mask >> byte) & 1 == 0 {
                break;
            }
            at += 1;
            consumed += 1;
        }
        if consumed >= branch.min && bytes[at..].starts_with(branch.terminator) {
            return Some(at + branch.terminator.len());
        }
    }
    None
}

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

/// Whether `byte` occurs in `bytes` at or after `from`.
#[inline(always)]
#[must_use]
pub fn contains_byte(bytes: &[u8], from: usize, byte: u8) -> bool {
    memchr::memchr(byte, &bytes[from.min(bytes.len())..]).is_some()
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
        [a] => memchr::memrchr(*a, hay),
        [a, b] => memchr::memrchr2(*a, *b, hay),
        [a, b, c] => memchr::memrchr3(*a, *b, *c, hay),
        _ => hay.iter().rposition(|x| candidates.contains(x)),
    };
    found.map(|i| floor + i)
}

#[cfg(test)]
mod tests {
    use super::{
        DeterministicPhraseBranch, DeterministicPhraseSet, Substring, contains_byte,
        count_alternate_prefix_class_runs, count_capitalized_token_sequences, count_delimited,
        count_deterministic_phrases, sampled_probe, scan_back_to, scan_to,
    };
    use crate::helpers::RangeScanner;

    #[test]
    fn alternate_prefix_streams_preserve_misses_and_future_hits() {
        let prefixes: &[&[u8]] = &[b"alpha", b"omega"];
        let alpha = Substring::new(b"alpha");
        let omega = Substring::new(b"omega");
        let digits = (b'0'..=b'9').fold(0u128, |mask, byte| mask | (1u128 << byte));
        let reference = regex::Regex::new(r"(?:alpha|omega)[0-9]+").unwrap();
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
            let reference = regex::Regex::new(pattern).unwrap();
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
    fn deterministic_phrase_streams_preserve_boundaries_and_whitespace() {
        let set = DeterministicPhraseSet::new(
            [b'a', b'o'],
            &[
                DeterministicPhraseBranch {
                    literal: b"alpha!",
                    whitespace_min: 1,
                    whitespace_unbounded: true,
                },
                DeterministicPhraseBranch {
                    literal: b"omega!",
                    whitespace_min: 0,
                    whitespace_unbounded: false,
                },
            ],
        );
        assert!(set.common_finders.is_some());
        let reference = regex::Regex::new(r"\balpha!\s+|\bomega!").unwrap();
        for repetitions in [0, 1, 16, 256, 4_096] {
            let haystack = format!(
                "{}xalpha! omega! alpha! omega! alpha!\u{2003} omega! alpha!",
                "alpha!  ".repeat(repetitions),
            );
            assert_eq!(
                count_deterministic_phrases(
                    haystack.as_bytes(),
                    &set,
                    char::is_whitespace,
                    |bytes, at| {
                        at == 0 || (!bytes[at - 1].is_ascii_alphanumeric() && bytes[at - 1] != b'_')
                    },
                    |_, _| true,
                ),
                reference.find_iter(&haystack).count(),
            );
        }
        for haystack in [
            "",
            "missing",
            "alpha!",
            "omega!",
            "xalpha! ",
            "alpha!\u{2003}",
        ] {
            assert_eq!(
                count_deterministic_phrases(
                    haystack.as_bytes(),
                    &set,
                    char::is_whitespace,
                    |bytes, at| {
                        at == 0 || (!bytes[at - 1].is_ascii_alphanumeric() && bytes[at - 1] != b'_')
                    },
                    |_, _| true,
                ),
                reference.find_iter(haystack).count(),
            );
        }
        assert_eq!(
            count_deterministic_phrases(
                b"alpha! omega! omega!",
                &set,
                char::is_whitespace,
                |_, _| true,
                |bytes, at| at == bytes.len(),
            ),
            1,
        );
    }

    #[test]
    fn deterministic_phrase_streams_invalidate_overlapping_hits() {
        for literals in [
            [b"alpha!omega!".as_slice(), b"alpha!", b"omega!"],
            [b"alpha!".as_slice(), b"alpha!omega!", b"omega!"],
        ] {
            let branches = literals.map(|literal| DeterministicPhraseBranch {
                literal,
                whitespace_min: 0,
                whitespace_unbounded: false,
            });
            let set = DeterministicPhraseSet::new([b'a', b'o'], &branches);
            assert!(set.common_finders.is_some());
            let pattern = literals
                .iter()
                .map(|literal| core::str::from_utf8(literal).unwrap())
                .collect::<Vec<_>>()
                .join("|");
            let reference = regex::Regex::new(&pattern).unwrap();
            for haystack in ["alpha!omega!", "alpha!omega!omega!", "omega!alpha!omega!"] {
                assert_eq!(
                    count_deterministic_phrases(
                        haystack.as_bytes(),
                        &set,
                        char::is_whitespace,
                        |_, _| true,
                        |_, _| true,
                    ),
                    reference.find_iter(haystack).count(),
                    "{pattern}: {haystack}",
                );
            }
        }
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
    fn substring_find_offsets() {
        // bytes: x x b c b c  -> "bc" at 2 and 4.
        let s = Substring::new(b"bc");
        assert_eq!(s.find(b"xxbcbc", 0), Some(2));
        // Starting past the first hit returns the next absolute offset.
        assert_eq!(s.find(b"xxbcbc", 3), Some(4));
        assert_eq!(s.find(b"xxbcbc", 4), Some(4));
        // No occurrence.
        assert_eq!(s.find(b"zzzz", 0), None);
        // `from` past the end returns `None` (not a panic).
        assert_eq!(s.find(b"ab", 5), None);
    }

    #[test]
    fn substring_find_empty_needle_at_end() {
        // Empty needle matches at every position including the end; the only
        // input distinguishing `> len` from `>= len`.
        let s = Substring::new(b"");
        assert_eq!(s.find(b"ab", 2), Some(2));
        assert_eq!(s.find(b"ab", 0), Some(0));
    }

    #[test]
    fn explicit_probe_find_falls_back_for_dense_candidates() {
        let substring = Substring::new(b"G_");
        assert_eq!(
            substring.find_with_byte_probe(b"_x_x_x_x_x G_VALID", 0, b'_', 1),
            Some(11)
        );
        assert_eq!(
            substring.find_with_byte_probe(b"aaaaaaaa G_VALID", 0, b'_', 1),
            Some(9)
        );
    }

    #[test]
    fn substring_count_is_non_overlapping() {
        assert_eq!(Substring::new(b"aa").count(b"aaaaa", 2), 2);
        assert_eq!(Substring::new(b"a").count(b"banana", 1), 3);
        assert_eq!(Substring::new(b"xyz").count(b"abc", 3), 0);
    }

    #[test]
    fn substring_probed_count_adapts_to_candidate_density() {
        let literal = b"DEVICE_DT_INST_DEFINE";
        let substring = Substring::new(literal);
        let sparse = [
            b"xxxx".as_slice(),
            literal.as_slice(),
            b"xxxx".as_slice(),
            literal.as_slice(),
        ]
        .concat();
        assert_eq!(substring.count_with_probe(&sparse, literal.len()), 2);

        let dense = [b"x".repeat(2_048), literal.to_vec(), literal.to_vec()].concat();
        assert_eq!(substring.count_with_probe(&dense, literal.len()), 2);

        let literal = b"already being monitored";
        let substring = Substring::new(literal);
        let late_dense_probe = [
            b"x".repeat(4_096),
            b"monitored".to_vec(),
            b"y".repeat(4_096),
        ]
        .concat();
        assert_eq!(
            substring.count_with_probe(&late_dense_probe, literal.len()),
            0
        );

        let russian = "Шерлок Холмс".as_bytes();
        let substring = Substring::new(russian);
        let mut utf8_lead_dense = vec![0xd0; 4_096];
        utf8_lead_dense.extend_from_slice(russian);
        utf8_lead_dense.push(0xff);
        utf8_lead_dense.extend_from_slice(russian);
        assert_eq!(
            substring.count_with_probe(&utf8_lead_dense, russian.len()),
            2
        );

        let chinese = "夏洛克·福尔摩斯".as_bytes();
        let substring = Substring::new(chinese);
        let mut utf8_lead_dense = vec![0xe5; 4_096];
        utf8_lead_dense.extend_from_slice(chinese);
        utf8_lead_dense.extend_from_slice(chinese);
        assert_eq!(
            substring.count_with_probe(&utf8_lead_dense, chinese.len()),
            2
        );
    }

    #[test]
    fn sampled_probe_uses_bounded_histogram_counts_and_stable_ties() {
        const ASCII: &[u8] = b"ABCDEFGHIJKLMNOPQRST";
        assert_eq!(sampled_probe(ASCII, b""), Some((b'A', 0, 0)));

        let dense_ascii = ASCII.repeat(32);
        assert_eq!(sampled_probe(ASCII, &dense_ascii), Some((b'A', 0, 5)));
        let mut haystack = dense_ascii.repeat(2);
        haystack.extend_from_slice(ASCII);
        assert_eq!(
            Substring::new(ASCII).count_with_probe(&haystack, ASCII.len()),
            65
        );

        const BYTES: &[u8] = &[
            0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d,
            0x8e, 0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b,
            0x9c, 0x9d, 0x9e, 0x9f,
        ];
        assert_eq!(sampled_probe(BYTES, &[0x80; 512]), Some((0x81, 1, 0)));

        let dense_bytes = BYTES.repeat(32);
        assert_eq!(sampled_probe(BYTES, &dense_bytes), Some((0x80, 0, 5)));
        assert_eq!(
            Substring::new(BYTES).count_with_probe(&dense_bytes, BYTES.len()),
            32
        );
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
    fn contains_byte_finds_presence_and_absence() {
        assert!(contains_byte(b"abc", 0, b'b'));
        assert!(!contains_byte(b"abc", 2, b'b'));
        assert!(!contains_byte(b"abc", 0, b'x'));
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
