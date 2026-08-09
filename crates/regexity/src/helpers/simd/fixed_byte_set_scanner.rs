//! Counting for small ASCII byte sets.

use alloc::boxed::Box;
use core::mem;

#[cfg(all(feature = "std", target_arch = "x86_64"))]
use super::backend::{load128, load256};
use super::{memchr_or_len, memchr2_or_len, memchr3_or_len};

/// A fixed small-byte-set scanner with no input-adaptive behavior.
#[doc(hidden)]
#[derive(Debug)]
pub struct FixedByteSetScanner<const N: usize> {
    needles: [u8; N],
    seconds: Option<Box<PairFilter>>,
    find: unsafe fn(&[u8], &[u8; N]) -> Option<usize>,
    scan: ScanBlocks<N>,
}

/// Required second bytes after openers.
#[derive(Debug)]
struct PairFilter {
    /// The byte each opener requires next, indexed by opener (0 for none).
    by_opener: [u8; 256],
    /// Nibble tables giving each byte one bit per opener: bit `i` is set when
    /// the byte is opener `i` (low, high), or when it may follow opener `i`
    /// (low, high), so a pair passes when the two bit sets intersect.
    nibbles: [[u8; 16]; 4],
    /// Bits of the openers without a required second.
    unpaired: u8,
}

/// Scans 128-byte blocks of a nonempty haystack from a start offset,
/// returning the first block start with a nonzero opener mask (bit `i` is byte
/// `start + i`), or `(_, 0)` when no opener remains. The final block overlaps
/// its predecessor rather than leaving a scalar tail, and a haystack shorter
/// than one block is covered by overlapping lanes. Openers lacking their
/// required second are dropped.
type ScanBlocks<const N: usize> = unsafe fn(&FixedByteSetScanner<N>, &[u8], usize) -> (usize, u128);

/// Candidate positions produced from cached fixed-byte-set masks.
#[doc(hidden)]
#[derive(Debug)]
pub struct FixedByteSetMatches<'a, const N: usize> {
    scanner: &'a FixedByteSetScanner<N>,
    bytes: &'a [u8],
    from: usize,
    next_block: usize,
    mask_base: usize,
    /// Pending candidates at `mask_base`, then at `mask_base + 64`.
    mask: u64,
    high: u64,
}

impl<const N: usize> FixedByteSetScanner<N> {
    /// Build a scanner whose backend remains fixed for its lifetime.
    #[must_use]
    pub fn new(needles: [u8; N]) -> Self {
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        let (find, scan) = if std::is_x86_feature_detected!("avx2") {
            (
                find_byte_set_avx2::<N> as unsafe fn(&[u8], &[u8; N]) -> Option<usize>,
                scan_byte_set_avx2::<N> as ScanBlocks<N>,
            )
        } else {
            (
                find_byte_set_scalar::<N> as unsafe fn(&[u8], &[u8; N]) -> Option<usize>,
                scan_byte_set_scalar::<N> as ScanBlocks<N>,
            )
        };
        #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
        let (find, scan) = (
            find_byte_set_scalar::<N> as unsafe fn(&[u8], &[u8; N]) -> Option<usize>,
            scan_byte_set_scalar::<N> as ScanBlocks<N>,
        );
        Self {
            needles,
            seconds: None,
            find,
            scan,
        }
    }

    /// Build a scanner with optional single-byte constraints after each opener.
    ///
    /// The [`matches`](Self::matches) stream skips an opener whose next byte is
    /// not its nonzero required second; [`find`](Self::find) ignores them.
    #[must_use]
    pub fn new_with_required_seconds(needles: [u8; N], required_seconds: [u8; N]) -> Self {
        Self::new_with_second_sets(needles, required_seconds, [&[]; N])
    }

    /// Build a scanner like [`new_with_required_seconds`](Self::new_with_required_seconds),
    /// where an opener without a required second may still list the bytes
    /// that can follow it in `second_sets`.
    ///
    /// A set only tightens a pair scan that some required second already
    /// selects, so it adds no cost per byte. That scan drops an opener whose
    /// next byte shares no low and high nibble with the set; other backends
    /// keep it, so callers must verify candidates.
    #[must_use]
    pub fn new_with_second_sets(
        needles: [u8; N],
        required_seconds: [u8; N],
        second_sets: [&[u8]; N],
    ) -> Self {
        let mut scanner = Self::new(needles);
        if required_seconds.iter().any(|&second| second != 0) {
            let mut filter = Box::new(PairFilter {
                by_opener: [0; 256],
                nibbles: [[0; 16]; 4],
                unpaired: 0,
            });
            for (index, (&needle, &second)) in needles.iter().zip(&required_seconds).enumerate() {
                filter.by_opener[usize::from(needle)] = second;
                let bit = 1u8.wrapping_shl(index as u32);
                let followers = if second == 0 {
                    second_sets[index]
                } else {
                    &[second][..]
                };
                if followers.is_empty() {
                    filter.unpaired |= bit;
                }
                filter.nibbles[0][usize::from(needle & 15)] |= bit;
                filter.nibbles[1][usize::from(needle >> 4)] |= bit;
                for nibble in 0..16 {
                    if followers.is_empty() || followers.iter().any(|&byte| byte & 15 == nibble) {
                        filter.nibbles[2][usize::from(nibble)] |= bit;
                    }
                    if followers.is_empty() || followers.iter().any(|&byte| byte >> 4 == nibble) {
                        filter.nibbles[3][usize::from(nibble)] |= bit;
                    }
                }
            }
            scanner.seconds = Some(filter);
            #[cfg(all(feature = "std", target_arch = "x86_64"))]
            if N <= 8 && std::is_x86_feature_detected!("avx2") {
                scanner.scan = scan_pairs_avx2::<N>;
            }
        }
        scanner
    }

