//! Fixed-offset byte pairs for a few literals: [`PairSetScanner`].

#[cfg(target_arch = "x86_64")]
use super::backend::{Backend, select_backend};

/// The most literals one scanner filters.
const MAX_PAIRS: usize = 5;

/// Finds the starts at which both probe bytes of any one literal sit at their
/// offsets.
///
/// Each literal contributes its two rarest bytes. A vector block tests every
/// pair and ORs the results, so a few literals cost a few compares per byte
/// where a nibble-table search costs several shuffles. A caller verifies each
/// start it returns against every literal, which keeps leftmost-first order.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PairSetScanner {
    pairs: [[(usize, u8); 2]; MAX_PAIRS],
    confirm: [(usize, u8); MAX_PAIRS],
    len: usize,
    span: usize,
}

impl PairSetScanner {
    /// Build a scanner for two to five probe pairs, or `None` for another count.
    #[cfg(test)]
    #[must_use]
    pub(crate) fn new(pairs: &[[(usize, u8); 2]]) -> Option<Self> {
        let mut confirm = [(0, 0); MAX_PAIRS];
        for (slot, pair) in confirm.iter_mut().zip(pairs) {
            *slot = pair[0];
        }
        Self::new_with_confirm(pairs, &confirm[..pairs.len().min(MAX_PAIRS)])
    }

    /// Build a scanner for two to five probe pairs, each with a scalar
    /// confirmation byte checked on vector hits before returning.
    #[must_use]
    pub(crate) fn new_with_confirm(
        pairs: &[[(usize, u8); 2]],
        confirm: &[(usize, u8)],
    ) -> Option<Self> {
        if !(2..=MAX_PAIRS).contains(&pairs.len()) || confirm.len() != pairs.len() {
            return None;
        }
        let mut padded = [pairs[0]; MAX_PAIRS];
        padded[..pairs.len()].copy_from_slice(pairs);
        let mut padded_confirm = [confirm[0]; MAX_PAIRS];
        padded_confirm[..confirm.len()].copy_from_slice(confirm);
        let span = pairs
            .iter()
            .flatten()
            .chain(confirm.iter())
            .map(|&(offset, _)| offset + 1)
            .max()?;
        Some(Self {
            pairs: padded,
            confirm: padded_confirm,
            len: pairs.len(),
            span,
        })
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

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    /// The first start at or after `from` where any pair matches.
    #[inline]
    #[must_use]
    pub(crate) fn find(&self, haystack: &[u8], from: usize) -> Option<usize> {
        let last = haystack.len().checked_sub(self.span)?;
        if from > last {
            return None;
        }
        #[cfg(target_arch = "x86_64")]
        if last - from >= 32 && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support, the branch
            // checks `last - from >= 32`, and `last` is the haystack length
            // less the span.
            return unsafe {
                match self.len {
                    2 => self.find_avx2::<2>(haystack, from, last),
                    3 => self.find_avx2::<3>(haystack, from, last),
                    4 => self.find_avx2::<4>(haystack, from, last),
                    _ => self.find_avx2::<5>(haystack, from, last),
                }
            };
        }
        self.find_scalar(haystack, from, last)
    }

    fn find_scalar(&self, haystack: &[u8], from: usize, last: usize) -> Option<usize> {
        (from..=last).find(|&start| {
            self.pairs[..self.len]
                .iter()
                .zip(&self.confirm[..self.len])
                .any(|(pair, &(confirm_offset, confirm_byte))| {
                    pair.iter()
                        .all(|&(offset, byte)| haystack[start + offset] == byte)
                        && haystack[start + confirm_offset] == confirm_byte
                })
        })
    }

