//! Candidate bytes that turn to a pair scan when dense: [`PairedByteCandidates`].

use super::byte_set::{FixedByteSetMatches, FixedByteSetScanner, find_byte_set};

/// The fewest searches before candidates may count as dense.
const DENSE_MIN_SEARCHES: usize = 8;

/// Candidates count as dense once the searches average at most this many
/// bytes apart.
const DENSE_SEARCH_SPACING: usize = 128;

/// Finds candidate bytes one search at a time.
///
/// Each search for a lone candidate byte pays a call, and a verification
/// usually follows, so a byte that recurs every few dozen bytes costs far more
/// than a vector scan. Once searches prove dense, this switches to a stream of
/// `pairs` openers: the byte before each candidate together with the candidate
/// byte, which together recur much less often than either byte alone.
///
/// After the switch, a result is the byte after an opener, which need not be a
/// candidate byte, so callers must test the byte at every result.
#[doc(hidden)]
#[derive(Debug)]
pub struct PairedByteCandidates<'a, const M: usize, const N: usize> {
    bytes: &'a [u8],
    candidates: &'a [u8; M],
    pairs: fn() -> &'static FixedByteSetScanner<N>,
    searches: usize,
    entry: Option<usize>,
    stream: Option<FixedByteSetMatches<'a, N>>,
}

impl<'a, const M: usize, const N: usize> PairedByteCandidates<'a, M, N> {
    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Search `bytes` for `candidates`, with `pairs` producing a scanner whose
    /// openers include the byte before every candidate that can match.
    #[inline(always)]
    #[must_use]
    pub fn new(
        bytes: &'a [u8],
        candidates: &'a [u8; M],
        pairs: fn() -> &'static FixedByteSetScanner<N>,
    ) -> Self {
        Self {
            bytes,
            candidates,
            pairs,
            searches: 0,
            entry: None,
            stream: None,
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The first candidate at or after `from`.
    #[inline(always)]
    pub fn find(&mut self, from: usize) -> Option<usize> {
        if self.stream.is_some() {
            return self.find_paired(from);
        }
        self.searches += 1;
        let entry = *self.entry.get_or_insert(from);
        if self.searches >= DENSE_MIN_SEARCHES
            && self.searches.saturating_mul(DENSE_SEARCH_SPACING) >= from.saturating_sub(entry)
        {
            self.stream = Some((self.pairs)().matches(self.bytes));
            return self.find_paired(from);
        }
        find_byte_set(self.bytes, from, self.candidates)
    }

    #[inline(never)]
    fn find_paired(&mut self, from: usize) -> Option<usize> {
        let stream = self.stream.as_mut()?;
        let opener = from.saturating_sub(1);
        if opener < FixedByteSetMatches::position(stream) {
            *stream = (self.pairs)().matches(self.bytes);
        }
        stream.advance_to(opener);
        stream
            .map(|opener| opener + 1)
            .find(|&candidate| candidate >= from && candidate < self.bytes.len())
    }
}

#[cfg(test)]
mod tests {
    use super::PairedByteCandidates;
    use crate::OnceLock;
    use crate::helpers::simd::FixedByteSetScanner;
    use alloc::vec::Vec;

    fn pairs() -> &'static FixedByteSetScanner<3> {
        static PAIRS: OnceLock<FixedByteSetScanner<3>> = OnceLock::new();
        PAIRS.get_or_init(|| {
            FixedByteSetScanner::new_with_required_seconds([b'/', b'+', b'e'], [b'j', b'j', b'_'])
        })
    }

    /// Every candidate that an opener precedes comes back, including after a
    /// caller resumes before results it already consumed.
    #[test]
    fn paired_candidates_keep_every_preceded_candidate() {
        let mut mixed = b"jjjj".repeat(100);
        mixed.extend_from_slice(b"/j+je_ex");
        mixed.extend(b"j".repeat(300));
        mixed.extend_from_slice(b"+j");
        let haystacks = [
            b"json".repeat(2_048),
            b"/json+json".repeat(300),
            b"e_j_".repeat(500),
            mixed,
        ];
        for haystack in &haystacks {
            let preceded = |at: usize| {
                at > 0
                    && matches!(
                        (haystack[at - 1], haystack[at]),
                        (b'/' | b'+', b'j') | (b'e', b'_')
                    )
            };
            for revisit_every in [1, 7, 300] {
                let mut finder = PairedByteCandidates::new(haystack, b"j_", pairs);
                let mut found: Vec<usize> = Vec::new();
                let (mut from, mut searches) = (0, 0);
                while let Some(candidate) = finder.find(from) {
                    assert!(candidate >= from);
                    searches += 1;
                    if preceded(candidate) && found.last().is_none_or(|&last| candidate > last) {
                        found.push(candidate);
                    }
                    from = if searches % revisit_every == 0 {
                        (from + 1).max(candidate.saturating_sub(3))
                    } else {
                        candidate + 1
                    };
                }
                let expected = (0..haystack.len())
                    .filter(|&at| preceded(at))
                    .collect::<Vec<_>>();
                assert_eq!(found, expected, "revisit every {revisit_every}");
            }
        }
    }
}
