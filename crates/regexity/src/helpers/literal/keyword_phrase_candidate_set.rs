use super::scan_to;
use super::substring::{ShortCompare, short_equal};
use crate::helpers::ByteClass;
use alloc::boxed::Box;
use alloc::vec::Vec;
#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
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
                    .filter(|value| short_equal(value, literal))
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
                            .filter(|value| short_equal(value, literal))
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
        let end = if final_literal.is_empty() {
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
        } else {
            let Some(end) = bytes
                .get(at..at + final_literal.len())
                .filter(|value| short_equal(value, final_literal))
                .map(|_| at + final_literal.len())
            else {
                state.reject_byte(start);
                continue;
            };
            end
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
    /// Short exact keywords with a required following-byte filter.
    AsciiShort {
        first: ByteClass,
        next: ByteClass,
        literals: Vec<Box<str>>,
        follow_mask: u128,
        follow_high: bool,
        exact_pairs: Option<super::LiteralSet>,
    },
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
        /// A printable ASCII byte in every literal but in no lead, with its
        /// offset in each literal, probed once the leads turn out dense.
        shared: Option<(u8, Box<[usize]>)>,
    },
}

impl KeywordPhraseCandidateSet {
    /// Build prefix-free one- or two-byte ASCII keywords with a required continuation.
    #[doc(hidden)]
    #[must_use]
    pub fn new_short(literals: &[&str], follow_mask: u128, follow_high: bool) -> Self {
        assert!(
            !literals.is_empty()
                && literals
                    .iter()
                    .all(|literal| (1..=2).contains(&literal.len()) && literal.is_ascii()),
            "short keywords must contain one or two ASCII bytes",
        );
        let mut first = 0u128;
        let mut next = 0u128;
        let mut high = 0u128;
        for literal in literals {
            first |= 1u128 << literal.as_bytes()[0];
            if let Some(&second) = literal.as_bytes().get(1) {
                next |= 1u128 << second;
            } else {
                next |= follow_mask;
                if follow_high {
                    high = u128::MAX;
                }
            }
        }
        Self::AsciiShort {
            first: ByteClass::new(first, 0),
            next: ByteClass::new(next, high),
            literals: literals.iter().map(|literal| Box::from(*literal)).collect(),
            follow_mask,
            follow_high,
            exact_pairs: literals
                .iter()
                .all(|literal| literal.len() == 2)
                .then(|| super::LiteralSet::new(literals, false)),
        }
    }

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
        let shared = (!literals.is_empty())
            .then(|| {
                (b'!'..=b'~')
                    .filter(|byte| {
                        !first.contains(byte)
                            && literals.iter().all(|literal| literal.contains(byte))
                    })
                    .min_by_key(|byte| {
                        (
                            !byte.is_ascii_punctuation(),
                            !byte.is_ascii_digit(),
                            !byte.is_ascii_uppercase(),
                        )
                    })
            })
            .flatten()
            .map(|byte| {
                let offsets = literals
                    .iter()
                    .filter_map(|literal| literal.iter().rposition(|&value| value == byte))
                    .collect();
                (byte, offsets)
            });
        Self::Utf8Literals {
            leads: first,
            seconds: second,
            literals: literals
                .iter()
                .map(|literal| literal.to_vec().into_boxed_slice())
                .collect(),
            shared,
        }
    }

    /// Whether the search crosses candidate-free text at byte-probe speed.
    fn probes_rare_bytes(&self) -> bool {
        match self {
            Self::Literal(set) => set.probes_rare_bytes(),
            Self::CiTeddy(set) => set.probes_rare_bytes(),
            Self::Utf8Literals { leads, .. } => leads.len() <= 3,
            Self::AsciiShort { .. }
            | Self::Fixed { .. }
            | Self::AdaptiveTeddy(_)
            | Self::Folded(_) => false,
        }
    }

    #[inline]
    fn find_short_where(
        &self,
        bytes: &[u8],
        from: usize,
        mut accept: impl FnMut((usize, usize, usize)) -> bool,
    ) -> Option<(usize, usize, usize)> {
        let Self::AsciiShort {
            first,
            next,
            literals,
            follow_mask,
            follow_high,
            exact_pairs,
        } = self
        else {
            unreachable!("short confirmation requires short keyword candidates");
        };
        let at_start = |start: usize| {
            literals.iter().enumerate().find_map(|(pattern, literal)| {
                let literal = literal.as_bytes();
                let end = start + literal.len();
                ((bytes.get(start) == literal.first()
                    && (literal.len() == 1 || bytes.get(start + 1) == literal.get(1)))
                    && bytes.get(end).is_some_and(|&byte| {
                        if byte < 0x80 {
                            (follow_mask >> byte) & 1 != 0
                        } else {
                            *follow_high
                        }
                    }))
                .then_some((start, end, pattern))
            })
        };
        if first.contains(*bytes.get(from)?)
            && let Some(found) = at_start(from)
            && accept(found)
        {
            return Some(found);
        }
        let mut search_from = from + 1;
        if let Some(pairs) = exact_pairs {
            let sparse_start = search_from;
            let mut misses = 0usize;
            loop {
                let (start, _, _) = pairs.find_pattern(bytes, search_from)?;
                if let Some(found) = at_start(start)
                    && accept(found)
                {
                    return Some(found);
                }
                search_from = start + 1;
                misses += 1;
                if misses >= 2 && misses > (search_from - sparse_start) / 128 {
                    break;
                }
            }
        }
        let mut found = None;
        first.find_adjacent_where(next, bytes, search_from, |start| {
            found = at_start(start).filter(|&candidate| accept(candidate));
            found.is_some()
        })?;
        found
    }

    #[inline]
    fn find(&self, bytes: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        match self {
            Self::AsciiShort { .. } => self.find_short_where(bytes, from, |_| true),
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
                            && ((!case_insensitive
                                && short_equal(&bytes[start..end], literal.as_bytes()))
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
                shared,
            } => {
                let mut at = from;
                let mut misses = 0;
                let mut window = from;
                loop {
                    let relative = match leads.as_slice() {
                        [first] => crate::helpers::simd::memchr(*first, bytes.get(at..)?),
                        [first, second] => {
                            crate::helpers::simd::memchr2(*first, *second, bytes.get(at..)?)
                        }
                        [first, second, third] => {
                            crate::helpers::simd::memchr3(*first, *second, *third, bytes.get(at..)?)
                        }
                        _ => bytes
                            .get(at..)?
                            .iter()
                            .position(|byte| leads.contains(byte)),
                    }?;
                    let start = at + relative;
                    if bytes
                        .get(start + 1)
                        .is_some_and(|byte| seconds.contains(byte))
                        && let Some((pattern, literal)) = literals
                            .iter()
                            .enumerate()
                            .find(|(_, literal)| bytes[start..].starts_with_short(literal))
                    {
                        return Some((start, start + literal.len(), pattern));
                    }
                    at = start + 1;
                    misses += 1;
                    // Sixteen failed leads within 2 KiB mark the leads as
                    // dense; the shared byte then filters the rest.
                    if misses == 16 {
                        if let Some((byte, offsets)) = shared
                            && start - window < 2_048
                        {
                            return find_shared_probe(bytes, at, *byte, offsets, literals);
                        }
                        misses = 0;
                        window = start;
                    }
                }
            }
        }
    }
}

