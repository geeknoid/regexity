//! Fixed-offset byte probes: [`ProbeScanner`].

#[cfg(target_arch = "x86_64")]
use super::backend::{Backend, chunk, load256, select_backend};

/// Finds the starts at which every probe byte sits at its offset.
///
/// The first two probes filter whole vector blocks, and the third confirms
/// the blocks that pass. A caller picks the two rarest bytes of a needle for
/// the filter and a byte far from both for the confirmation: neighbouring
/// bytes are strongly correlated, so a word repeated many times passes any
/// filter built from its own adjacent letters. When the filter still passes
/// most blocks, the search tests all three probes in every block instead.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct ProbeScanner {
    probes: [(usize, u8); 3],
    span: usize,
}

impl ProbeScanner {
    /// Build a scanner for one to three `(offset, byte)` probes.
    ///
    /// # Panics
    ///
    /// Panics if `probes` is empty or has more than three entries.
    #[must_use]
    pub const fn new(probes: &[(usize, u8)]) -> Self {
        assert!(
            !probes.is_empty() && probes.len() <= 3,
            "one to three probes"
        );
        // Absent probes repeat the first, which keeps every test three-wide.
        let mut padded = [probes[0]; 3];
        let mut span = 0;
        let mut index = 0;
        while index < probes.len() {
            padded[index] = probes[index];
            if probes[index].0 >= span {
                span = probes[index].0 + 1;
            }
            index += 1;
        }
        Self {
            probes: padded,
            span,
        }
    }

    /// Whether [`find`](Self::find) runs a vector loop on this CPU. The scalar
    /// fallback tests every start, so callers keep a faster search for it.
    #[inline]
    #[must_use]
    pub(crate) fn vectorized() -> bool {
        #[cfg(target_arch = "x86_64")]
        {
            select_backend() == Backend::Avx2
        }
        #[cfg(not(target_arch = "x86_64"))]
        {
            false
        }
    }