    /// Find the first byte at or after `from` belonging to the fixed set.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let from = from.min(bytes.len());
        // SAFETY: `new` selects target-feature backends only after detecting support.
        unsafe { (self.find)(&bytes[from..], &self.needles) }.map(|offset| from + offset)
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Produce a one-pass stream of candidate positions.
    #[inline(always)]
    #[must_use]
    pub fn matches<'a>(&'a self, bytes: &'a [u8]) -> FixedByteSetMatches<'a, N> {
        FixedByteSetMatches {
            scanner: self,
            bytes,
            from: 0,
            next_block: 0,
            mask_base: 0,
            mask: 0,
            high: 0,
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Return the fixed bytes in stream order.
    #[inline(always)]
    #[must_use]
    pub fn needles(&self) -> &[u8; N] {
        &self.needles
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Whether the opener at `candidate` is followed by its required second byte.
    #[inline(always)]
    fn second_follows(&self, bytes: &[u8], candidate: usize) -> bool {
        let Some(seconds) = &self.seconds else {
            return true;
        };
        let second = seconds.by_opener[usize::from(bytes[candidate])];
        second == 0 || bytes.get(candidate + 1) == Some(&second)
    }
}

impl<const N: usize> FixedByteSetMatches<'_, N> {
    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The position before which no candidate remains.
    #[inline(always)]
    #[must_use]
    pub fn position(&self) -> usize {
        self.from
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Discard candidates before `from`.
    #[inline(always)]
    pub fn advance_to(&mut self, from: usize) {
        self.from = self.from.max(from);
        if self.from < self.next_block {
            // The pending words end at `next_block`, so `skipped < 128`.
            let skipped = self.from.saturating_sub(self.mask_base);
            if skipped < 64 {
                self.mask &= u64::MAX << skipped;
            } else {
                self.mask = 0;
                self.high &= u64::MAX << (skipped - 64);
            }
        } else {
            self.mask = 0;
            self.high = 0;
            self.next_block = self.from;
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Take the pending candidates of the next nonempty 64-byte window: its
    /// start, and a nonzero mask whose bit `i` is a candidate at `start + i`.
    ///
    /// The caller owns the taken candidates. [`position`](Self::position) is
    /// not advanced; use [`advance_to`](Self::advance_to) for that, and
    /// [`return_window`](Self::return_window) to hand back the ones not used.
    #[inline(always)]
    pub fn next_window(&mut self) -> Option<(usize, u64)> {
        loop {
            if self.mask != 0 {
                return Some((self.mask_base, mem::take(&mut self.mask)));
            }
            if self.high != 0 {
                self.mask_base += 64;
                return Some((self.mask_base, mem::take(&mut self.high)));
            }
            if self.next_block >= self.bytes.len() {
                return None;
            }
            // SAFETY: construction selected a backend valid for this process.
            let (base, mask) =
                unsafe { (self.scanner.scan)(self.scanner, self.bytes, self.next_block) };
            if mask == 0 {
                self.next_block = self.bytes.len();
                return None;
            }
            self.mask_base = base;
            self.next_block = base + 128;
            self.mask = mask as u64;
            self.high = (mask >> 64) as u64;
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// Hand back the unused candidates of the window last taken by
    /// [`next_window`](Self::next_window), before any other call.
    #[inline(always)]
    pub fn return_window(&mut self, mask: u64) {
        self.mask = mask;
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
impl<const N: usize> Iterator for FixedByteSetMatches<'_, N> {
    type Item = usize;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            // Pending bits never precede `from`: scans start at `next_block`,
            // which `from` never passes, and `advance_to` clips them.
            if self.mask != 0 {
                let candidate = self.mask_base + self.mask.trailing_zeros() as usize;
                self.mask &= self.mask - 1;
                self.from = candidate + 1;
                return Some(candidate);
            }
            if self.high != 0 {
                self.mask = mem::take(&mut self.high);
                self.mask_base += 64;
                continue;
            }
            if self.next_block >= self.bytes.len() {
                return None;
            }
            // SAFETY: construction selected a backend valid for this process.
            let (base, mask) =
                unsafe { (self.scanner.scan)(self.scanner, self.bytes, self.next_block) };
            if mask == 0 {
                self.next_block = self.bytes.len();
                return None;
            }
            debug_assert!(self.from <= base);
            self.mask_base = base;
            self.next_block = base + 128;
            self.mask = mask as u64;
            self.high = (mask >> 64) as u64;
        }
    }
}

/// Find the first byte at or after `from` belonging to `needles`.
#[inline]
#[must_use]
pub fn find_byte_set<const N: usize>(
    bytes: &[u8],
    from: usize,
    needles: &[u8; N],
) -> Option<usize> {
    let from = from.min(bytes.len());
    let haystack = &bytes[from..];
    let at = match N {
        1 => memchr_or_len(needles[0], haystack),
        2 => memchr2_or_len(needles[0], needles[1], haystack),
        3 => memchr3_or_len(needles[0], needles[1], needles[2], haystack),
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        _ if haystack.len() >= 32 && std::is_x86_feature_detected!("avx2") => {
            // SAFETY: AVX2 was detected immediately above.
            unsafe { find_byte_set_avx2(haystack, needles) }.unwrap_or(haystack.len())
        }
        _ => haystack
            .iter()
            .position(|byte| needles.contains(byte))
            .unwrap_or(haystack.len()),
    };
    (at < haystack.len()).then_some(from + at)
}

#[inline(never)]
fn find_byte_set_scalar<const N: usize>(bytes: &[u8], needles: &[u8; N]) -> Option<usize> {
    bytes.iter().position(|byte| needles.contains(byte))
}

fn scan_byte_set_scalar<const N: usize>(
    scanner: &FixedByteSetScanner<N>,
    bytes: &[u8],
    mut base: usize,
) -> (usize, u128) {
    let needles = &scanner.needles;
    if N == 1 {
        let target = needles[0];
        while base < bytes.len() {
            let end = bytes.len().min(base + 128);
            let mut mask = 0u128;
            let mut at = base;
            while let Some(rel) = super::memchr(target, &bytes[at..end]) {
                let hit = at + rel;
                if scanner.second_follows(bytes, hit) {
                    mask |= 1u128 << (hit - base);
                }
                at = hit + 1;
            }
            if mask != 0 {
                return (base, mask);
            }
            base += 128;
        }
        return (base, 0);
    }
    while base < bytes.len() {
        let mut mask = 0u128;
        for (index, byte) in bytes[base..bytes.len().min(base + 128)].iter().enumerate() {
            if needles.contains(byte) && scanner.second_follows(bytes, base + index) {
                mask |= 1u128 << index;
            }
        }
        if mask != 0 {
            return (base, mask);
        }
        base += 128;
    }
    (base, 0)
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
fn find_byte_set_avx2<const N: usize>(bytes: &[u8], needles: &[u8; N]) -> Option<usize> {
    use core::arch::x86_64::*;

    let mut chunks = bytes.chunks_exact(32);
    for (index, chunk) in chunks.by_ref().enumerate() {
        let chunk: &[u8; 32] = chunk.try_into().expect("chunks_exact guarantees width");
        let input = load256(chunk);
        let mut matched = _mm256_setzero_si256();
        for &needle in needles {
            matched = _mm256_or_si256(
                matched,
                _mm256_cmpeq_epi8(input, _mm256_set1_epi8((needle).cast_signed())),
            );
        }

        let mask = (_mm256_movemask_epi8(matched)).cast_unsigned();
        if mask != 0 {
            return Some(index * 32 + mask.trailing_zeros() as usize);
        }
    }
    let scanned = bytes.len() - chunks.remainder().len();
    find_byte_set_scalar(chunks.remainder(), needles).map(|offset| scanned + offset)
}

#[expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
)]
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
fn scan_byte_set_avx2<const N: usize>(
    scanner: &FixedByteSetScanner<N>,
    bytes: &[u8],
    mut base: usize,
) -> (usize, u128) {
    use core::arch::x86_64::*;

    if bytes.len() < 32 {
        return scan_byte_set_scalar(scanner, bytes, base);
    }
    let needles = &scanner.needles;
    let needle_vectors: [__m256i; N] =
        core::array::from_fn(|index| _mm256_set1_epi8((needles[index]).cast_signed()));
    let Some(last) = bytes.len().checked_sub(128) else {
        // Cover the whole haystack with four possibly overlapping lanes.
        let tail = bytes.len() - 32;
        let mask = (0..4).fold(0u128, |mask, lane| {
            let at = (lane * 32).min(tail);
            let chunk: &[u8; 32] = bytes[at..at + 32].try_into().expect("fixed-width lane");
            let input = load256(chunk);
            let matched = needle_vectors
                .iter()
                .fold(_mm256_setzero_si256(), |matched, &needle| {
                    _mm256_or_si256(matched, _mm256_cmpeq_epi8(input, needle))
                });
            mask | (u128::from((_mm256_movemask_epi8(matched)).cast_unsigned()) << at)
        });
        return (base, drop_unpaired(scanner, bytes, base, mask >> base));
    };
    let block_mask = |block: &[u8; 128]| {
        let openers: [__m256i; 4] = core::array::from_fn(|lane| {
            let chunk: &[u8; 32] = block[lane * 32..lane * 32 + 32]
                .try_into()
                .expect("fixed-width lane");
            let input = load256(chunk);
            needle_vectors
                .iter()
                .fold(_mm256_setzero_si256(), |matched, &needle| {
                    _mm256_or_si256(matched, _mm256_cmpeq_epi8(input, needle))
                })
        });
        let any = _mm256_or_si256(
            _mm256_or_si256(openers[0], openers[1]),
            _mm256_or_si256(openers[2], openers[3]),
        );
        (_mm256_testz_si256(any, any) == 0).then(|| {
            let [first, second, third, fourth] =
                openers.map(|matched| u64::from((_mm256_movemask_epi8(matched)).cast_unsigned()));
            u128::from(first | (second << 32)) | (u128::from(third | (fourth << 32)) << 64)
        })
    };
    // Full blocks first, so the loop carries no clamp to the final block.
    while base <= last {
        // SAFETY: `base <= last == bytes.len() - 128`, so all 128 bytes are in bounds.
        let block = unsafe { &*bytes.as_ptr().add(base).cast::<[u8; 128]>() };
        if let Some(mask) = block_mask(block) {
            let mask = drop_unpaired(scanner, bytes, base, mask);
            if mask != 0 {
                return (base, mask);
            }
        }
        base += 128;
    }
    if base < bytes.len()
        && let Some(mask) = block_mask(bytes[last..].try_into().expect("final block"))
    {
        let mask = drop_unpaired(scanner, bytes, base, mask >> (base - last));
        if mask != 0 {
            return (base, mask);
        }
    }
    (base.max(bytes.len()), 0)
}

#[expect(
    clippy::multiple_unsafe_ops_per_block,
    reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
)]
#[expect(
    clippy::too_many_lines,
    reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
)]
/// Scans like [`scan_byte_set_avx2`] but keeps only openers followed by their
/// required second, classifying both bytes with nibble lookups.
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
fn scan_pairs_avx2<const N: usize>(
    scanner: &FixedByteSetScanner<N>,
    bytes: &[u8],
    mut base: usize,
) -> (usize, u128) {
    use core::arch::x86_64::*;

    let Some(filter) = scanner.seconds.as_deref().filter(|_| bytes.len() > 32) else {
        return scan_byte_set_scalar(scanner, bytes, base);
    };
    let [opener_low, opener_high, second_low, second_high] = filter
        .nibbles
        .each_ref()
        .map(|table| _mm256_broadcastsi128_si256(load128(table)));
    let low_nibble = _mm256_set1_epi8(15);
    let classify = |input: __m256i, low: __m256i, high: __m256i| {
        _mm256_and_si256(
            _mm256_shuffle_epi8(low, _mm256_and_si256(input, low_nibble)),
            _mm256_shuffle_epi8(
                high,
                _mm256_and_si256(_mm256_srli_epi16(input, 4), low_nibble),
            ),
        )
    };
    let nonzero_mask = |lanes: [__m256i; 4]| {
        let zero = _mm256_setzero_si256();
        let [first, second, third, fourth] = lanes.map(|lane| {
            u64::from(!(_mm256_movemask_epi8(_mm256_cmpeq_epi8(lane, zero))).cast_unsigned())
        });
        u128::from(first | (second << 32)) | (u128::from(third | (fourth << 32)) << 64)
    };
    let final_byte = usize::from(bytes[bytes.len() - 1]);
    let final_unpaired =
        filter.unpaired & filter.nibbles[0][final_byte & 15] & filter.nibbles[1][final_byte >> 4]
            != 0;
    let Some(last @ 1..) = bytes.len().checked_sub(128) else {
        // Pair the whole haystack with four possibly overlapping lanes, every
        // following byte in bounds, then add the last byte if unpaired.
        let tail = bytes.len() - 33;
        let mut mask = (0..4).fold(0u128, |mask, lane| {
            let at = (lane * 32).min(tail);
            let input: &[u8; 32] = bytes[at..at + 32].try_into().expect("fixed-width lane");
            let following: &[u8; 32] = bytes[at + 1..at + 33].try_into().expect("fixed-width lane");
            let paired = _mm256_and_si256(
                classify(load256(input), opener_low, opener_high),
                classify(load256(following), second_low, second_high),
            );
            let zero = _mm256_setzero_si256();
            let bits = !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(paired, zero))).cast_unsigned();
            mask | (u128::from(bits) << at)
        });
        if final_unpaired {
            mask |= 1 << (bytes.len() - 1);
        }
        return (base, mask >> base);
    };
    let any_set = |lanes: &[__m256i; 4]| {
        let any = _mm256_or_si256(
            _mm256_or_si256(lanes[0], lanes[1]),
            _mm256_or_si256(lanes[2], lanes[3]),
        );
        _mm256_testz_si256(any, any) == 0
    };
    while base < last {
        // SAFETY: `base < last == bytes.len() - 128`, so all 129 bytes are in bounds.
        let window = unsafe { &*bytes.as_ptr().add(base).cast::<[u8; 129]>() };
        // Most blocks hold no opener, so the following bytes are classified
        // only in a block that does.
        let openers: [__m256i; 4] = core::array::from_fn(|lane| {
            let input: &[u8; 32] = window[lane * 32..lane * 32 + 32]
                .try_into()
                .expect("fixed-width lane");
            classify(load256(input), opener_low, opener_high)
        });
        if any_set(&openers) {
            let lanes: [__m256i; 4] = core::array::from_fn(|lane| {
                let following: &[u8; 32] = window[lane * 32 + 1..lane * 32 + 33]
                    .try_into()
                    .expect("fixed-width lane");
                _mm256_and_si256(
                    openers[lane],
                    classify(load256(following), second_low, second_high),
                )
            });
            if any_set(&lanes) {
                return (base, nonzero_mask(lanes));
            }
        }
        base += 128;
    }
    if base < bytes.len() {
        // Pair the final block one byte early, so every following byte is
        // in bounds, then add the last byte if it is an unpaired opener.
        let start = last - 1;
        let window: &[u8; 129] = bytes[start..].try_into().expect("final window");
        let lanes: [__m256i; 4] = core::array::from_fn(|lane| {
            let input: &[u8; 32] = window[lane * 32..lane * 32 + 32]
                .try_into()
                .expect("fixed-width lane");
            let following: &[u8; 32] = window[lane * 32 + 1..lane * 32 + 33]
                .try_into()
                .expect("fixed-width lane");
            _mm256_and_si256(
                classify(load256(input), opener_low, opener_high),
                classify(load256(following), second_low, second_high),
            )
        });
        let mut mask = nonzero_mask(lanes)
            .checked_shr((base - start) as u32)
            .unwrap_or(0);
        if final_unpaired {
            mask |= 1 << (bytes.len() - 1 - base);
        }
        if mask != 0 {
            return (base, mask);
        }
    }
    (bytes.len(), 0)
}