/// Find the leftmost literal start at or after `from` by probing a byte that
/// sits at `offsets[i]` in `literals[i]`, then report the first literal in
/// priority order that starts there.
fn find_shared_probe(
    bytes: &[u8],
    from: usize,
    byte: u8,
    offsets: &[usize],
    literals: &[Box<[u8]>],
) -> Option<(usize, usize, usize)> {
    let min_offset = offsets.iter().copied().min()?;
    let max_offset = offsets.iter().copied().max()?;
    let mut probe = from + min_offset;
    let mut limit = bytes.len();
    let mut best: Option<usize> = None;
    while probe < limit {
        let Some(relative) = crate::helpers::simd::memchr(byte, &bytes[probe..limit]) else {
            break;
        };
        let hit = probe + relative;
        for (literal, &offset) in literals.iter().zip(offsets) {
            if let Some(start) = hit.checked_sub(offset)
                && start >= from
                && best.is_none_or(|best| start < best)
                && bytes[start..].starts_with_short(literal)
            {
                best = Some(start);
            }
        }
        // A start before `best` has its probe byte before `best + max_offset`.
        if let Some(best) = best {
            limit = limit.min(best + max_offset);
        }
        probe = hit + 1;
    }
    let start = best?;
    literals
        .iter()
        .enumerate()
        .find(|(_, literal)| bytes[start..].starts_with_short(literal))
        .map(|(pattern, literal)| (start, start + literal.len(), pattern))
}