    #[expect(
        clippy::inline_always,
        reason = "small fixed-size confirmation loop must inline into the SIMD candidate scanner"
    )]
    #[inline(always)]
    fn confirms<const N: usize>(&self, haystack: &[u8], start: usize) -> bool {
        let mut index = 0;
        while index < N {
            let pair = self.pairs[index];
            let confirm = self.confirm[index];
            if haystack[start + pair[0].0] == pair[0].1
                && haystack[start + pair[1].0] == pair[1].1
                && haystack[start + confirm.0] == confirm.1
            {
                return true;
            }
            index += 1;
        }
        false
    }

    /// # Safety
    ///
    /// The CPU must support AVX2, `last - from >= 32` must hold so the final
    /// overlapping block starts at or after `from`, and `last + self.span`
    /// must equal the haystack length.
    // Inlined into one caller, the four widths share one setup for all five
    // pairs, which spills ten probes for every search.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[inline(never)]
    unsafe fn find_avx2<const N: usize>(
        &self,
        haystack: &[u8],
        from: usize,
        last: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        // A probe at `offset` reads the byte at `start + offset` for each
        // start in `0..starts`. Every offset is below `span`, so a 32-byte
        // load for starts that end by `starts` stays inside the haystack.
        let starts = last + 1;
        let mut probes = [[Probe(haystack.as_ptr(), _mm256_setzero_si256()); 2]; N];
        for (probe, pair) in probes.iter_mut().zip(&self.pairs) {
            for (slot, &(offset, byte)) in probe.iter_mut().zip(pair) {
                // SAFETY: `offset < span <= haystack.len()`.
                let at = unsafe { haystack.as_ptr().add(offset) };
                *slot = Probe(at, _mm256_set1_epi8((byte).cast_signed()));
            }
        }
        // A window where the rarer probe of no pair matches holds no
        // candidate, and testing only those probes takes half the compares.
        // In a haystack where the rarer probes match often, that screen
        // passes and adds to the full test, so after a passing screen with no
        // candidate the next windows skip the screen, for a run that doubles
        // until a screen fails. The first window skips it too, because a
        // caller that resumes after a candidate often finds the next one
        // there.
        let mut unscreened = 1_usize;
        let mut backoff = 1_usize;
        let mut block = from;
        'windows: loop {
            for _ in 0..unscreened {
                if block + 128 > starts {
                    break 'windows;
                }
                // SAFETY: the window's starts end by `starts`.
                let lanes = unsafe { window_lanes(&probes, block) };
                if let Some(found) = first_lane_match(lanes, 0, |offset| {
                    self.confirms::<N>(haystack, block + offset)
                }) {
                    return Some(block + found);
                }
                block += 128;
            }
            let skipped = block;
            loop {
                if block + 128 > starts {
                    break 'windows;
                }
                // SAFETY: the window's starts end by `starts`.
                if unsafe { any_first_probe(&probes, block) } {
                    break;
                }
                block += 128;
            }
            if block > skipped {
                backoff = 1;
            }
            unscreened = backoff;
            backoff = (backoff * 2).min(MAX_UNSCREENED);
        }
        if block >= starts {
            return None;
        }
        if block > from {
            // One overlapping window covers the remaining starts; the skip
            // drops the starts already rejected.
            let tail = starts - 128;
            // SAFETY: a whole window ran, so `starts >= 128`.
            let lanes = unsafe { window_lanes(&probes, tail) };
            return first_lane_match(lanes, block - tail, |offset| {
                self.confirms::<N>(haystack, tail + offset)
            })
            .map(|found| tail + found);
        }
        while block + 32 <= starts {
            // SAFETY: the block's starts end by `starts`.
            let mut mask = unsafe { block_mask(&probes, block) };
            while mask != 0 {
                let offset = mask.trailing_zeros() as usize;
                if self.confirms::<N>(haystack, block + offset) {
                    return Some(block + offset);
                }
                mask &= mask - 1;
            }
            block += 32;
        }
        if block >= starts {
            return None;
        }
        // One overlapping block covers the remaining starts; the shift drops
        // the starts already rejected.
        let tail = starts - 32;
        // SAFETY: the caller guarantees `starts > 32`.
        let mut mask = unsafe { block_mask(&probes, tail) } & (u32::MAX << (block - tail));
        while mask != 0 {
            let offset = mask.trailing_zeros() as usize;
            if self.confirms::<N>(haystack, tail + offset) {
                return Some(tail + offset);
            }
            mask &= mask - 1;
        }
        None
    }
}