/// Clear the bits of `mask` (bit `i` is byte `base + i`) whose opener lacks
/// its required second.
#[inline]
#[cfg(all(feature = "std", target_arch = "x86_64"))]
fn drop_unpaired<const N: usize>(
    scanner: &FixedByteSetScanner<N>,
    bytes: &[u8],
    base: usize,
    mask: u128,
) -> u128 {
    if scanner.seconds.is_none() {
        return mask;
    }
    let mut kept = mask;
    let mut pending = mask;
    while pending != 0 {
        let bit = pending.trailing_zeros();
        pending &= pending - 1;
        if !scanner.second_follows(bytes, base + bit as usize) {
            kept &= !(1 << bit);
        }
    }
    kept
}

/// Count bytes belonging to `needles`.
#[inline]
#[must_use]
pub fn count_byte_set<const N: usize>(bytes: &[u8], needles: &[u8; N]) -> usize {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        if N == 1 {
            // SAFETY: AVX2 was detected immediately above.
            return unsafe { count_one_avx2(bytes, needles[0]) };
        }
        if N >= 3 && needles.is_ascii() {
            let mut low = [0u8; 16];
            for &needle in needles {
                low[usize::from(needle & 15)] |= 1 << (needle >> 4);
            }
            // SAFETY: AVX2 was detected immediately above.
            return unsafe { count_ascii_set_avx2(bytes, &low) };
        }
        // SAFETY: AVX2 was detected immediately above.
        return unsafe { count_byte_set_avx2(bytes, needles) };
    }
    count_byte_set_scalar(bytes, needles)
}