/// One ordered branch in a deterministic keyword phrase.
#[doc(hidden)]
#[derive(Debug)]
pub struct KeywordPhraseBranch<'a> {
    /// Fields in matching order.
    pub pieces: &'a [KeywordPhrasePiece<'a>],
    /// Candidate-set indexes that can select this branch.
    pub first_patterns: &'a [usize],
    /// Whether a candidate of one of `first_patterns` ends exactly where the
    /// first piece would. This holds when the candidates match exactly and no
    /// first-piece literal is a proper prefix of another, so the piece needs
    /// no second check.
    pub first_exact: bool,
}

#[expect(
    clippy::too_many_arguments,
    reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Count branch-specific keyword phrases from compact first-keyword candidates.
#[doc(hidden)]
#[inline(never)]
#[must_use]
pub fn count_keyword_phrase_sequences(
    bytes: &[u8],
    candidates: &KeywordPhraseCandidateSet,
    branches: &[KeywordPhraseBranch<'_>],
    follow_class: Option<(u128, bool)>,
    whitespace: impl Fn(char) -> bool,
    class: impl Fn(char) -> bool,
    start_boundary: impl Fn(&[u8], usize) -> bool,
    word_start: bool,
    end_boundary: impl Fn(&[u8], usize) -> bool,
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
                .is_some_and(|value| short_equal(value, literal))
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

    if matches!(candidates, KeywordPhraseCandidateSet::AsciiShort { .. })
        && let [branch] = branches
        && branch.first_exact
        && let [
            KeywordPhrasePiece::Literals {
                case_insensitive: false,
                ..
            },
            KeywordPhrasePiece::ClassRun { min, max },
        ] = branch.pieces
        && min == max
        && (1..=16).contains(min)
    {
        let mut count = 0usize;
        let mut from = 0usize;
        let mut accepted_end = 0usize;
        let mut rejected_boundary = false;
        let mut word_runs = WordRunSkip::new(word_start, true, candidates.probes_rare_bytes());
        while let Some((start, _, _)) =
            candidates.find_short_where(bytes, from, |(start, first_end, pattern)| {
                rejected_boundary = !start_boundary(bytes, start);
                if rejected_boundary {
                    return true;
                }
                let mut at = first_end;
                for _ in 0..*min {
                    if at >= bytes.len() {
                        return false;
                    }
                    let (character, width) = crate::helpers::decode_char(bytes, at);
                    if !class(character) {
                        return false;
                    }
                    at += width;
                }
                if branch.first_patterns.contains(&pattern) && end_boundary(bytes, at) {
                    accepted_end = at;
                    return true;
                }
                false
            })
        {
            if rejected_boundary {
                from = word_runs.next(bytes, start);
            } else {
                count += 1;
                from = accepted_end;
            }
        }
        return count;
    }

    if !word_start
        && matches!(candidates, KeywordPhraseCandidateSet::AsciiShort { .. })
        && let [branch] = branches
        && branch.first_exact
        && let [
            KeywordPhrasePiece::Literals {
                case_insensitive: false,
                ..
            },
            KeywordPhrasePiece::Whitespace { min },
            KeywordPhrasePiece::Literals {
                values: last,
                case_insensitive: false,
            },
        ] = branch.pieces
        && *min <= 1
    {
        let last_first_mask = last
            .iter()
            .try_fold(0u128, |mask, literal| {
                literal
                    .first()
                    .filter(|byte| byte.is_ascii())
                    .map(|&byte| mask | (1 << byte))
            })
            .unwrap_or(u128::MAX);
        let mut count = 0usize;
        let mut from = 0usize;
        let mut accepted_end = 0usize;
        while candidates
            .find_short_where(bytes, from, |(start, first_end, pattern)| {
                if !start_boundary(bytes, start) {
                    return false;
                }
                let mut at = first_end;
                while at < bytes.len() {
                    let (character, width) = crate::helpers::decode_char(bytes, at);
                    if !whitespace(character) {
                        break;
                    }
                    at += width;
                }
                if *min != 0 && at == first_end {
                    return false;
                }
                if bytes
                    .get(at)
                    .is_some_and(|&byte| byte < 0x80 && (last_first_mask >> byte) & 1 == 0)
                    || !branch.first_patterns.contains(&pattern)
                {
                    return false;
                }
                if let Some(end) = last
                    .iter()
                    .find_map(|literal| literal_end(bytes, at, literal, false))
                    && end_boundary(bytes, end)
                {
                    accepted_end = end;
                    return true;
                }
                false
            })
            .is_some()
        {
            count += 1;
            from = accepted_end;
        }
        return count;
    }

    let mut count = 0usize;
    let mut from = 0usize;
    let mut word_runs = WordRunSkip::new(word_start, true, candidates.probes_rare_bytes());
    while let Some((start, candidate_end, candidate_pattern)) = candidates.find(bytes, from) {
        if !start_boundary(bytes, start) {
            from = word_runs.next(bytes, start);
            continue;
        }
        if candidate_pattern != usize::MAX
            && let Some((mask, include_high)) = follow_class
            && !bytes.get(candidate_end).is_some_and(|&byte| {
                if byte < 0x80 {
                    (mask >> byte) & 1 != 0
                } else {
                    include_high
                }
            })
        {
            from = start + crate::helpers::decode_char(bytes, start).1;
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
                            if *case_insensitive || branch.first_exact {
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

/// Bytes outside the ASCII word class, which every dialect's word class holds.
static NOT_ASCII_WORD: ByteClass = ByteClass::new(
    !((0x03ff_u128 << b'0')
        | (0x03ff_ffff_u128 << b'A')
        | (0x03ff_ffff_u128 << b'a')
        | (1_u128 << b'_')),
    u128::MAX,
);

/// The first candidate from `find` at or after `start` that is not strictly
/// inside a run of ASCII word bytes.
///
/// No word-boundary flavor (`\b`, `\<`, `\>`) holds between two ASCII word
/// bytes in any dialect. So when every match starts at such a boundary, a
/// candidate inside a run skips the rest of the run in one class scan instead
/// of failing at each candidate the run holds.
///
/// With `windowed`, the skip scans one window at a time, for a `find` that
/// crosses a long run with few candidates faster than a class scan does. A
/// skip that stops at its window's end doubles the next window, so a long run
/// full of candidates still costs few scans. The windows never overlap, so the
/// bytes scanned stay linear in the input. Without it, the skip scans to the
/// end of the run, for a `find` slower than a class scan.
#[doc(hidden)]
#[inline(always)]
pub fn skip_word_run_candidates(
    bytes: &[u8],
    mut start: usize,
    windowed: bool,
    find: impl Fn(&[u8], usize) -> Option<usize>,
) -> Option<usize> {
    const FIRST_WINDOW: usize = 64;
    let first_window = if windowed { FIRST_WINDOW } else { usize::MAX };
    let mut window = first_window;
    loop {
        let candidate = find(bytes, start)?;
        if candidate == 0
            || NOT_ASCII_WORD.contains(bytes[candidate - 1])
            || bytes
                .get(candidate)
                .is_none_or(|&byte| NOT_ASCII_WORD.contains(byte))
        {
            return Some(candidate);
        }
        start = match bytes.get(candidate + 1) {
            Some(&byte) if !NOT_ASCII_WORD.contains(byte) => {
                let limit = bytes.len().min((candidate + 2).saturating_add(window));
                if let Some(end) = NOT_ASCII_WORD.find(&bytes[..limit], candidate + 2) {
                    window = first_window;
                    end
                } else {
                    window = window.saturating_mul(2);
                    limit
                }
            }
            _ => candidate + 1,
        };
    }
}

/// The end of the run of ASCII word bytes that starts at `at`, or `at` when
/// the byte there is not one.
///
/// No word-boundary flavor holds strictly inside such a run, so a scan for the
/// next boundary may resume here.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn ascii_word_run_end(bytes: &[u8], at: usize) -> usize {
    match bytes.get(at) {
        Some(&byte) if !NOT_ASCII_WORD.contains(byte) => {
            NOT_ASCII_WORD.find(bytes, at + 1).unwrap_or(bytes.len())
        }
        _ => at,
    }
}

/// Where a match may next start after a start failed its boundary.
///
/// A `word_start` boundary is a word-boundary flavor (`\b`, `\<`, `\>`), and
/// none of those holds strictly inside a run of ASCII word bytes, because
/// every dialect counts those bytes as word characters. So the search resumes
/// at the end of the run containing the failed start. Any other boundary
/// resumes at the next character.
///
/// A candidate finder that probes rare bytes crosses a long run with no
/// candidates in it faster than a class scan does. With such a finder the run
/// is scanned one window at a time and a skip stops at the window's end. A skip
/// that stops there and is followed by another failed start in the same run
/// doubles the window, so a long run full of candidates is still crossed in a
/// few scans. With a slower finder the whole run is scanned at once.
#[derive(Debug)]
#[doc(hidden)]
pub struct WordRunSkip {
    word_start: bool,
    utf8: bool,
    window: usize,
    /// The window end at which the previous skip stopped inside a run.
    truncated_at: usize,
}

impl WordRunSkip {
    const FIRST_WINDOW: usize = 64;

    #[must_use]
    pub const fn new(word_start: bool, utf8: bool, windowed: bool) -> Self {
        Self {
            word_start,
            utf8,
            window: if windowed {
                Self::FIRST_WINDOW
            } else {
                usize::MAX
            },
            truncated_at: usize::MAX,
        }
    }

    #[inline]
    #[must_use]
    pub fn next(&mut self, bytes: &[u8], start: usize) -> usize {
        if self.word_start {
            if self.window == usize::MAX {
                // Unwindowed: the whole run is scanned below.
            } else if start >= self.truncated_at
                && start - self.truncated_at <= self.window
                && NOT_ASCII_WORD
                    .find(&bytes[..start], self.truncated_at)
                    .is_none()
            {
                self.window = self.window.saturating_mul(2);
            } else {
                self.window = Self::FIRST_WINDOW;
            }
            let limit = start.saturating_add(self.window).min(bytes.len());
            let end = NOT_ASCII_WORD.find(&bytes[..limit], start);
            self.truncated_at = if end.is_none() && limit < bytes.len() {
                limit
            } else {
                usize::MAX
            };
            let end = end.unwrap_or(limit);
            if end > start {
                return end;
            }
        }
        if self.utf8 {
            start + crate::helpers::decode_char(bytes, start).1
        } else {
            start + 1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{KeywordPhraseCandidateSet, WordRunSkip, skip_word_run_candidates};
    use crate::helpers::literal::substring::ShortCompare;

    #[test]
    fn short_keyword_candidates_match_a_contextual_literal_search() {
        for literals in [&["ax", "q"][..], &["ax", "qq"][..], &["ax", "qq", "az"][..]] {
            let mask = (1u128 << b'a') | (1u128 << b'q') | (1u128 << b' ');
            for high in [false, true] {
                let candidates = KeywordPhraseCandidateSet::new_short(literals, mask, high);
                for text in [
                    "",
                    "q",
                    "ax",
                    "qax axq qq axax",
                    "aqqxaxaxqzzq",
                    "q\u{2003}axq\u{3000}q",
                    &alloc::format!("{} q axq", "qz pz az axz ".repeat(128)),
                ] {
                    let bytes = text.as_bytes();
                    let reference = |from: usize, keep: usize| {
                        (from.max(keep)..bytes.len()).find_map(|start| {
                            literals.iter().enumerate().find_map(|(pattern, literal)| {
                                let end = start + literal.len();
                                (bytes[start..].starts_with(literal.as_bytes())
                                    && bytes.get(end).is_some_and(|&byte| {
                                        if byte < 0x80 {
                                            (mask >> byte) & 1 != 0
                                        } else {
                                            high
                                        }
                                    }))
                                .then_some((start, end, pattern))
                            })
                        })
                    };
                    for from in (0..=bytes.len() + 1).chain(core::iter::once(usize::MAX)) {
                        assert_eq!(
                            candidates.find(bytes, from),
                            reference(from, 0),
                            "{text:?} {from}",
                        );
                    }
                    for from in [
                        0,
                        1,
                        bytes.len() / 2,
                        bytes.len(),
                        bytes.len() + 1,
                        usize::MAX,
                    ] {
                        for keep in [0, bytes.len() / 2, bytes.len()] {
                            assert_eq!(
                                candidates
                                    .find_short_where(bytes, from, |(start, _, _)| start >= keep),
                                reference(from, keep),
                                "{text:?} {from} {keep}",
                            );
                        }
                    }
                }
            }
        }
    }

    fn next_word_start(bytes: &[u8], start: usize, word_start: bool, utf8: bool) -> usize {
        WordRunSkip::new(word_start, utf8, false).next(bytes, start)
    }

    #[test]
    fn word_run_skip_crosses_ascii_word_runs_only_for_word_boundaries() {
        let bytes = "ab_9 \u{e9}x".as_bytes();
        assert_eq!(next_word_start(bytes, 0, true, true), 4);
        assert_eq!(next_word_start(bytes, 1, true, true), 4);
        assert_eq!(next_word_start(bytes, 0, false, true), 1);
        assert_eq!(next_word_start(bytes, 4, true, true), 5);
        assert_eq!(next_word_start(bytes, 5, true, true), 7);
        assert_eq!(next_word_start(bytes, 5, true, false), 6);
        assert_eq!(next_word_start(b"abc", 1, true, true), 3);
    }

    #[test]
    fn word_run_skip_grows_its_window_only_inside_one_long_run() {
        let mut long = [b'w'; 400];
        long[300] = b' ';
        assert_eq!(next_word_start(&long, 10, true, true), 300);
        let mut skip = WordRunSkip::new(true, true, true);
        assert_eq!(skip.next(&long, 10), 74);
        assert_eq!(skip.next(&long, 80), 208);
        assert_eq!(skip.next(&long, 210), 300);
        assert_eq!(skip.next(&long, 305), 369);
        let mut skip = WordRunSkip::new(true, true, true);
        assert_eq!(skip.next(&long, 250), 300);
        assert_eq!(skip.next(&long, 350), 400);
    }

    #[test]
    fn utf8_literals_find_the_leftmost_priority_literal_when_leads_turn_dense() {
        let literals: [&[u8]; 3] = [b"TV-", "\u{422}\u{412}-".as_bytes(), b"TV-x"];
        let set = KeywordPhraseCandidateSet::new_utf8(&literals);
        let naive = |bytes: &[u8], from: usize| {
            (from..bytes.len()).find_map(|start| {
                literals
                    .iter()
                    .position(|literal| bytes[start..].starts_with_short(literal))
                    .map(|pattern| (start, start + literals[pattern].len(), pattern))
            })
        };
        for filler in ["TV", "\u{422}\u{412}", "T\u{412}", "ab"] {
            for tail in ["", "TV-x", "\u{422}\u{412}-", "-TV-", "T\u{422}\u{412}-"] {
                let text = format!("{}{tail}{}", filler.repeat(40), filler.repeat(3));
                let bytes = text.as_bytes();
                for from in 0..bytes.len() {
                    assert_eq!(
                        set.find(bytes, from),
                        naive(bytes, from),
                        "{text:?} from {from}"
                    );
                }
            }
        }
    }

    #[test]
    fn word_run_candidates_skip_by_windows_and_find_every_boundary_candidate() {
        let naive = |bytes: &[u8], from: usize| {
            (from..bytes.len()).find(|&at| {
                bytes[at] == b'S' && (at == 0 || !bytes[at - 1].is_ascii_alphanumeric())
            })
        };
        let find = |bytes: &[u8], from: usize| {
            bytes
                .get(from..)?
                .iter()
                .position(|&b| b == b'S')
                .map(|at| from + at)
        };
        for run in [1, 63, 64, 65, 200, 1000] {
            for tail in ["", " S", "S", "xS ", "-xSx"] {
                let text = format!("{}S{}{tail}", "x".repeat(run), "y".repeat(run));
                let dense = format!("{}{tail}", "xS".repeat(run));
                for text in [text, dense] {
                    let bytes = text.as_bytes();
                    for from in 0..=bytes.len() {
                        for windowed in [false, true] {
                            assert_eq!(
                                skip_word_run_candidates(bytes, from, windowed, find),
                                naive(bytes, from),
                                "{text:?} from {from}"
                            );
                        }
                    }
                }
            }
        }
    }
}
