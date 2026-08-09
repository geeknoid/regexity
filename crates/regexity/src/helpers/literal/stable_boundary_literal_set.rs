use super::{FoldedBoundaryLiteralSet, count_boundary_literals, count_folded_boundary_literals};
use alloc::boxed::Box;
use alloc::vec::Vec;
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

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn is_word(byte: u8) -> bool {
        byte.is_ascii_alphanumeric() || byte == b'_'
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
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
            true,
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
    word_start: bool,
    end_boundary: fn(&[u8], usize) -> bool,
    utf8: bool,
) -> usize {
    count_folded_boundary_literals(
        bytes,
        &set.set,
        start_boundary,
        word_start,
        end_boundary,
        utf8,
    )
}