/// Count occurrences of one byte through a stable out-of-line SIMD leaf.
#[inline(never)]
#[must_use]
pub fn count_byte(bytes: &[u8], needle: u8) -> usize {
    if bytes.len() < 128 {
        return memchr::memchr_iter(needle, bytes).count();
    }
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 was detected immediately above.
        return unsafe { count_one_avx2(bytes, needle) };
    }
    memchr::memchr_iter(needle, bytes).count()
}

/// Returns whether `bytes` holds at least `limit` copies of `needle`.
///
/// The scan stops at the block that reaches `limit`, so a dense needle
/// costs one block and a sparse one costs one pass with no per-match call.
#[inline(never)]
#[must_use]
pub(crate) fn byte_count_reaches(bytes: &[u8], needle: u8, limit: usize) -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if bytes.len() >= 32 && std::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 was detected immediately above.
        return unsafe { byte_count_reaches_avx2(bytes, needle, limit) };
    }
    memchr::memchr_iter(needle, bytes).take(limit).count() >= limit
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
fn byte_count_reaches_avx2(bytes: &[u8], needle: u8, limit: usize) -> bool {
    use core::arch::x86_64::*;

    let broadcast = _mm256_set1_epi8((needle).cast_signed());
    let matches = |chunk: &[u8]| {
        let input = load256(chunk.try_into().expect("fixed-width chunk"));
        _mm256_cmpeq_epi8(input, broadcast)
    };
    let mut seen = 0usize;
    let mut blocks = bytes.chunks_exact(128);
    for block in blocks.by_ref() {
        let masks = [0, 32, 64, 96].map(|offset| matches(&block[offset..offset + 32]));
        let any = _mm256_or_si256(
            _mm256_or_si256(masks[0], masks[1]),
            _mm256_or_si256(masks[2], masks[3]),
        );
        if _mm256_testz_si256(any, any) == 0 {
            seen += masks
                .iter()
                .map(|&mask| _mm256_movemask_epi8(mask).count_ones() as usize)
                .sum::<usize>();
            if seen >= limit {
                return true;
            }
        }
    }
    let mut chunks = blocks.remainder().chunks_exact(32);
    for chunk in chunks.by_ref() {
        seen += _mm256_movemask_epi8(matches(chunk)).count_ones() as usize;
    }
    let tail = chunks.remainder().len();
    if tail != 0 {
        // The last 32 bytes overlap counted bytes. Keep only the high `tail`
        // lanes of the match mask.
        let mask = (_mm256_movemask_epi8(matches(&bytes[bytes.len() - 32..]))).cast_unsigned();
        seen += (mask >> (32 - tail)).count_ones() as usize;
    }
    seen >= limit
}