/// The longest run of windows that skip the rarer-probe screen after a
/// screen passes without a candidate.
#[cfg(target_arch = "x86_64")]
const MAX_UNSCREENED: usize = 64;

/// One probe: the haystack shifted by the probe offset, and the probe byte in
/// every lane.
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
struct Probe(*const u8, core::arch::x86_64::__m256i);

#[cfg(target_arch = "x86_64")]
impl Probe {
    #[expect(
        clippy::cast_ptr_alignment,
        reason = "the SIMD pointer is used only by an explicitly unaligned load"
    )]
    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    /// The probe matches of the 32 starts at `at`, one byte per start.
    ///
    /// # Safety
    ///
    /// The CPU must support AVX2, and the 32 bytes at `at` past the shifted
    /// haystack must be readable.
    #[target_feature(enable = "avx2")]
    #[inline]
    unsafe fn matches(self, at: usize) -> core::arch::x86_64::__m256i {
        use core::arch::x86_64::*;
        // SAFETY: the caller guarantees the 32 bytes are readable, and the
        // load is unaligned.
        let bytes = unsafe { _mm256_loadu_si256(self.0.add(at).cast::<__m256i>()) };
        _mm256_cmpeq_epi8(bytes, self.1)
    }
}

#[expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
)]
/// The pair matches of 32 starts at `block`, one bit per start.
///
/// # Safety
///
/// The CPU must support AVX2, and the starts `block..block + 32` must be in
/// the range the probes may read.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn block_mask<const N: usize>(probes: &[[Probe; 2]; N], block: usize) -> u32 {
    use core::arch::x86_64::*;

    let mut any = _mm256_setzero_si256();
    for [first, second] in probes {
        // SAFETY: forwarded from the caller.
        let both = unsafe { _mm256_and_si256(first.matches(block), second.matches(block)) };
        any = _mm256_or_si256(any, both);
    }
    (_mm256_movemask_epi8(any)).cast_unsigned()
}

/// Whether the rarer probe of any pair matches in the 128-start window at
/// `block`.
///
/// # Safety
///
/// The CPU must support AVX2, and the starts `block..block + 128` must be in
/// the range the probes may read.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn any_first_probe<const N: usize>(probes: &[[Probe; 2]; N], block: usize) -> bool {
    use core::arch::x86_64::*;

    let mut any = _mm256_setzero_si256();
    for [first, _] in probes {
        for lane in 0..4 {
            // SAFETY: forwarded from the caller.
            any = _mm256_or_si256(any, unsafe { first.matches(block + lane * 32) });
        }
    }
    _mm256_testz_si256(any, any) == 0
}

#[expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
)]
/// The pair matches of a 128-start window, as four 32-start lanes.
///
/// # Safety
///
/// The CPU must support AVX2, and the starts `block..block + 128` must be in
/// the range the probes may read.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn window_lanes<const N: usize>(
    probes: &[[Probe; 2]; N],
    block: usize,
) -> [core::arch::x86_64::__m256i; 4] {
    use core::arch::x86_64::*;

    let mut lanes = [_mm256_setzero_si256(); 4];
    for [first, second] in probes {
        for (index, lane) in lanes.iter_mut().enumerate() {
            let at = block + index * 32;
            // SAFETY: forwarded from the caller.
            let both = unsafe { _mm256_and_si256(first.matches(at), second.matches(at)) };
            *lane = _mm256_or_si256(*lane, both);
        }
    }
    lanes
}

