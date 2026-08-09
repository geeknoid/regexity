//! Fixed-prefix candidates that turn to a probe stream when dense:
//! [`PrefixCandidates`].

use super::Substring;
use crate::helpers::simd::FixedByteSetMatches;

/// The fewest searches before candidates may count as dense.
const DENSE_MIN_SEARCHES: usize = 8;

/// Candidates count as dense once the searches average at most this many
/// bytes apart.
const DENSE_SEARCH_SPACING: usize = 128;

/// Finds a fixed prefix one search at a time.
///
/// Each search pays a call and a setup, which a prefix that recurs every few
/// bytes cannot repay. Once searches prove dense, the candidates come from a
/// vector stream of the prefix's probe byte instead, which keeps each block's
/// hits between searches, and each hit is compared in place.
#[derive(Debug)]
pub(super) struct PrefixCandidates<'a> {
    bytes: &'a [u8],
    /// The prefix's finder, or its only byte.
    finder: Result<&'a Substring, u8>,
    searches: usize,
    entry: usize,
    stream: Option<(FixedByteSetMatches<'a, 1>, usize)>,
}

impl<'a> PrefixCandidates<'a> {
    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Search `bytes` for `prefix`, building its finder on first use.
    #[inline(always)]
    pub(super) fn new(
        bytes: &'a [u8],
        prefix: &'static [u8],
        finder: &'a crate::OnceLock<Substring>,
    ) -> Self {
        let finder = match prefix {
            [byte] => Err(*byte),
            _ => Ok(finder.get_or_init(|| Substring::new_fixed_prefix(prefix))),
        };
        Self::from_finder(bytes, finder)
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Search `bytes` with a built finder.
    #[inline(always)]
    pub(super) fn with_finder(bytes: &'a [u8], finder: &'a Substring) -> Self {
        Self::from_finder(bytes, Ok(finder))
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn from_finder(bytes: &'a [u8], finder: Result<&'a Substring, u8>) -> Self {
        Self {
            bytes,
            finder,
            searches: 0,
            entry: 0,
            stream: None,
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The first prefix start at or after `from`.
    #[inline(always)]
    pub(super) fn find(&mut self, from: usize) -> Option<usize> {
        if self.stream.is_some() {
            return self.find_streamed(from);
        }
        let finder = match self.finder {
            Ok(finder) => finder,
            Err(byte) => {
                return crate::helpers::simd::memchr(byte, self.bytes.get(from..)?)
                    .map(|offset| from + offset);
            }
        };
        if self.searches == 0 {
            self.entry = from;
        }
        self.searches += 1;
        if self.searches >= DENSE_MIN_SEARCHES
            && self.searches.saturating_mul(DENSE_SEARCH_SPACING) >= from.saturating_sub(self.entry)
            && let Some((scanner, offset)) = finder.probe_stream()
        {
            self.stream = Some((scanner.matches(self.bytes), offset));
            return self.find_streamed(from);
        }
        finder.find_with_probe(self.bytes, from)
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn find_streamed(&mut self, from: usize) -> Option<usize> {
        let finder = self.finder.ok()?;
        let (stream, offset) = self.stream.as_mut()?;
        let offset = *offset;
        let probe_from = from.checked_add(offset)?;
        if probe_from < FixedByteSetMatches::position(stream) {
            let (scanner, _) = finder.probe_stream()?;
            *stream = scanner.matches(self.bytes);
        }
        stream.advance_to(probe_from);
        // A plain loop stays inline, where `find` would outline a fold call
        // for every candidate.
        loop {
            let start = stream.next()? - offset;
            if finder.matches_at(self.bytes, start) {
                return Some(start);
            }
        }
    }
}