/// Count maximal runs of `needle` whose length is at least `min`.
#[inline(never)]
#[must_use]
pub fn count_repeated_byte_runs(bytes: &[u8], needle: u8, min: usize) -> usize {
    let min = min.max(1);
    if min <= 32 {
        let mut positions = memchr::memchr_iter(needle, &bytes[..bytes.len().min(512)]);
        let mut previous = positions.next();
        let mut dense = 0usize;
        let mut adjacent = 1usize;
        let mut contains_run = false;
        for position in positions.take(7) {
            dense += 1;
            if previous.is_some_and(|previous| position == previous + 1) {
                adjacent += 1;
                contains_run |= adjacent >= min;
            } else {
                adjacent = 1;
            }
            previous = Some(position);
        }
        if dense >= 7 && !contains_run {
            return count_repeated_byte_runs_by_needle(bytes, needle, min);
        }
    }
    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(relative) = super::memchr(needle, &bytes[from..]) {
        let start = from + relative;
        let mut end = start + 1;
        while end < bytes.len() && bytes[end] == needle {
            end += 1;
        }
        count += usize::from(end - start >= min);
        from = end;
    }
    count
}

fn count_repeated_byte_runs_by_needle(bytes: &[u8], needle: u8, min: usize) -> usize {
    if min <= 32 {
        let repeated = [needle; 32];
        let finder = memchr::memmem::Finder::new(&repeated[..min]);
        let mut count = 0usize;
        let mut from = 0usize;
        while let Some(relative) = finder.find(&bytes[from..]) {
            let start = from + relative;
            let mut end = start + min;
            while end < bytes.len() && bytes[end] == needle {
                end += 1;
            }

            count += 1;
            from = end;
        }
        return count;
    }
    let mut count = 0usize;
    let mut from = 0usize;
    while let Some(relative) = super::memchr(needle, &bytes[from..]) {
        let start = from + relative;
        let mut end = start + 1;
        while end < bytes.len() && bytes[end] == needle {
            end += 1;
        }
        count += usize::from(end - start >= min);
        from = end;
    }
    count
}