/// The first confirmed matching start in a window's lanes at or after `skip`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn first_lane_match(
    lanes: [core::arch::x86_64::__m256i; 4],
    skip: usize,
    mut confirm: impl FnMut(usize) -> bool,
) -> Option<usize> {
    use core::arch::x86_64::*;

    let any = _mm256_or_si256(
        _mm256_or_si256(lanes[0], lanes[1]),
        _mm256_or_si256(lanes[2], lanes[3]),
    );
    if _mm256_testz_si256(any, any) != 0 {
        return None;
    }
    for (at, lane) in lanes.into_iter().enumerate() {
        let base = at * 32;
        let mut mask = (_mm256_movemask_epi8(lane)).cast_unsigned();
        if let Some(drop) = skip.checked_sub(base) {
            mask = if drop >= 32 {
                0
            } else {
                mask & (u32::MAX << drop)
            };
        }
        while mask != 0 {
            let candidate = base + mask.trailing_zeros() as usize;
            if confirm(candidate) {
                return Some(candidate);
            }
            mask &= mask - 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::PairSetScanner;
    use alloc::vec::Vec;

    fn reference(pairs: &[[(usize, u8); 2]], haystack: &[u8], from: usize) -> Option<usize> {
        let span = pairs
            .iter()
            .flatten()
            .map(|&(offset, _)| offset + 1)
            .max()
            .expect("test fixture must compile or produce the expected match");
        (from..=haystack.len().checked_sub(span)?).find(|&start| {
            pairs.iter().any(|pair| {
                pair.iter()
                    .all(|&(offset, byte)| haystack[start + offset] == byte)
            })
        })
    }

    #[test]
    fn finds_the_same_starts_as_a_naive_scan() {
        let pair_sets: [&[[(usize, u8); 2]]; 5] = [
            &[[(0, b'q'), (3, b'z')], [(1, b'k'), (2, b'j')]],
            &[
                [(0, b'q'), (3, b'z')],
                [(1, b'k'), (2, b'j')],
                [(5, b'x'), (0, b'x')],
            ],
            &[
                [(0, b'q'), (3, b'z')],
                [(0, b'x'), (1, b'x')],
                [(0, b'z'), (1, b'z')],
            ],
            &[
                [(0, b'q'), (3, b'z')],
                [(1, b'k'), (2, b'j')],
                [(5, b'x'), (0, b'x')],
                [(4, b'z'), (2, b'q')],
            ],
            &[
                [(0, b'q'), (3, b'z')],
                [(1, b'k'), (2, b'j')],
                [(5, b'x'), (0, b'x')],
                [(4, b'z'), (2, b'q')],
                [(20, b'k'), (9, b'x')],
            ],
        ];
        for pairs in pair_sets {
            let scanner = PairSetScanner::new(pairs)
                .expect("test fixture must compile or produce the expected match");
            let span = pairs
                .iter()
                .flatten()
                .map(|&(offset, _)| offset)
                .max()
                .expect("test fixture must compile or produce the expected match");
            for filler in [b'.', b'q', b'x', b'z'] {
                for length in [0, 5, 6, 37, 40, 200, 300, 700] {
                    let mut haystacks: Vec<Vec<u8>> = Vec::from([alloc::vec![filler; length]]);
                    for position in (0..length.saturating_sub(span)).step_by(7) {
                        for pair in pairs {
                            let mut haystack = alloc::vec![filler; length];
                            for &(offset, byte) in pair {
                                haystack[position + offset] = byte;
                            }
                            haystacks.push(haystack);
                        }
                    }
                    for haystack in &haystacks {
                        for from in [0, 1, 31, 64, 130, 150, length.saturating_sub(6), length] {
                            assert_eq!(
                                scanner.find(haystack, from),
                                reference(pairs, haystack, from),
                                "{pairs:?} {filler} {length} {from}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn rejects_unsupported_pair_counts() {
        assert!(PairSetScanner::new(&[[(0, b'a'), (1, b'b')]]).is_none());
        assert!(PairSetScanner::new(&[[(0, b'a'), (1, b'b')]; 6]).is_none());
    }
}