    /// The first start at or after `from` where every probe matches.
    #[inline]
    #[must_use]
    pub fn find(&self, haystack: &[u8], from: usize) -> Option<usize> {
        let last = haystack.len().checked_sub(self.span)?;
        if from > last {
            return None;
        }
        #[cfg(target_arch = "x86_64")]
        if last - from >= 32 && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { self.find_avx2(haystack, from, last) };
        }
        self.find_scalar(haystack, from, last)
    }

    #[inline]
    fn find_scalar(&self, haystack: &[u8], from: usize, last: usize) -> Option<usize> {
        (from..=last).find(|&start| {
            self.probes
                .iter()
                .all(|&(offset, byte)| haystack[start + offset] == byte)
        })
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
    /// Requires `last - from >= 32`, so the final overlapping block starts at
    /// or after `from`.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_avx2(&self, haystack: &[u8], from: usize, last: usize) -> Option<usize> {
        use core::arch::x86_64::*;

        let [(o0, b0), (o1, b1), (o2, b2)] = self.probes;
        let (v0, v1, v2) = (
            _mm256_set1_epi8((b0).cast_signed()),
            _mm256_set1_epi8((b1).cast_signed()),
            _mm256_set1_epi8((b2).cast_signed()),
        );
        // Each view holds the probe byte of every start `0..=last`, so a block
        // of starts reads the same range of all three, and the loop bound
        // proves the loads in bounds.
        let starts = last + 1;
        let (h0, h1, h2) = (
            haystack.get(o0..)?.get(..starts)?,
            haystack.get(o1..)?.get(..starts)?,
            haystack.get(o2..)?.get(..starts)?,
        );
        let pair = |block: usize| -> Option<__m256i> {
            let first = _mm256_cmpeq_epi8(load256(chunk::<32>(h0, block)?), v0);
            let second = _mm256_cmpeq_epi8(load256(chunk::<32>(h1, block)?), v1);
            Some(_mm256_and_si256(first, second))
        };
        let confirm = |block: usize, pair: __m256i| -> Option<u32> {
            let mask = (_mm256_movemask_epi8(pair)).cast_unsigned();
            if mask == 0 {
                return Some(0);
            }
            let third = _mm256_cmpeq_epi8(load256(chunk::<32>(h2, block)?), v2);
            Some(mask & (_mm256_movemask_epi8(third)).cast_unsigned())
        };
        // Whole 128-start windows of the views, zipped so the loop carries no
        // bounds checks. One branch per window keeps the loop cost low while
        // the filter rejects every start.
        let (windows0, _) = h0.get(from..)?.as_chunks::<128>();
        let (windows1, _) = h1.get(from..)?.as_chunks::<128>();
        let (windows2, _) = h2.get(from..)?.as_chunks::<128>();
        // When the pair passes a large share of windows that the third probe
        // then rejects, the input repeats the filter bytes, and testing all
        // three probes in every window costs less than confirming each one.
        let mut noisy = 0usize;
        let mut switch = windows0.len();
        let mut pairs = windows0.iter().zip(windows1);
        // The inner search carries only the window position; a passing window
        // recovers its index from the iterator length.
        while let Some(lanes) = pairs.find_map(|(w0, w1)| {
            let (w0, w1) = (quarters(w0), quarters(w1));
            let lane = |at: usize| {
                _mm256_and_si256(
                    _mm256_cmpeq_epi8(load256(&w0[at]), v0),
                    _mm256_cmpeq_epi8(load256(&w1[at]), v1),
                )
            };
            let lanes = [lane(0), lane(1), lane(2), lane(3)];
            let any = _mm256_or_si256(
                _mm256_or_si256(lanes[0], lanes[1]),
                _mm256_or_si256(lanes[2], lanes[3]),
            );
            (_mm256_testz_si256(any, any) == 0).then_some(lanes)
        }) {
            let scanned = windows0.len() - pairs.len();
            let window = from + (scanned - 1) * 128;
            for (at, lane) in lanes.into_iter().enumerate() {
                let block = window + at * 32;
                let mask = confirm(block, lane)?;
                if mask != 0 {
                    return Some(block + mask.trailing_zeros() as usize);
                }
            }
            noisy += 1;
            if noisy >= 4 && noisy * 8 >= scanned * 3 {
                switch = scanned;
                break;
            }
        }
        let triples = windows0[switch..]
            .iter()
            .zip(&windows1[switch..])
            .zip(&windows2[switch..]);
        for (index, ((w0, w1), w2)) in triples.enumerate() {
            let (w0, w1, w2) = (quarters(w0), quarters(w1), quarters(w2));
            let lane = |at: usize| {
                _mm256_and_si256(
                    _mm256_and_si256(
                        _mm256_cmpeq_epi8(load256(&w0[at]), v0),
                        _mm256_cmpeq_epi8(load256(&w1[at]), v1),
                    ),
                    _mm256_cmpeq_epi8(load256(&w2[at]), v2),
                )
            };
            let lanes = [lane(0), lane(1), lane(2), lane(3)];
            let any = _mm256_or_si256(
                _mm256_or_si256(lanes[0], lanes[1]),
                _mm256_or_si256(lanes[2], lanes[3]),
            );
            if _mm256_testz_si256(any, any) == 0 {
                let window = from + (switch + index) * 128;
                for (at, lane) in lanes.into_iter().enumerate() {
                    let mask = (_mm256_movemask_epi8(lane)).cast_unsigned();
                    if mask != 0 {
                        return Some(window + at * 32 + mask.trailing_zeros() as usize);
                    }
                }
            }
        }
        let mut block = from + windows0.len() * 128;
        while block + 32 <= starts {
            let mask = confirm(block, pair(block)?)?;
            if mask != 0 {
                return Some(block + mask.trailing_zeros() as usize);
            }
            block += 32;
        }
        if block >= starts {
            return None;
        }
        // One overlapping block covers the remaining starts; the shift drops
        // the starts already rejected.
        let tail = starts - 32;
        let mask = confirm(tail, pair(tail)?)? & (u32::MAX << (block - tail));
        (mask != 0).then(|| tail + mask.trailing_zeros() as usize)
    }
}