#[inline]
fn count_byte_set_scalar<const N: usize>(bytes: &[u8], needles: &[u8; N]) -> usize {
    bytes.iter().filter(|byte| needles.contains(byte)).count()
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
fn count_one_avx2(bytes: &[u8], needle: u8) -> usize {
    use core::arch::x86_64::*;

    let broadcast = _mm256_set1_epi8((needle).cast_signed());
    let zero = _mm256_setzero_si256();
    let mut totals = zero;
    let mut blocks = bytes.chunks_exact(252 * 32);
    for block in blocks.by_ref() {
        let mut byte_counts = [zero; 4];
        for chunk in block.chunks_exact(128) {
            for (lane, offset) in [0, 32, 64, 96].into_iter().enumerate() {
                let input = load256(
                    chunk[offset..offset + 32]
                        .try_into()
                        .expect("fixed-width chunk"),
                );
                let matched = _mm256_cmpeq_epi8(input, broadcast);
                byte_counts[lane] = _mm256_sub_epi8(byte_counts[lane], matched);
            }
        }
        let byte_counts = _mm256_add_epi8(
            _mm256_add_epi8(byte_counts[0], byte_counts[1]),
            _mm256_add_epi8(byte_counts[2], byte_counts[3]),
        );
        totals = _mm256_add_epi64(totals, _mm256_sad_epu8(byte_counts, zero));
    }
    let mut byte_counts = zero;
    let mut remainder = blocks.remainder().chunks_exact(32);
    for chunk in remainder.by_ref() {
        let input = load256(chunk.try_into().expect("chunks_exact guarantees width"));
        let matched = _mm256_cmpeq_epi8(input, broadcast);
        byte_counts = _mm256_sub_epi8(byte_counts, matched);
    }
    totals = _mm256_add_epi64(totals, _mm256_sad_epu8(byte_counts, zero));
    let mut lanes = [0u64; 4];
    // SAFETY: `lanes` provides the 32 writable bytes required by the store.
    unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), totals) };
    lanes.iter().sum::<u64>() as usize + memchr::memchr_iter(needle, remainder.remainder()).count()
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
fn count_byte_set_avx2<const N: usize>(bytes: &[u8], needles: &[u8; N]) -> usize {
    use core::arch::x86_64::*;

    if bytes.len() < 32 {
        return count_byte_set_scalar(bytes, needles);
    }
    let broadcasts = needles.map(|needle| _mm256_set1_epi8((needle).cast_signed()));
    let classify = |input: __m256i| {
        let mut matched = _mm256_cmpeq_epi8(input, broadcasts[0]);
        for &broadcast in &broadcasts[1..] {
            matched = _mm256_or_si256(matched, _mm256_cmpeq_epi8(input, broadcast));
        }
        matched
    };
    let (mut count, tail) = if bytes.len() < 256 {
        let mut chunks = bytes.chunks_exact(32);
        let mut count = 0usize;
        for chunk in chunks.by_ref() {
            let input = load256(chunk.try_into().expect("chunks_exact guarantees width"));
            count += _mm256_movemask_epi8(classify(input)).count_ones() as usize;
        }
        (count, chunks.remainder().len())
    } else {
        count_byte_set_lanes_avx2(bytes, classify)
    };
    if tail != 0 {
        // The last 32 bytes overlap counted bytes. Keep only the high `tail`
        // lanes of the match mask.
        let last: &[u8; 32] = bytes[bytes.len() - 32..]
            .try_into()
            .expect("the input holds at least 32 bytes");
        let matched = (_mm256_movemask_epi8(classify(load256(last)))).cast_unsigned();
        count += (matched >> (32 - tail)).count_ones() as usize;
    }
    count
}

/// Count the match lanes of every whole 32-byte vector, returning the count
/// and the number of trailing bytes left uncounted.
///
/// `classify` returns 0xff in each matching lane. Each byte counter subtracts
/// one mask per vector, so the counters are summed before they pass 255.
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
#[inline]
fn count_byte_set_lanes_avx2(
    bytes: &[u8],
    classify: impl Fn(core::arch::x86_64::__m256i) -> core::arch::x86_64::__m256i,
) -> (usize, usize) {
    use core::arch::x86_64::*;

    let zero = _mm256_setzero_si256();
    let mut totals = zero;
    let mut blocks = bytes.chunks_exact(252 * 32);
    for block in blocks.by_ref() {
        let mut byte_counts = [zero; 4];
        for chunk in block.chunks_exact(128) {
            for (lane, offset) in [0, 32, 64, 96].into_iter().enumerate() {
                let input = load256(
                    chunk[offset..offset + 32]
                        .try_into()
                        .expect("fixed-width chunk"),
                );
                byte_counts[lane] = _mm256_sub_epi8(byte_counts[lane], classify(input));
            }
        }
        let byte_counts = _mm256_add_epi8(
            _mm256_add_epi8(byte_counts[0], byte_counts[1]),
            _mm256_add_epi8(byte_counts[2], byte_counts[3]),
        );
        totals = _mm256_add_epi64(totals, _mm256_sad_epu8(byte_counts, zero));
    }
    let mut byte_counts = [zero; 2];
    let mut wide = blocks.remainder().chunks_exact(64);
    for chunk in wide.by_ref() {
        for (lane, offset) in [0, 32].into_iter().enumerate() {
            let input = load256(
                chunk[offset..offset + 32]
                    .try_into()
                    .expect("fixed-width chunk"),
            );
            byte_counts[lane] = _mm256_sub_epi8(byte_counts[lane], classify(input));
        }
    }
    let mut remainder = wide.remainder().chunks_exact(32);
    for chunk in remainder.by_ref() {
        let input = load256(chunk.try_into().expect("chunks_exact guarantees width"));
        byte_counts[0] = _mm256_sub_epi8(byte_counts[0], classify(input));
    }
    totals = _mm256_add_epi64(
        totals,
        _mm256_sad_epu8(_mm256_add_epi8(byte_counts[0], byte_counts[1]), zero),
    );
    let mut lanes = [0u64; 4];
    // SAFETY: `lanes` provides the 32 writable bytes required by the store.
    unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), totals) };
    (
        lanes.iter().sum::<u64>() as usize,
        remainder.remainder().len(),
    )
}

/// Count the bytes of an ASCII set with two nibble lookups per byte.
///
/// Bit `h` of `low[l]` is set when byte `h << 4 | l` is in the set. The high
/// nibble `h` looks up bit `h`, so a byte is in the set when the two lookups
/// share a bit. A byte at or above 0x80 looks up zero for its high nibble.
#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
fn count_ascii_set_avx2(bytes: &[u8], low: &[u8; 16]) -> usize {
    use core::arch::x86_64::*;

    const HIGH: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 0, 0, 0, 0, 0, 0, 0, 0];
    let in_set = |byte: u8| low[usize::from(byte & 15)] & HIGH[usize::from(byte >> 4)] != 0;
    if bytes.len() < 32 {
        return bytes.iter().filter(|&&byte| in_set(byte)).count();
    }
    let low_table = _mm256_broadcastsi128_si256(load128(low));
    let high_table = _mm256_broadcastsi128_si256(load128(&HIGH));
    let nibble = _mm256_set1_epi8(15);
    let one = _mm256_set1_epi8(1);
    let zero = _mm256_setzero_si256();
    // A lane index with the top bit set looks up zero, so the low lookup
    // needs no mask: a byte at or above 0x80 misses in both tables.
    let classify = |input: __m256i| {
        _mm256_and_si256(
            _mm256_shuffle_epi8(low_table, input),
            _mm256_shuffle_epi8(
                high_table,
                _mm256_and_si256(_mm256_srli_epi16(input, 4), nibble),
            ),
        )
    };
    let mut totals = zero;
    let mut blocks = bytes.chunks_exact(252 * 32);
    for block in blocks.by_ref() {
        let mut byte_counts = zero;
        for chunk in block.chunks_exact(128) {
            for offset in [0, 32, 64, 96] {
                let input = load256(
                    chunk[offset..offset + 32]
                        .try_into()
                        .expect("fixed-width chunk"),
                );
                byte_counts = _mm256_add_epi8(byte_counts, _mm256_min_epu8(classify(input), one));
            }
        }
        totals = _mm256_add_epi64(totals, _mm256_sad_epu8(byte_counts, zero));
    }
    let mut byte_counts = zero;
    let mut wide = blocks.remainder().chunks_exact(128);
    for chunk in wide.by_ref() {
        for offset in [0, 32, 64, 96] {
            let input = load256(
                chunk[offset..offset + 32]
                    .try_into()
                    .expect("fixed-width chunk"),
            );
            byte_counts = _mm256_add_epi8(byte_counts, _mm256_min_epu8(classify(input), one));
        }
    }
    let mut remainder = wide.remainder().chunks_exact(32);
    for chunk in remainder.by_ref() {
        let input = load256(chunk.try_into().expect("chunks_exact guarantees width"));
        byte_counts = _mm256_add_epi8(byte_counts, _mm256_min_epu8(classify(input), one));
    }
    totals = _mm256_add_epi64(totals, _mm256_sad_epu8(byte_counts, zero));
    let mut lanes = [0u64; 4];
    // SAFETY: `lanes` provides the 32 writable bytes required by the store.
    unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), totals) };
    let tail = remainder.remainder().len();
    let mut count = lanes.iter().sum::<u64>() as usize;
    if tail != 0 {
        // The last 32 bytes overlap counted bytes. Keep only the high `tail`
        // lanes of the match mask.
        let last: &[u8; 32] = bytes[bytes.len() - 32..]
            .try_into()
            .expect("the input holds at least 32 bytes");
        let misses = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(classify(load256(last)), zero)))
            .cast_unsigned();
        count += (!misses >> (32 - tail)).count_ones() as usize;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_set_count_matches_scalar_across_chunk_boundaries() {
        let cycle = (0u8..=255).cycle().take(20_000).collect::<Vec<_>>();
        let dense = b"[x]\xff{,}".repeat(3_000);
        for len in [
            0, 1, 31, 32, 33, 127, 128, 129, 1_037, 8_063, 8_064, 8_065, 8_200, 20_000,
        ] {
            for bytes in [&cycle[..len], &dense[..len]] {
                let needles = [b'[', b']', b'{', b'}', b',', b':'];
                assert_eq!(
                    count_byte_set(bytes, &needles),
                    count_byte_set_scalar(bytes, &needles)
                );
                let needles = [b'\0', b'x', 0x7f];
                assert_eq!(
                    count_byte_set(bytes, &needles),
                    count_byte_set_scalar(bytes, &needles)
                );
                let needles = [b'x', 0xff, b','];
                assert_eq!(
                    count_byte_set(bytes, &needles),
                    count_byte_set_scalar(bytes, &needles)
                );
            }
        }
    }

    #[test]
    fn single_byte_count_handles_dense_accumulator_boundaries() {
        for len in [0, 31, 32, 127, 128, 8_063, 8_064, 8_065, 65_537] {
            let bytes = vec![b','; len];
            assert_eq!(count_byte(&bytes, b','), len);
            assert_eq!(count_byte(&bytes, b':'), 0);
        }
    }

    #[expect(
        clippy::naive_bytecount,
        reason = "the scalar count is an independent oracle for the optimized byte counter"
    )]
    #[test]
    fn byte_count_reaches_matches_a_full_count() {
        let cycle = (0u8..=255).cycle().take(1_200).collect::<Vec<_>>();
        for len in [
            0, 1, 31, 32, 33, 127, 128, 129, 200, 255, 256, 511, 512, 1_200,
        ] {
            let bytes = &cycle[..len];
            for needle in [0u8, 7, 200, 255] {
                let total = bytes.iter().filter(|&&byte| byte == needle).count();
                for limit in [0, 1, 2, 3, 4, 5] {
                    assert_eq!(
                        byte_count_reaches(bytes, needle, limit),
                        total >= limit,
                        "len={len} needle={needle} limit={limit}"
                    );
                }
            }
        }
    }

    #[test]
    fn byte_set_count_handles_dense_accumulator_boundaries() {
        let dense = b"[]\xff".repeat(22_000);
        for len in [
            31,
            32,
            33,
            95,
            96,
            97,
            8_063,
            8_064,
            8_065,
            8_064 + 8_000,
            65_537,
        ] {
            let bytes = &dense[..len];
            let brackets = bytes.iter().filter(|&&byte| byte != 0xff).count();
            assert_eq!(count_byte_set(bytes, b"[]"), brackets);
            assert_eq!(count_byte_set(bytes, &[b'[', b']', 0xff]), len);
        }
    }

    #[test]
    fn byte_set_find_matches_scalar_across_chunk_boundaries() {
        let bytes = (0u8..=255).cycle().take(1_037).collect::<Vec<_>>();
        let needles = [b'?', b'&'];
        for from in [0, 31, 32, 33, 1_000, bytes.len(), bytes.len() + 1] {
            let expected = bytes[from.min(bytes.len())..]
                .iter()
                .position(|byte| needles.contains(byte))
                .map(|at| from.min(bytes.len()) + at);
            assert_eq!(find_byte_set(&bytes, from, &needles), expected);
        }
    }

    #[test]
    fn fixed_scanner_streams_respect_tails_skips_and_seconds() {
        for (needles, seconds, alphabet) in [
            ([b'a', b'q', b'z'], [0, b'u', 0], b"xxaqqurqz.za".as_slice()),
            (
                [0xd0, b'q', 0x7f],
                [0x9f, b'u', 0xd0],
                b"\xd0\x9f\x7f\xd0q\xd0\x8fuq\x7fz".as_slice(),
            ),
        ] {
            let scanner = FixedByteSetScanner::new_with_required_seconds(needles, seconds);
            check_stream(&scanner, &needles, &seconds, alphabet);
            check_stream(
                &FixedByteSetScanner::new(needles),
                &needles,
                &[0; 3],
                alphabet,
            );
        }
        let needles = *b"abcdefghq";
        let seconds = [0, b'a', 0, 0, b'q', 0, 0, 0, b'u'];
        let scanner = FixedByteSetScanner::new_with_required_seconds(needles, seconds);
        check_stream(&scanner, &needles, &seconds, b"xbaqeqqu.ebaq");

        let mut sparse = vec![b'x'; 700];
        sparse[250] = b'q';
        sparse[400..402].copy_from_slice(b"qu");
        sparse[650] = b'c';
        assert_eq!(
            scanner.matches(&sparse).collect::<Vec<_>>(),
            [400, 650],
            "openers in a few blocks only"
        );
    }

    fn check_stream<const N: usize>(
        scanner: &FixedByteSetScanner<N>,
        needles: &[u8; N],
        seconds: &[u8; N],
        alphabet: &[u8],
    ) {
        for len in [0, 1, 127, 128, 129, 255, 256, 300, 1_000] {
            let bytes = (0..len)
                .map(|index: usize| alphabet[(index * 7 + index / 13) % alphabet.len()])
                .collect::<Vec<_>>();
            let expected = (0..len)
                .filter(|&at| {
                    needles.iter().zip(seconds).any(|(&needle, &second)| {
                        bytes[at] == needle && (second == 0 || bytes.get(at + 1) == Some(&second))
                    })
                })
                .collect::<Vec<_>>();
            assert_eq!(
                scanner.matches(&bytes).collect::<Vec<_>>(),
                expected,
                "{len}"
            );
            for skip in [1, 5, 127, 128, 200] {
                let mut stream = scanner.matches(&bytes);
                let mut found = Vec::new();
                while let Some(at) = stream.next() {
                    found.push(at);
                    stream.advance_to((at + skip).min(len));
                }
                let mut want = Vec::new();
                let mut from = 0;
                for &at in &expected {
                    if at >= from {
                        want.push(at);
                        from = at + skip;
                    }
                }
                assert_eq!(found, want, "{len} skip {skip}");

                // A window consumer that hands back the rest after each one.
                let mut stream = scanner.matches(&bytes);
                let mut found = Vec::new();
                while let Some((base, mut window)) = stream.next_window() {
                    assert_ne!(window, 0);
                    let at = base + window.trailing_zeros() as usize;
                    window &= window - 1;
                    found.push(at);
                    let end = (at + skip).min(len);
                    let skipped = end - base;
                    window = if skipped < 64 {
                        window & (u64::MAX << skipped)
                    } else {
                        0
                    };
                    stream.return_window(window);
                    stream.advance_to(end);
                }
                assert_eq!(found, want, "windows {len} skip {skip}");
            }
        }
    }

    #[test]
    fn fixed_four_byte_scanner_matches_dense_and_sparse_inputs() {
        let scanner = FixedByteSetScanner::new([b'$', b'{', b'%', b'_']);
        for bytes in [
            b"no placeholder openers here".as_slice(),
            b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa$tail".as_slice(),
            b"$$$${{{{%%%%____".as_slice(),
        ] {
            for from in 0..=bytes.len() {
                assert_eq!(
                    scanner.find(bytes, from),
                    bytes[from..]
                        .iter()
                        .position(|byte| [b'$', b'{', b'%', b'_'].contains(byte))
                        .map(|offset| from + offset)
                );
            }
        }
    }

    #[test]
    fn repeated_byte_runs_are_counted_once() {
        assert_eq!(count_repeated_byte_runs(b"", b'/', 2), 0);
        assert_eq!(count_repeated_byte_runs(b"/x//y///z", b'/', 2), 2);
        assert_eq!(count_repeated_byte_runs(b"////", b'/', 2), 1);
        assert_eq!(
            count_repeated_byte_runs("-x".repeat(4_096).as_bytes(), b'-', 3),
            0
        );
        assert_eq!(
            count_repeated_byte_runs(
                format!("{}---{}", "-x".repeat(4_096), "-x".repeat(4_096)).as_bytes(),
                b'-',
                3,
            ),
            1
        );
    }
}