/// The four 32-byte lanes of a window; the constant length folds the checks.
#[cfg(target_arch = "x86_64")]
#[inline]
fn quarters(window: &[u8; 128]) -> &[[u8; 32]; 4] {
    let (lanes, _) = window.as_chunks::<32>();
    lanes
        .try_into()
        .expect("a 128-byte window holds four lanes")
}

#[cfg(test)]
mod tests {
    use super::ProbeScanner;
    use alloc::vec::Vec;

    fn reference(probes: &[(usize, u8)], haystack: &[u8], from: usize) -> Option<usize> {
        let span = probes
            .iter()
            .map(|&(offset, _)| offset + 1)
            .max()
            .expect("test fixture must compile or produce the expected match");
        (from..=haystack.len().checked_sub(span)?).find(|&start| {
            probes
                .iter()
                .all(|&(offset, byte)| haystack[start + offset] == byte)
        })
    }

    #[test]
    fn finds_the_same_starts_as_a_naive_scan() {
        let probe_sets: [&[(usize, u8)]; 4] = [
            &[(0, b'b'), (1, b'y'), (5, b' ')],
            &[(2, b'a')],
            &[(0, b'a'), (1, b'b')],
            &[(40, b'x'), (0, b'a'), (7, b'b')],
        ];
        let mut haystacks: Vec<Vec<u8>> = Vec::from([
            Vec::new(),
            b"bytes ".to_vec(),
            b"bytes".repeat(40),
            b"ab01_- ".repeat(30),
        ]);
        let mut mixed = b"ab".repeat(70);
        mixed.extend_from_slice(b"bytes 1-2/3");
        mixed.extend(b"x".repeat(37));
        mixed.extend_from_slice(b"bytes ");
        haystacks.push(mixed);
        let mut sparse = b"a".repeat(100);
        sparse[47] = b'x';
        sparse[54] = b'b';
        sparse[95] = b'b';
        haystacks.push(sparse);
        for probes in probe_sets {
            let scanner = ProbeScanner::new(probes);
            for haystack in &haystacks {
                for from in 0..=haystack.len() + 1 {
                    assert_eq!(
                        scanner.find(haystack, from),
                        reference(probes, haystack, from),
                        "{probes:?} from {from}"
                    );
                }
            }
        }
    }

    #[test]
    fn finds_every_position_after_the_filter_passes_every_block() {
        let probes: &[(usize, u8)] = &[(0, b'C'), (2, b'p'), (3, b'.')];
        let scanner = ProbeScanner::new(probes);
        for position in (0..2_000_usize).step_by(7).chain(1_990..1_997) {
            let mut haystack = b"Cap".repeat(700);
            haystack[position + 3] = b'.';
            for from in [0, position.saturating_sub(1), position, position + 1] {
                assert_eq!(
                    scanner.find(&haystack, from),
                    reference(probes, &haystack, from),
                    "position {position} from {from}"
                );
            }
        }
    }

    #[test]
    fn finds_every_position_in_long_haystacks() {
        let probes: &[(usize, u8)] = &[(0, b'q'), (3, b'z'), (9, b'k')];
        let scanner = ProbeScanner::new(probes);
        for filler in [b'.', b'q'] {
            for position in 0..700_usize - 9 {
                let mut haystack = [filler; 700];
                // Near misses before the hit pass the filter but fail the confirmation.
                for decoy in (0..position.saturating_sub(4)).step_by(37) {
                    haystack[decoy + 3] = b'z';
                }
                haystack[position] = b'q';
                haystack[position + 3] = b'z';
                haystack[position + 9] = b'k';
                for from in [0, position.saturating_sub(1), position, position + 1] {
                    assert_eq!(
                        scanner.find(&haystack, from),
                        reference(probes, &haystack, from),
                        "filler {filler} position {position} from {from}"
                    );
                }
            }
        }
    }
}
