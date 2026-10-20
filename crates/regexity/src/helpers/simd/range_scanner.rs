//! Byte-class scanning: [`RangeScanner`].

#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    clippy::cast_lossless,
    clippy::cast_ptr_alignment,
    clippy::ptr_as_ptr,
    reason = "SIMD intrinsics require byte<->signed and aligned-pointer casts; all uses are reviewed and property-tested against a scalar oracle"
)]

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::backend::{Backend, select_backend};
#[cfg(target_arch = "aarch64")]
use super::backend::{load_neon, neon_mask_nibbles};
#[cfg(target_arch = "x86_64")]
use super::backend::{load128, load256};

/// A reusable scanner that finds the first byte belonging to a byte class.
///
/// The class is the union of the given inclusive byte ranges, plus every byte
/// `>= 0x80` when `include_high` is set. Build it once (the CPU feature detection
/// happens here) and reuse it across calls.
#[derive(Clone, Debug)]
pub struct RangeScanner {
    ranges: Box<[(u8, u8)]>,
    include_high: bool,
    path: Path,
    /// Whether the table-driven classifier is the one this class uses.
    nibble: bool,
    /// Membership of every byte, consulted by the scalar tail of a class with
    /// enough ranges that walking the list per byte costs more than the load.
    bitmap: [u64; 4],
    /// The `pshufb`/`vqtbl1q` classifier tables for the ASCII members: `lo[l]`
    /// carries a bit per high nibble that pairs with low nibble `l`, and `hi[h]`
    /// selects that bit. A byte is an ASCII member iff `lo[b & 0xF] & hi[b >> 4]`
    /// is non-zero, which is a constant five vector operations per chunk for any
    /// class at all -- where testing the ranges directly costs two compares each.
    ///
    /// Eight bits is exactly enough because the high nibble of an ASCII byte is
    /// `0..8`: `hi[8..16]` is zero, so a byte above `0x7F` never matches the
    /// tables and is classified by [`Self::include_high`] and
    /// [`Self::high_ranges`] instead.
    nibble_lo: [u8; 16],
    nibble_hi: [u8; 16],
    /// Member ranges above `0x7F` that the `include_high` blanket does not
    /// already cover, tested per chunk in the old compare-chain way.
    ///
    /// Always empty for the classes the emitter produces: it derives its ranges
    /// from an ASCII membership test and states the high-byte policy separately
    /// (`emit::scan::range_loop_scan`). The field exists so the type stays
    /// correct for any caller, not because a caller does this.
    high_ranges: Box<[(u8, u8)]>,
}

/// Which scan loop [`RangeScanner::find_impl`] jumps to: the backend and the
/// classifier choice folded into one discriminant, so the dispatch is a single
/// jump rather than a jump followed by a test on every call.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Path {
    Scalar,
    #[cfg(target_arch = "x86_64")]
    Sse2,
    #[cfg(target_arch = "x86_64")]
    Avx2Nibble,
    #[cfg(target_arch = "x86_64")]
    Avx2Ranges,
    #[cfg(target_arch = "aarch64")]
    NeonNibble,
    #[cfg(target_arch = "aarch64")]
    NeonRanges,
}

impl Path {
    /// The loop a backend runs for a class the nibble tables can (or cannot)
    /// classify. A backend without the shuffle the tables need, and any class
    /// with a member byte above `0x7F`, falls back to the compare chain.
    fn new(backend: Backend, nibble: bool, ranges: usize) -> Self {
        // Only the SSE2 arm below consults the range count, so on a target
        // without it the parameter is genuinely unused. Discarding it here keeps
        // the signature the same on every target -- callers should not have to
        // know which arms this build has -- without warning on the ones where
        // nothing reads it.
        #[cfg(not(target_arch = "x86_64"))]
        let _ = ranges;
        match backend {
            Backend::Scalar => Self::Scalar,
            // A CPU with SSE2 but no SSSE3 (pre-2006) has no `pshufb`, so a class
            // the tables would have classified in constant time costs it two
            // compares per range per chunk instead, which past a few ranges is
            // more work per byte than the bitmap the scalar loop reads.
            //
            // The cutoff used to be twenty-five, reasoned from the instruction
            // mix because the suite could not run this arm. It can now, and
            // twenty-five was far too generous: against the scalar loop the SSE2
            // nibble path loses at three ranges (`class/sparse` -26.4%), eight
            // (`class/many-ranges` -52.4%), eleven (`class/scattered` -7.7%),
            // fifteen (-23.6%) and twenty-five (-54.8%), and wins only at two
            // (`class/stop-4`, where scalar costs +97.8%). So the measured line
            // is two, and every one of those five cases improved when it moved
            // there with nothing regressed.
            #[cfg(target_arch = "x86_64")]
            Backend::Sse2 if nibble && ranges > 2 => Self::Scalar,
            #[cfg(target_arch = "x86_64")]
            Backend::Sse2 => Self::Sse2,
            #[cfg(target_arch = "x86_64")]
            Backend::Avx2 if nibble => Self::Avx2Nibble,
            #[cfg(target_arch = "x86_64")]
            Backend::Avx2 => Self::Avx2Ranges,
            #[cfg(target_arch = "aarch64")]
            Backend::Neon if nibble => Self::NeonNibble,
            #[cfg(target_arch = "aarch64")]
            Backend::Neon => Self::NeonRanges,
        }
    }
}

/// The range count at which the nibble tables start to pay, per backend.
///
/// Below it a class is cheaper to test range by range: two compares beat a pair
/// of shuffles plus the nibble extraction, and the tables cost a build the class
/// would not otherwise pay. Where that line falls is not the same for every
/// backend, which is why this is a function of one rather than a constant.
///
/// On a vector backend it is two. Measured on the `class/*` instruction-count
/// cases, where the only case between two and four is `class/sparse` (`[qxz]`,
/// three ranges): 41,477 with the compare chain, 40,496 with the tables. At two
/// the tables win it; at four they do not get the chance. One is worse still --
/// `class/range-ascii` +13.2%, `class/stop-4` +8.9%, `class/range-ascii-short`
/// +5.4% against `class/dense` -41.1%.
///
/// On the scalar backend it is one, and the difference is not marginal. "Nibble"
/// there does not mean a shuffle at all: it means [`RangeScanner::member`] reads
/// the bitmap instead of walking the range list, and a bitmap load beats a
/// compare even for a single range. The same sweep on the forced scalar arm gives
/// `class/dense` -49.8%, `class/stop-4` -40.3%, `class/range-ascii` -29.7% and
/// `class/range-ascii-short` -27.9%, with nothing regressed. That arm is what a
/// build for a target without SIMD runs, and until the per-backend suite existed
/// nothing measured it.
///
/// SSE2 was measured at one too and came out mixed and small
/// (`class/range-ascii-short` -4.3%, `class/dense` +1.3%), so it keeps the
/// vector value; a change that trades one case against another for a few percent
/// is not one this suite can justify.
const fn nibble_min_ranges(backend: Backend) -> usize {
    match backend {
        Backend::Scalar => 1,
        #[cfg(target_arch = "x86_64")]
        Backend::Sse2 | Backend::Avx2 => 2,
        #[cfg(target_arch = "aarch64")]
        Backend::Neon => 2,
    }
}

/// Set `bitmap[lo..=hi]`, a word at a time.
fn set_bits(bitmap: &mut [u64; 4], lo: u8, hi: u8) {
    for w in (lo >> 6)..=(hi >> 6) {
        let base = u16::from(w) << 6;
        let first = u32::from(lo).saturating_sub(u32::from(base));
        let last = (u32::from(hi) - u32::from(base)).min(63);
        // `!0 >> (63 - span)` is the low `span + 1` bits; shifting it up by
        // `first` lands them on the wanted range within this word.
        bitmap[w as usize] |= (!0u64 >> (63 - (last - first))) << first;
    }
}

impl RangeScanner {
    /// Build a scanner for the union of `ranges` (each an inclusive `(lo, hi)`)
    /// plus all bytes `>= 0x80` when `include_high` is true.
    #[must_use]
    pub fn new(ranges: &[(u8, u8)], include_high: bool) -> Self {
        let high_ranges: Vec<(u8, u8)> = if include_high {
            Vec::new()
        } else {
            ranges
                .iter()
                .filter(|&&(_, hi)| hi >= 0x80)
                .map(|&(lo, hi)| (lo.max(0x80), hi))
                .collect()
        };
        let backend = select_backend();
        let nibble = high_ranges.is_empty() && ranges.len() >= nibble_min_ranges(backend);

        // The tables are only built for the classifier that will read them. A
        // scanner is built once per pattern behind a `OnceLock`, but that once
        // happens inside the measured work, so building tables a class will never
        // consult was visible in the instruction count of the small `class/*`
        // cases.
        // The tables are built only when the classifier that reads them was
        // chosen: the build walks the member bytes, and a scanner is built once
        // per pattern behind a `OnceLock` -- but that once happens inside the
        // measured work, so building tables a class will never consult was
        // visible in the instruction count of the small `class/*` cases.
        let (bitmap, nibble_lo, nibble_hi) = if nibble {
            Self::tables(ranges, include_high)
        } else {
            ([0; 4], [0; 16], [0; 16])
        };

        Self {
            ranges: ranges.to_vec().into_boxed_slice(),
            include_high,
            path: Path::new(backend, nibble, ranges.len()),
            bitmap,
            nibble,
            nibble_lo,
            nibble_hi,
            high_ranges: high_ranges.into_boxed_slice(),
        }
    }
}

/// Find the end of an ASCII word run, treating every non-ASCII byte as a stop.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn find_ascii_word_end(bytes: &[u8], from: usize) -> usize {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("sse4.2") {
        // SAFETY: the target feature was detected immediately above.
        return unsafe { find_ascii_word_end_sse42(bytes, from) };
    }
    bytes
        .get(from..)
        .and_then(|tail| {
            tail.iter()
                .position(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
        })
        .map_or(bytes.len(), |offset| from + offset)
}

/// Find the next ASCII word containing at least twelve bytes.
#[doc(hidden)]
#[must_use]
pub(crate) fn find_ascii_long_word(
    bytes: &[u8],
    from: usize,
    first: &RangeScanner,
) -> Option<(usize, usize)> {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("sse4.2") {
        // SAFETY: the target feature was detected immediately above.
        return unsafe { find_ascii_long_word_sse42(bytes, from) };
    }
    let mut at = from;
    while let Some(start) = first.find(bytes, at) {
        let end = find_ascii_word_end(bytes, start);
        if end - start >= 12 {
            return Some((start, end));
        }
        at = end;
    }
    None
}

/// Find the first run of 32 ASCII Base64 bytes.
#[doc(hidden)]
#[must_use]
pub fn find_ascii_base64_32(bytes: &[u8], from: usize) -> Option<(usize, usize)> {
    #[cfg(target_arch = "x86_64")]
    {
        // SAFETY: SSE2 is part of the x86-64 baseline.
        return unsafe { find_ascii_base64_32_sse2(bytes, from) };
    }
    #[cfg(not(target_arch = "x86_64"))]
    find_ascii_base64_32_scalar(bytes, from)
}

#[inline]
fn is_ascii_base64(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'+' || byte == b'/'
}

fn find_ascii_base64_32_scalar(bytes: &[u8], from: usize) -> Option<(usize, usize)> {
    let mut run = 0usize;
    for (offset, &byte) in bytes.get(from..)?.iter().enumerate() {
        if is_ascii_base64(byte) {
            run += 1;
            if run == 32 {
                let end = from + offset + 1;
                return Some((end - 32, end));
            }
        } else {
            run = 0;
        }
    }
    None
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
fn find_ascii_base64_32_sse2(bytes: &[u8], from: usize) -> Option<(usize, usize)> {
    use core::arch::x86_64::*;

    let in_range = |chunk: __m128i, lo: u8, hi: u8| {
        _mm_and_si128(
            _mm_cmpgt_epi8(chunk, _mm_set1_epi8((lo - 1) as i8)),
            _mm_cmpgt_epi8(_mm_set1_epi8((hi + 1) as i8), chunk),
        )
    };
    let mut at = from.min(bytes.len());
    let mut history = 0u64;
    while let Some(chunk) = bytes.get(at..at + 16) {
        let chunk: &[u8; 16] = chunk.try_into().expect("slice length was checked");
        let chunk = load128(chunk);
        let mask = _mm_movemask_epi8(_mm_or_si128(
            _mm_or_si128(in_range(chunk, b'0', b'9'), in_range(chunk, b'A', b'Z')),
            _mm_or_si128(
                _mm_or_si128(
                    _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'+' as i8)),
                    _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'/' as i8)),
                ),
                in_range(chunk, b'a', b'z'),
            ),
        )) as u64;
        let window = history | (mask << 32);
        let mut streak = window & (window >> 16);
        streak &= streak >> 1;
        streak &= streak >> 2;
        streak &= streak >> 4;
        streak &= streak >> 8;
        if streak != 0 {
            let start = at + streak.trailing_zeros() as usize - 32;
            return Some((start, start + 32));
        }
        history = window >> 16;
        at += 16;
    }
    find_ascii_base64_32_scalar(bytes, at.saturating_sub(31).max(from))
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
fn find_ascii_long_word_sse42(bytes: &[u8], from: usize) -> Option<(usize, usize)> {
    use core::arch::x86_64::*;

    let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
    let in_range = |chunk: __m128i, lo: u8, hi: u8| {
        _mm_and_si128(
            _mm_cmpgt_epi8(chunk, _mm_set1_epi8((lo - 1) as i8)),
            _mm_cmpgt_epi8(_mm_set1_epi8((hi + 1) as i8), chunk),
        )
    };
    let mut at = from.min(bytes.len());
    let mut previous = 0u32;
    while let Some(chunk) = bytes.get(at..at + 16) {
        let chunk: &[u8; 16] = chunk.try_into().expect("slice length was checked");
        let chunk = load128(chunk);
        let mask = _mm_movemask_epi8(_mm_or_si128(
            _mm_or_si128(in_range(chunk, b'0', b'9'), in_range(chunk, b'A', b'Z')),
            _mm_or_si128(
                _mm_cmpeq_epi8(chunk, _mm_set1_epi8(b'_' as i8)),
                in_range(chunk, b'a', b'z'),
            ),
        )) as u32;
        let window = previous | (mask << 16);
        let mut streak = window;
        for shift in 1..12 {
            streak &= window >> shift;
        }
        if streak != 0 {
            let candidate = at + streak.trailing_zeros() as usize - 16;
            let mut start = candidate;
            while start > from && word(bytes[start - 1]) {
                start -= 1;
            }
            return Some((start, find_ascii_word_end_sse42(bytes, candidate + 12)));
        }
        previous = mask;
        at += 16;
    }
    at = at.saturating_sub(11).max(from);
    while at < bytes.len() {
        if word(bytes[at]) {
            let start = at;
            let end = find_ascii_word_end_sse42(bytes, start);
            if end - start >= 12 {
                return Some((start, end));
            }
            at = end;
        } else {
            at += 1;
        }
    }
    None
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse4.2")]
fn find_ascii_word_end_sse42(bytes: &[u8], from: usize) -> usize {
    use core::arch::x86_64::*;

    const MODE: i32 =
        _SIDD_UBYTE_OPS | _SIDD_CMP_RANGES | _SIDD_NEGATIVE_POLARITY | _SIDD_LEAST_SIGNIFICANT;
    let ranges = _mm_setr_epi8(
        b'0' as i8, b'9' as i8, b'A' as i8, b'Z' as i8, b'_' as i8, b'_' as i8, b'a' as i8,
        b'z' as i8, 0, 0, 0, 0, 0, 0, 0, 0,
    );
    let mut at = from.min(bytes.len());
    while let Some(chunk) = bytes.get(at..at + 16) {
        let chunk: &[u8; 16] = chunk.try_into().expect("slice length was checked");
        let index = _mm_cmpestri::<MODE>(ranges, 8, load128(chunk), 16) as usize;
        if index < 16 {
            return at + index;
        }
        at += 16;
    }
    bytes[at..]
        .iter()
        .position(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_')
        .map_or(bytes.len(), |offset| at + offset)
}

impl RangeScanner {
    /// The membership bitmap and the two nibble tables for `ranges`, derived
    /// from the range list itself rather than by sweeping all 256 bytes.
    ///
    /// Only the ASCII part of a range reaches them: the high nibble of a byte
    /// above `0x7F` is `8..16`, and those entries stay blank so that
    /// [`RangeScanner::include_high`] and [`RangeScanner::high_ranges`] remain
    /// the only authority over high bytes.
    fn tables(ranges: &[(u8, u8)], include_high: bool) -> ([u64; 4], [u8; 16], [u8; 16]) {
        let mut bitmap = [0u64; 4];
        let mut nibble_lo = [0u8; 16];
        let mut nibble_hi = [0u8; 16];
        for &(lo, hi) in ranges {
            if lo > hi {
                continue;
            }
            set_bits(&mut bitmap, lo, hi);
            for b in lo..=hi.min(0x7F) {
                nibble_lo[(b & 0x0F) as usize] |= 1 << (b >> 4);
                nibble_hi[(b >> 4) as usize] |= 1 << (b >> 4);
            }
        }
        if include_high {
            set_bits(&mut bitmap, 0x80, 0xFF);
        }
        (bitmap, nibble_lo, nibble_hi)
    }

    /// Force a backend and classifier, rebuilding whatever tables that choice
    /// reads. Tests use it to hold every path against the scalar oracle on one
    /// class, which `new` cannot do: it picks exactly one.
    #[cfg(test)]
    fn force(&mut self, backend: Backend, nibble: bool) {
        self.path = Path::new(backend, nibble, self.ranges.len());
        self.nibble = nibble;
        let (bitmap, nibble_lo, nibble_hi) = Self::tables(&self.ranges, self.include_high);
        self.bitmap = bitmap;
        self.nibble_lo = nibble_lo;
        self.nibble_hi = nibble_hi;
    }

    /// Whether byte `b` is a member of the class (scalar reference predicate).
    ///
    /// Two spellings of one predicate: walking a short range list beats a bitmap
    /// load, and a bitmap beats walking a long one, so a class uses whichever
    /// suits it. Loops hoist the choice out of the loop rather than asking per
    /// byte -- asking per byte cost 3.9% on `unicode/case-fold`, whose scans are
    /// nearly all scalar tail.
    #[inline]
    fn member(&self, b: u8) -> bool {
        if self.nibble {
            return self.member_bitmap(b);
        }
        self.member_walk(b)
    }

    #[inline]
    fn member_bitmap(&self, b: u8) -> bool {
        self.bitmap[(b >> 6) as usize] >> (b & 63) & 1 != 0
    }

    #[inline]
    fn member_walk(&self, b: u8) -> bool {
        (self.include_high && b >= 0x80) || self.ranges.iter().any(|&(lo, hi)| lo <= b && b <= hi)
    }

    /// The byte offset of the first class member at or after `from`, if any.
    #[inline]
    #[must_use]
    pub fn find(&self, haystack: &[u8], from: usize) -> Option<usize> {
        self.find_impl(haystack, from, false)
    }

    /// The first position whose byte belongs to this class and whose following
    /// byte belongs to `second`.
    #[inline]
    #[must_use]
    pub fn find_pair(&self, second: &Self, haystack: &[u8], from: usize) -> Option<usize> {
        if from >= haystack.len().saturating_sub(1) {
            return None;
        }
        #[cfg(target_arch = "x86_64")]
        if self.path == Path::Avx2Nibble
            && second.path == Path::Avx2Nibble
            && !self.include_high
            && !second.include_high
        {
            // SAFETY: both paths are selected only after AVX2 detection.
            return unsafe { self.find_pair_avx2_nibble(second, haystack, from) };
        }
        #[cfg(target_arch = "x86_64")]
        if self.path == Path::Avx2Ranges && second.path == Path::Avx2Ranges {
            if !self.include_high
                && !second.include_high
                && let ([first], [next]) = (&*self.ranges, &*second.ranges)
            {
                // Keep the bounds in registers instead of walking two boxed
                // range slices for every vector.
                // SAFETY: both paths are selected only after AVX2 detection.
                return unsafe { Self::find_pair_avx2_single(*first, *next, haystack, from) };
            }
            // SAFETY: both paths are selected only after AVX2 detection.
            return unsafe { self.find_pair_avx2::<false, false>(second, haystack, from) };
        }
        #[cfg(target_arch = "x86_64")]
        match (self.path, second.path) {
            (Path::Avx2Ranges, Path::Avx2Nibble) => {
                // SAFETY: both classifier paths require detected AVX2 support.
                return unsafe { self.find_pair_avx2::<false, true>(second, haystack, from) };
            }
            (Path::Avx2Nibble, Path::Avx2Ranges) => {
                // SAFETY: both classifier paths require detected AVX2 support.
                return unsafe { self.find_pair_avx2::<true, false>(second, haystack, from) };
            }
            (Path::Avx2Nibble, Path::Avx2Nibble) => {
                // SAFETY: both classifier paths require detected AVX2 support.
                return unsafe { self.find_pair_avx2::<true, true>(second, haystack, from) };
            }
            _ => {}
        }
        let mut at = from;
        while let Some(candidate) = self.find(haystack, at) {
            if haystack
                .get(candidate + 1)
                .is_some_and(|&byte| second.member(byte))
            {
                return Some(candidate);
            }
            at = candidate + 1;
        }
        None
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2_nibble(&self, second: &Self, haystack: &[u8], from: usize) -> Option<usize> {
        use core::arch::x86_64::*;

        const LANES: usize = 32;
        let first_lo = _mm256_broadcastsi128_si256(load128(&self.nibble_lo));
        let first_hi = _mm256_broadcastsi128_si256(load128(&self.nibble_hi));
        let second_lo = _mm256_broadcastsi128_si256(load128(&second.nibble_lo));
        let second_hi = _mm256_broadcastsi128_si256(load128(&second.nibble_hi));
        let low_nibble = _mm256_set1_epi8(0x0F);
        let zero = _mm256_setzero_si256();
        let classify = |bytes, lo, hi| {
            let idx_lo = _mm256_and_si256(bytes, low_nibble);
            let idx_hi = _mm256_and_si256(_mm256_srli_epi16(bytes, 4), low_nibble);
            let selected = _mm256_and_si256(
                _mm256_shuffle_epi8(lo, idx_lo),
                _mm256_shuffle_epi8(hi, idx_hi),
            );
            _mm256_cmpeq_epi8(selected, zero)
        };

        let mut at = from;
        while haystack.len().saturating_sub(at) > LANES {
            // SAFETY: the loop condition leaves one extra byte for the shifted load.
            let first_bytes = unsafe { _mm256_loadu_si256(haystack.as_ptr().add(at).cast()) };
            let second_bytes = unsafe { _mm256_loadu_si256(haystack.as_ptr().add(at + 1).cast()) };
            let nonmembers = _mm256_or_si256(
                classify(first_bytes, first_lo, first_hi),
                classify(second_bytes, second_lo, second_hi),
            );
            let mask = !(_mm256_movemask_epi8(nonmembers) as u32);
            if mask != 0 {
                return Some(at + mask.trailing_zeros() as usize);
            }
            at += LANES;
        }
        while at + 1 < haystack.len() {
            if self.member(haystack[at]) && second.member(haystack[at + 1]) {
                return Some(at);
            }
            at += 1;
        }
        None
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2_single(
        (first_lo, first_hi): (u8, u8),
        (second_lo, second_hi): (u8, u8),
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        const LANES: usize = 32;
        let first_lo_v = _mm256_set1_epi8(first_lo as i8);
        let first_hi_v = _mm256_set1_epi8(first_hi as i8);
        let second_lo_v = _mm256_set1_epi8(second_lo as i8);
        let second_hi_v = _mm256_set1_epi8(second_hi as i8);
        let mut at = from;
        while haystack.len().saturating_sub(at) > LANES {
            // SAFETY: the loop condition proves that both overlapping
            // 32-byte loads are within the haystack.
            let first_bytes = unsafe { _mm256_loadu_si256(haystack.as_ptr().add(at).cast()) };
            let second_bytes = unsafe { _mm256_loadu_si256(haystack.as_ptr().add(at + 1).cast()) };
            let first_members = _mm256_and_si256(
                _mm256_cmpeq_epi8(_mm256_max_epu8(first_bytes, first_lo_v), first_bytes),
                _mm256_cmpeq_epi8(_mm256_min_epu8(first_bytes, first_hi_v), first_bytes),
            );
            let second_members = _mm256_and_si256(
                _mm256_cmpeq_epi8(_mm256_max_epu8(second_bytes, second_lo_v), second_bytes),
                _mm256_cmpeq_epi8(_mm256_min_epu8(second_bytes, second_hi_v), second_bytes),
            );
            let mask = _mm256_movemask_epi8(_mm256_and_si256(first_members, second_members)) as u32;
            if mask != 0 {
                return Some(at + mask.trailing_zeros() as usize);
            }
            at += LANES;
        }
        while at < haystack.len().saturating_sub(1) {
            if (first_lo..=first_hi).contains(&haystack[at])
                && (second_lo..=second_hi).contains(&haystack[at + 1])
            {
                return Some(at);
            }
            at += 1;
        }
        None
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2<const FIRST_NIBBLE: bool, const SECOND_NIBBLE: bool>(
        &self,
        second: &Self,
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        const LANES: usize = 32;
        let tables = |scanner: &Self, nibble| {
            if nibble {
                (
                    _mm256_broadcastsi128_si256(load128(&scanner.nibble_lo)),
                    _mm256_broadcastsi128_si256(load128(&scanner.nibble_hi)),
                )
            } else {
                (_mm256_setzero_si256(), _mm256_setzero_si256())
            }
        };
        let (first_lo, first_hi) = tables(self, FIRST_NIBBLE);
        let (second_lo, second_hi) = tables(second, SECOND_NIBBLE);
        let mut at = from;
        while haystack.len().saturating_sub(at) > LANES {
            // SAFETY: the loop condition proves that both overlapping
            // 32-byte loads are within the haystack.
            let first_bytes =
                unsafe { _mm256_loadu_si256(haystack.as_ptr().wrapping_add(at).cast()) };
            // SAFETY: the extra byte required by the loop bounds covers this shift.
            let second_bytes =
                unsafe { _mm256_loadu_si256(haystack.as_ptr().wrapping_add(at + 1).cast()) };
            let first_members =
                self.pair_members_avx2::<FIRST_NIBBLE>(first_bytes, first_lo, first_hi);
            let second_members =
                second.pair_members_avx2::<SECOND_NIBBLE>(second_bytes, second_lo, second_hi);
            let mask = _mm256_movemask_epi8(_mm256_and_si256(first_members, second_members)) as u32;
            if mask != 0 {
                return Some(at + mask.trailing_zeros() as usize);
            }
            at += LANES;
        }
        while at < haystack.len().saturating_sub(1) {
            if self.member(haystack[at]) && second.member(haystack[at + 1]) {
                return Some(at);
            }
            at += 1;
        }
        None
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[inline]
    fn pair_members_avx2<const NIBBLE: bool>(
        &self,
        bytes: core::arch::x86_64::__m256i,
        lo_table: core::arch::x86_64::__m256i,
        hi_table: core::arch::x86_64::__m256i,
    ) -> core::arch::x86_64::__m256i {
        use core::arch::x86_64::*;

        // Specialize the two classifiers independently, outside the scan loop.
        let mut members = if NIBBLE {
            let low_nibble = _mm256_set1_epi8(0x0F);
            let selected = _mm256_and_si256(
                _mm256_shuffle_epi8(lo_table, _mm256_and_si256(bytes, low_nibble)),
                _mm256_shuffle_epi8(
                    hi_table,
                    _mm256_and_si256(_mm256_srli_epi16(bytes, 4), low_nibble),
                ),
            );
            _mm256_xor_si256(
                _mm256_cmpeq_epi8(selected, _mm256_setzero_si256()),
                _mm256_set1_epi8(-1),
            )
        } else {
            let mut members = _mm256_setzero_si256();
            for &(lo, hi) in &self.ranges {
                let ge =
                    _mm256_cmpeq_epi8(_mm256_max_epu8(bytes, _mm256_set1_epi8(lo as i8)), bytes);
                let le =
                    _mm256_cmpeq_epi8(_mm256_min_epu8(bytes, _mm256_set1_epi8(hi as i8)), bytes);
                members = _mm256_or_si256(members, _mm256_and_si256(ge, le));
            }
            members
        };
        if self.include_high {
            members = _mm256_or_si256(
                members,
                _mm256_cmpeq_epi8(
                    _mm256_max_epu8(bytes, _mm256_set1_epi8(0x80u8 as i8)),
                    bytes,
                ),
            );
        }
        members
    }

    /// The byte offset of the first **non**-member at or after `from`, if any.
    ///
    /// This is what ends a loop over a positive character class: the run
    /// continues while bytes are members, so the first non-member is the end.
    /// Every backend computes it by inverting the movemask, so it costs one
    /// extra instruction per chunk over [`Self::find`].
    #[inline]
    #[must_use]
    pub fn find_complement(&self, haystack: &[u8], from: usize) -> Option<usize> {
        self.find_impl(haystack, from, true)
    }

    /// The last class member in `floor..before`.
    #[inline]
    #[must_use]
    pub fn rfind(&self, haystack: &[u8], floor: usize, before: usize) -> Option<usize> {
        let range = haystack.get(floor..before)?;
        #[cfg(target_arch = "x86_64")]
        if self.path == Path::Avx2Nibble {
            // SAFETY: this path is selected only after AVX2 detection.
            return unsafe { self.rfind_avx2(range) }.map(|offset| floor + offset);
        }
        let offset = if self.nibble {
            range.iter().rposition(|&byte| self.member_bitmap(byte))
        } else {
            range.iter().rposition(|&byte| self.member_walk(byte))
        };
        offset.map(|offset| floor + offset)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn rfind_avx2(&self, haystack: &[u8]) -> Option<usize> {
        use core::arch::x86_64::*;

        const LANES: usize = 32;
        let lo_tbl = _mm256_broadcastsi128_si256(load128(&self.nibble_lo));
        let hi_tbl = _mm256_broadcastsi128_si256(load128(&self.nibble_hi));
        let low_nibble = _mm256_set1_epi8(0x0F);
        let zero = _mm256_setzero_si256();
        let high = _mm256_set1_epi8(0x80u8 as i8);
        let mut end = haystack.len();
        while end >= LANES {
            let start = end - LANES;
            // SAFETY: `start..end` is a complete 32-byte chunk.
            let v = unsafe { _mm256_loadu_si256(haystack.as_ptr().add(start).cast()) };
            let idx_lo = _mm256_and_si256(v, low_nibble);
            let idx_hi = _mm256_and_si256(_mm256_srli_epi16(v, 4), low_nibble);
            let selected = _mm256_and_si256(
                _mm256_shuffle_epi8(lo_tbl, idx_lo),
                _mm256_shuffle_epi8(hi_tbl, idx_hi),
            );
            let mut mask = !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(selected, zero)) as u32);
            if self.include_high {
                mask |= _mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_max_epu8(v, high), v)) as u32;
            }
            for &(lo, hi) in &self.high_ranges {
                let ge = _mm256_cmpeq_epi8(_mm256_max_epu8(v, _mm256_set1_epi8(lo as i8)), v);
                let le = _mm256_cmpeq_epi8(_mm256_min_epu8(v, _mm256_set1_epi8(hi as i8)), v);
                mask |= _mm256_movemask_epi8(_mm256_and_si256(ge, le)) as u32;
            }
            if mask != 0 {
                return Some(start + (31 - mask.leading_zeros()) as usize);
            }
            end = start;
        }
        haystack[..end]
            .iter()
            .rposition(|&byte| self.member_bitmap(byte))
    }

    /// Find the first run of at least `min` consecutive class members.
    #[inline]
    #[must_use]
    pub fn find_run(&self, haystack: &[u8], from: usize, min: usize) -> Option<usize> {
        if min == 0 {
            return (from <= haystack.len()).then_some(from);
        }
        if min <= 32 {
            match self.path {
                #[cfg(target_arch = "x86_64")]
                Path::Avx2Nibble => {
                    // SAFETY: this path is selected only after AVX2 detection.
                    return unsafe { self.find_run_avx2(haystack, from, min, true) };
                }
                #[cfg(target_arch = "x86_64")]
                Path::Avx2Ranges => {
                    // SAFETY: this path is selected only after AVX2 detection.
                    return unsafe { self.find_run_avx2(haystack, from, min, false) };
                }
                _ => {}
            }
        }
        self.find_run_scalar(haystack, from, min)
    }

    /// Count maximal member runs whose length is at least `min`.
    #[inline(never)]
    #[must_use]
    pub fn count_runs(&self, haystack: &[u8], min: usize) -> usize {
        if min > 0 {
            match self.path {
                #[cfg(target_arch = "x86_64")]
                Path::Avx2Nibble | Path::Avx2Ranges => {
                    // SAFETY: both paths require AVX2 detection at construction.
                    return unsafe { self.count_runs_avx2(haystack, min) };
                }
                _ => {}
            }
        }
        let mut count = 0;
        let mut run = 0;
        if self.nibble {
            for &byte in haystack {
                if self.member_bitmap(byte) {
                    run += 1;
                } else {
                    count += usize::from(run >= min);
                    run = 0;
                }
            }
        } else {
            for &byte in haystack {
                if self.member_walk(byte) {
                    run += 1;
                } else {
                    count += usize::from(run >= min);
                    run = 0;
                }
            }
        }
        count + usize::from(run >= min)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn count_runs_avx2(&self, haystack: &[u8], min: usize) -> usize {
        let (chunks, _) = haystack.as_chunks::<32>();
        let mut count = 0usize;
        let mut run = 0usize;
        let mut at = 0usize;
        let mut chunk = 0usize;
        if min == 1 {
            while chunks.len() - chunk >= 2 {
                let first = load256(&chunks[chunk]);
                let second = load256(&chunks[chunk + 1]);
                let members = u64::from(self.member_mask_avx2(first, self.nibble))
                    | (u64::from(self.member_mask_avx2(second, self.nibble)) << 32);
                count += (members & !((members << 1) | run as u64)).count_ones() as usize;
                run = (members >> 63) as usize;
                at += 64;
                chunk += 2;
            }
        }
        while chunk < chunks.len() {
            let value = load256(&chunks[chunk]);
            let members = self.member_mask_avx2(value, self.nibble);
            if min == 1 {
                let previous = usize::from(run != 0) as u32;
                count += (members & !((members << 1) | previous)).count_ones() as usize;
                run = (members >> 31) as usize;
            } else {
                let mut remaining = u64::from(members);
                while remaining != 0 {
                    let gap = remaining.trailing_zeros();
                    if gap != 0 {
                        count += usize::from(run >= min);
                        run = 0;
                        remaining >>= gap;
                    }
                    let width = remaining.trailing_ones();
                    run += width as usize;
                    remaining >>= width;
                }
                if members >> 31 == 0 {
                    count += usize::from(run >= min);
                    run = 0;
                }
            }
            at += 32;
            chunk += 1;
        }
        for &byte in &haystack[at..] {
            if self.member(byte) {
                if min == 1 {
                    count += usize::from(run == 0);
                }
                run += 1;
            } else {
                if min != 1 {
                    count += usize::from(run >= min);
                }
                run = 0;
            }
        }
        count + usize::from(min != 1 && run >= min)
    }

    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx2")]
    fn member_mask_avx2(&self, value: core::arch::x86_64::__m256i, nibble: bool) -> u32 {
        use core::arch::x86_64::*;

        let mut members = if nibble {
            let low = _mm256_broadcastsi128_si256(load128(&self.nibble_lo));
            let high = _mm256_broadcastsi128_si256(load128(&self.nibble_hi));
            let nibble_mask = _mm256_set1_epi8(0x0F);
            let selected = _mm256_and_si256(
                _mm256_shuffle_epi8(low, _mm256_and_si256(value, nibble_mask)),
                _mm256_shuffle_epi8(
                    high,
                    _mm256_and_si256(_mm256_srli_epi16(value, 4), nibble_mask),
                ),
            );
            !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(selected, _mm256_setzero_si256())) as u32)
        } else {
            let mut selected = _mm256_setzero_si256();
            for &(lo, hi) in &self.ranges {
                let ge =
                    _mm256_cmpeq_epi8(_mm256_max_epu8(value, _mm256_set1_epi8(lo as i8)), value);
                let le =
                    _mm256_cmpeq_epi8(_mm256_min_epu8(value, _mm256_set1_epi8(hi as i8)), value);
                selected = _mm256_or_si256(selected, _mm256_and_si256(ge, le));
            }
            _mm256_movemask_epi8(selected) as u32
        };
        if self.include_high {
            members |= _mm256_movemask_epi8(value) as u32;
        }
        for &(lo, hi) in &self.high_ranges {
            let ge = _mm256_cmpeq_epi8(_mm256_max_epu8(value, _mm256_set1_epi8(lo as i8)), value);
            let le = _mm256_cmpeq_epi8(_mm256_min_epu8(value, _mm256_set1_epi8(hi as i8)), value);
            members |= _mm256_movemask_epi8(_mm256_and_si256(ge, le)) as u32;
        }
        members
    }

    #[inline]
    fn find_run_scalar(&self, haystack: &[u8], from: usize, min: usize) -> Option<usize> {
        let mut run = 0usize;
        for (offset, &byte) in haystack.get(from..)?.iter().enumerate() {
            if self.member(byte) {
                run += 1;
                if run == min {
                    return Some(from + offset + 1 - min);
                }
            } else {
                run = 0;
            }
        }
        None
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_run_avx2(
        &self,
        haystack: &[u8],
        from: usize,
        min: usize,
        nibble: bool,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        const LANES: usize = 32;
        let (chunks, _) = haystack.get(from..)?.as_chunks::<LANES>();
        let mut at = from;
        let mut carry = 0usize;
        let mut chunk = 0usize;
        if let [(lo, hi)] = self.ranges.as_ref()
            && *hi < 0x80
            && !self.include_high
        {
            // Rotate this ASCII interval into the top of the positive signed
            // byte range. One addition and comparison then classify each lane.
            let bias = _mm256_set1_epi8((127u8 - hi) as i8);
            let limit = _mm256_set1_epi8((126i16 + i16::from(*lo) - i16::from(*hi)) as i8);
            let classify = |value| _mm256_cmpgt_epi8(_mm256_add_epi8(value, bias), limit);
            while chunks.len() - chunk >= 4 {
                let a = classify(load256(&chunks[chunk]));
                let b = classify(load256(&chunks[chunk + 1]));
                let c = classify(load256(&chunks[chunk + 2]));
                let d = classify(load256(&chunks[chunk + 3]));
                let members = _mm256_or_si256(_mm256_or_si256(a, b), _mm256_or_si256(c, d));
                if _mm256_movemask_epi8(members) != 0 {
                    break;
                }
                // An entirely absent prefix cannot contribute boundary carry.
                at += LANES * 4;
                chunk += 4;
            }
        }
        while chunk < chunks.len() {
            let v = load256(&chunks[chunk]);
            let members = self.member_mask_avx2(v, nibble);
            if members == 0 {
                // An empty chunk severs any run carried from the previous one.
                carry = 0;
                at += LANES;
                chunk += 1;
                continue;
            }
            if carry + members.trailing_ones() as usize >= min {
                return Some(at - carry);
            }
            if members != 0 {
                // Double the proven run width, then cover the remaining suffix.
                let mut starts = members;
                let mut width = 1;
                while width * 2 <= min {
                    starts &= starts >> width;
                    width *= 2;
                }
                starts &= starts >> (min - width);
                if starts != 0 {
                    return Some(at + starts.trailing_zeros() as usize);
                }
            }
            // No complete run remains in this chunk, so its suffix is shorter
            // than min and is the only state needed by the next disjoint load.
            carry = members.leading_ones() as usize;
            at += LANES;
            chunk += 1;
        }
        for (offset, &byte) in haystack.get(at..)?.iter().enumerate() {
            if self.member(byte) {
                carry += 1;
                if carry == min {
                    return Some(at + offset + 1 - min);
                }
            } else {
                carry = 0;
            }
        }
        None
    }

    // `inline(always)`, not `inline`: the whole point is that the chosen scan loop
    // lands in the caller. Left to its own judgement the compiler stopped inlining
    // this once the second classifier was added, and the resulting call cost 15%
    // on `class/range-ascii` -- a case whose runs are short enough that the call
    // is a large share of the scan.
    #[expect(clippy::inline_always, reason = "measured: see above")]
    #[inline(always)]
    fn find_impl(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        if from >= haystack.len() {
            return None;
        }
        match self.path {
            Path::Scalar => self.find_scalar(haystack, from, negate),
            #[cfg(target_arch = "x86_64")]
            // SAFETY: SSE2 is part of the x86_64 baseline, so these intrinsics are
            // always available on this target.
            Path::Sse2 => unsafe { self.find_sse2(haystack, from, negate) },
            // SAFETY: a path is only ever reachable when the feature it needs was
            // confirmed present -- by `select_backend` in production, and by
            // `test_backends` (which filters through that same detection) in tests.
            #[cfg(target_arch = "x86_64")]
            Path::Avx2Nibble => unsafe { self.find_avx2(haystack, from, negate) },
            #[cfg(target_arch = "x86_64")]
            // SAFETY: as above -- `Avx2Ranges` means AVX2 was confirmed present.
            Path::Avx2Ranges => unsafe { self.find_avx2_ranges(haystack, from, negate) },
            #[cfg(target_arch = "aarch64")]
            Path::NeonNibble => unsafe { self.find_neon(haystack, from, negate) },
            #[cfg(target_arch = "aarch64")]
            // SAFETY: NEON is part of the AArch64 baseline.
            Path::NeonRanges => unsafe { self.find_neon_ranges(haystack, from, negate) },
        }
    }

    /// Portable scalar reference: also the fallback on non-x86_64 targets and the
    /// oracle the SIMD paths are tested against.
    #[inline]
    fn find_scalar(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        haystack[from..]
            .iter()
            .position(|&b| self.member(b) != negate)
            .map(|i| i + from)
    }

    /// Scan the bytes `haystack[from..from+len]` one at a time (used for the tail
    /// that does not fill a full SIMD register).
    #[inline]
    fn find_scalar_range(
        &self,
        haystack: &[u8],
        from: usize,
        end: usize,
        negate: bool,
    ) -> Option<usize> {
        (from..end).find(|&i| self.member(haystack[i]) != negate)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse2")]
    fn find_sse2(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        use core::arch::x86_64::*;
        const LANES: usize = 16;
        let high = _mm_set1_epi8(0x80u8 as i8);
        let (chunks, _) = haystack[from..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let v = load128(c);
            let mut acc = _mm_setzero_si128();
            for &(lo, hi) in &self.ranges {
                let lo_v = _mm_set1_epi8(lo as i8);
                let hi_v = _mm_set1_epi8(hi as i8);
                // Unsigned range test via unsigned min/max + equality, which
                // sidesteps the signedness of `_mm_cmpgt_epi8`.
                let ge = _mm_cmpeq_epi8(_mm_max_epu8(v, lo_v), v);
                let le = _mm_cmpeq_epi8(_mm_min_epu8(v, hi_v), v);
                acc = _mm_or_si128(acc, _mm_and_si128(ge, le));
            }
            if self.include_high {
                let hi_mask = _mm_cmpeq_epi8(_mm_max_epu8(v, high), v);
                acc = _mm_or_si128(acc, hi_mask);
            }
            // `_mm_movemask_epi8` fills only the low 16 bits, so the inverted
            // mask must be re-masked to avoid a match in a lane that does not
            // exist.
            let mut mask = _mm_movemask_epi8(acc) as u32;
            if negate {
                mask = !mask & 0xFFFF;
            }
            if mask != 0 {
                return Some(from + n * LANES + mask.trailing_zeros() as usize);
            }
        }
        let done = chunks.len() * LANES;
        self.find_scalar_range(haystack, from + done, haystack.len(), negate)
    }

    /// The table-driven classifier: two `pshufb` lookups and an `and` decide
    /// every byte of the chunk at once, whatever the class contains.
    ///
    /// This is the same primitive `CiTeddy` uses for its fingerprint buckets,
    /// applied to membership instead. Its cost does not depend on how many
    /// ranges the class has, which is what the compare-chain backends cannot say:
    /// they pay two compares per range per chunk, and that is the whole reason
    /// the emitter caps the range count before it will vectorise a class.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "ssse3")]
    #[inline(never)]
    fn find_ssse3(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        use core::arch::x86_64::*;
        const LANES: usize = 16;
        let lo_tbl = load128(&self.nibble_lo);
        let hi_tbl = load128(&self.nibble_hi);
        let low_nibble = _mm_set1_epi8(0x0F);
        let zero = _mm_setzero_si128();
        let high = _mm_set1_epi8(0x80u8 as i8);
        let (chunks, _) = haystack[from..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let v = load128(c);
            // `_mm_srli_epi16` shifts 16-bit lanes, so each byte's high nibble
            // lands in the low nibble of its own lane with the neighbour's bits
            // above it; the mask removes those.
            let idx_lo = _mm_and_si128(v, low_nibble);
            let idx_hi = _mm_and_si128(_mm_srli_epi16(v, 4), low_nibble);
            let sel = _mm_and_si128(
                _mm_shuffle_epi8(lo_tbl, idx_lo),
                _mm_shuffle_epi8(hi_tbl, idx_hi),
            );
            // `cmpeq` marks the *non*-members, so the movemask is inverted to
            // get the members; the re-mask keeps the 16 lanes that exist.
            let mut mask = !(_mm_movemask_epi8(_mm_cmpeq_epi8(sel, zero)) as u32) & 0xFFFF;
            if self.include_high {
                mask |= _mm_movemask_epi8(_mm_cmpeq_epi8(_mm_max_epu8(v, high), v)) as u32;
            }
            for &(lo, hi) in &self.high_ranges {
                let ge = _mm_cmpeq_epi8(_mm_max_epu8(v, _mm_set1_epi8(lo as i8)), v);
                let le = _mm_cmpeq_epi8(_mm_min_epu8(v, _mm_set1_epi8(hi as i8)), v);
                mask |= _mm_movemask_epi8(_mm_and_si128(ge, le)) as u32;
            }
            if negate {
                mask = !mask & 0xFFFF;
            }
            if mask != 0 {
                return Some(from + n * LANES + mask.trailing_zeros() as usize);
            }
        }
        let done = chunks.len() * LANES;
        self.find_scalar_range(haystack, from + done, haystack.len(), negate)
    }

    /// The compare-chain classifier: two compares per range per chunk.
    ///
    /// Kept alongside the table-driven one because it is cheaper for a class
    /// with few ranges, and because it is the only one that can express a member
    /// byte above `0x7F`. [`Self::nibble`] decides.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_avx2_ranges(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        use core::arch::x86_64::*;
        const LANES: usize = 32;
        let high = _mm256_set1_epi8(0x80u8 as i8);
        let (chunks, _) = haystack[from..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let v = load256(c);
            let mut acc = _mm256_setzero_si256();
            for &(lo, hi) in &self.ranges {
                let lo_v = _mm256_set1_epi8(lo as i8);
                let hi_v = _mm256_set1_epi8(hi as i8);
                let ge = _mm256_cmpeq_epi8(_mm256_max_epu8(v, lo_v), v);
                let le = _mm256_cmpeq_epi8(_mm256_min_epu8(v, hi_v), v);
                acc = _mm256_or_si256(acc, _mm256_and_si256(ge, le));
            }
            if self.include_high {
                let hi_mask = _mm256_cmpeq_epi8(_mm256_max_epu8(v, high), v);
                acc = _mm256_or_si256(acc, hi_mask);
            }
            // 32 lanes exactly fill the `u32`, so no re-masking is needed here.
            let mut mask = _mm256_movemask_epi8(acc) as u32;
            if negate {
                mask = !mask;
            }
            if mask != 0 {
                return Some(from + n * LANES + mask.trailing_zeros() as usize);
            }
        }
        // Tail (< 32 bytes): an SSE2 pass then scalar.
        self.find_sse2(haystack, from + chunks.len() * LANES, negate)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[inline(never)]
    fn find_avx2(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        use core::arch::x86_64::*;
        const LANES: usize = 32;
        let high = _mm256_set1_epi8(0x80u8 as i8);
        // `_mm256_shuffle_epi8` looks up within each 128-bit half independently,
        // so each half needs its own copy of the 16-byte table.
        let lo_tbl = _mm256_broadcastsi128_si256(load128(&self.nibble_lo));
        let hi_tbl = _mm256_broadcastsi128_si256(load128(&self.nibble_hi));
        let low_nibble = _mm256_set1_epi8(0x0F);
        let zero = _mm256_setzero_si256();
        let (chunks, _) = haystack[from..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let v = load256(c);
            let idx_lo = _mm256_and_si256(v, low_nibble);
            let idx_hi = _mm256_and_si256(_mm256_srli_epi16(v, 4), low_nibble);
            let sel = _mm256_and_si256(
                _mm256_shuffle_epi8(lo_tbl, idx_lo),
                _mm256_shuffle_epi8(hi_tbl, idx_hi),
            );
            // 32 lanes exactly fill the `u32`, so no re-masking is needed here.
            let mut mask = !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(sel, zero)) as u32);
            if self.include_high {
                mask |= _mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_max_epu8(v, high), v)) as u32;
            }
            for &(lo, hi) in &self.high_ranges {
                let ge = _mm256_cmpeq_epi8(_mm256_max_epu8(v, _mm256_set1_epi8(lo as i8)), v);
                let le = _mm256_cmpeq_epi8(_mm256_min_epu8(v, _mm256_set1_epi8(hi as i8)), v);
                mask |= _mm256_movemask_epi8(_mm256_and_si256(ge, le)) as u32;
            }
            if negate {
                mask = !mask;
            }
            if mask != 0 {
                return Some(from + n * LANES + mask.trailing_zeros() as usize);
            }
        }
        // Tail (< 32 bytes): a 128-bit pass then scalar. AVX2 implies SSSE3, so
        // the tail uses the same classifier the main loop just used.
        self.find_ssse3(haystack, from + chunks.len() * LANES, negate)
    }

    /// The compare-chain classifier: two compares per range per chunk.
    ///
    /// Kept alongside the table-driven one because it is cheaper for a class
    /// with few ranges, and because it is the only one that can express a member
    /// byte above `0x7F`. [`Self::nibble`] decides.
    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    fn find_neon_ranges(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        use core::arch::aarch64::*;
        const LANES: usize = 16;
        let high = vdupq_n_u8(0x80);
        let (chunks, _) = haystack[from..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let v = load_neon(c);
            let mut acc = vdupq_n_u8(0);
            for &(lo, hi) in &self.ranges {
                // NEON has native unsigned range comparisons, so no signed-domain
                // trick (as on x86) is needed.
                let ge = vcgeq_u8(v, vdupq_n_u8(lo));
                let le = vcleq_u8(v, vdupq_n_u8(hi));
                acc = vorrq_u8(acc, vandq_u8(ge, le));
            }
            if self.include_high {
                acc = vorrq_u8(acc, vcgeq_u8(v, high));
            }
            // 16 lanes x 4 bits exactly fill the `u64`, so no re-masking is
            // needed here.
            let mut mask = neon_mask_nibbles(acc);
            if negate {
                mask = !mask;
            }
            if mask != 0 {
                return Some(from + n * LANES + (mask.trailing_zeros() as usize >> 2));
            }
        }
        let done = chunks.len() * LANES;
        self.find_scalar_range(haystack, from + done, haystack.len(), negate)
    }

    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    #[inline(never)]
    fn find_neon(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        use core::arch::aarch64::*;
        const LANES: usize = 16;
        let high = vdupq_n_u8(0x80);
        let lo_tbl = load_neon(&self.nibble_lo);
        let hi_tbl = load_neon(&self.nibble_hi);
        let low_nibble = vdupq_n_u8(0x0F);
        let (chunks, _) = haystack[from..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let v = load_neon(c);
            let sel = vandq_u8(
                vqtbl1q_u8(lo_tbl, vandq_u8(v, low_nibble)),
                vqtbl1q_u8(hi_tbl, vshrq_n_u8(v, 4)),
            );
            // `vtstq_u8(x, x)` is `x != 0` per lane, which is the membership test.
            let mut acc = vtstq_u8(sel, sel);
            if self.include_high {
                acc = vorrq_u8(acc, vcgeq_u8(v, high));
            }
            for &(lo, hi) in &self.high_ranges {
                // NEON has native unsigned range comparisons, so no signed-domain
                // trick (as on x86) is needed.
                let ge = vcgeq_u8(v, vdupq_n_u8(lo));
                let le = vcleq_u8(v, vdupq_n_u8(hi));
                acc = vorrq_u8(acc, vandq_u8(ge, le));
            }
            // 16 lanes x 4 bits exactly fill the `u64`, so no re-masking is
            // needed here.
            let mut mask = neon_mask_nibbles(acc);
            if negate {
                mask = !mask;
            }
            if mask != 0 {
                return Some(from + n * LANES + (mask.trailing_zeros() as usize >> 2));
            }
        }
        let done = chunks.len() * LANES;
        self.find_scalar_range(haystack, from + done, haystack.len(), negate)
    }
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::field_reassign_with_default,
        clippy::unwrap_used,
        clippy::unreadable_literal,
        clippy::manual_let_else,
        clippy::needless_pass_by_value,
        clippy::needless_for_each,
        reason = "test"
    )]
    use super::*;

    use alloc::vec;

    use super::super::test_rng::Rng;

    /// Class membership, stated from the range list and nothing else.
    ///
    /// The scanner has three internal spellings of this predicate -- the bitmap,
    /// the nibble tables and the compare chain -- and `find_scalar` reads one of
    /// them, so holding the vector paths against it can only find a
    /// *disagreement* between two spellings, never an error all three share. A
    /// wrong `tables()` is exactly such an error: it corrupts the bitmap the
    /// scalar path reads and the nibble tables the vector paths read in the same
    /// stroke, and every path then agrees on the wrong answer.
    ///
    /// This is the definition from the type's own doc comment, transcribed: the
    /// union of the inclusive ranges, plus every byte `>= 0x80` when
    /// `include_high` is set. An inverted range `(lo, hi)` with `lo > hi` is
    /// empty here for the same reason it contributes nothing there.
    fn semantic_member(ranges: &[(u8, u8)], include_high: bool, b: u8) -> bool {
        (include_high && b >= 0x80) || ranges.iter().any(|&(lo, hi)| lo <= b && b <= hi)
    }

    /// The first offset at or after `from` whose byte's membership is `!negate`,
    /// found by [`semantic_member`] alone.
    fn semantic_find(
        ranges: &[(u8, u8)],
        include_high: bool,
        hay: &[u8],
        from: usize,
        negate: bool,
    ) -> Option<usize> {
        (from..hay.len()).find(|&i| semantic_member(ranges, include_high, hay[i]) != negate)
    }

    fn semantic_find_run(
        ranges: &[(u8, u8)],
        include_high: bool,
        hay: &[u8],
        from: usize,
        min: usize,
    ) -> Option<usize> {
        if min == 0 {
            return (from <= hay.len()).then_some(from);
        }
        let mut run = 0;
        for (offset, &byte) in hay.get(from..)?.iter().enumerate() {
            if semantic_member(ranges, include_high, byte) {
                run += 1;
                if run == min {
                    return Some(from + offset + 1 - min);
                }
            } else {
                run = 0;
            }
        }
        None
    }

    fn semantic_rfind(
        ranges: &[(u8, u8)],
        include_high: bool,
        hay: &[u8],
        floor: usize,
        before: usize,
    ) -> Option<usize> {
        (floor..before)
            .rev()
            .find(|&index| semantic_member(ranges, include_high, hay[index]))
    }

    fn semantic_find_pair(
        first_ranges: &[(u8, u8)],
        second_ranges: &[(u8, u8)],
        hay: &[u8],
        from: usize,
    ) -> Option<usize> {
        (from..hay.len().saturating_sub(1)).find(|&index| {
            semantic_member(first_ranges, false, hay[index])
                && semantic_member(second_ranges, false, hay[index + 1])
        })
    }

    #[test]
    fn pair_scan_agrees_with_the_semantic_oracle() {
        let mut rng = Rng(0x13198A2E03707344);
        for _ in 0..200 {
            let first_ranges = [(rng.byte(), rng.byte())].map(|(a, b)| (a.min(b), a.max(b)));
            let second_ranges = [(rng.byte(), rng.byte())].map(|(a, b)| (a.min(b), a.max(b)));
            let hay: Vec<u8> = (0..(rng.next() % 200) as usize)
                .map(|_| rng.byte())
                .collect();
            let first = RangeScanner::new(&first_ranges, false);
            let second = RangeScanner::new(&second_ranges, false);
            for &from in &[0, 1, 17, 33, hay.len()] {
                assert_eq!(
                    first.find_pair(&second, &hay, from),
                    semantic_find_pair(&first_ranges, &second_ranges, &hay, from),
                    "first={first_ranges:?} second={second_ranges:?} from={from}"
                );
            }
        }
    }

    /// Every backend and both classifiers, against the table-free oracle, on
    /// random haystacks over the full byte range.
    ///
    /// `check_all_bytes` places one interesting byte in a field of fillers, which
    /// is the right shape for exercising the lane boundaries but leaves each scan
    /// with a single candidate. Random haystacks put members and non-members next
    /// to each other, which is what a movemask with several bits set needs.
    #[test]
    fn every_path_agrees_with_the_semantic_oracle_on_random_haystacks() {
        let mut rng = Rng(0xA4093822299F31D0);
        for _ in 0..200 {
            let nr = (rng.next() % 6) as usize;
            let ranges: Vec<(u8, u8)> = (0..nr)
                .map(|_| {
                    let a = rng.byte();
                    let b = rng.byte();
                    (a.min(b), a.max(b))
                })
                .collect();
            let include_high = rng.next().is_multiple_of(2);
            let mut s = RangeScanner::new(&ranges, include_high);
            let len = (rng.next() % 200) as usize;
            let hay: Vec<u8> = (0..len).map(|_| rng.byte()).collect();

            for &from in &[0usize, 1, 17, 33] {
                if from >= hay.len() {
                    continue;
                }

                for negate in [false, true] {
                    let want = semantic_find(&ranges, include_high, &hay, from, negate);
                    for &backend in &super::super::backend::test_backends() {
                        // Both classifiers, since `new` commits to one and the
                        // other is then unreachable for this class.
                        for nibble in [false, true] {
                            if nibble && !s.high_ranges.is_empty() {
                                continue; // the tables cannot classify high members
                            }
                            s.force(backend, nibble);
                            let got = if negate {
                                s.find_complement(&hay, from)
                            } else {
                                s.find(&hay, from)
                            };
                            assert_eq!(
                                got, want,
                                "backend {backend:?} nibble={nibble} negate={negate} \
                                 ranges={ranges:?} high={include_high} from={from}"
                            );
                        }
                    }
                    for &(floor, before) in &[
                        (0, hay.len()),
                        (0, hay.len() / 2),
                        (hay.len() / 3, hay.len()),
                    ] {
                        assert_eq!(
                            s.rfind(&hay, floor, before),
                            semantic_rfind(&ranges, include_high, &hay, floor, before)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_path_finds_the_same_class_runs_as_the_semantic_oracle() {
        let mut rng = Rng(0x243F6A8885A308D3);
        for _ in 0..200 {
            let nr = (rng.next() % 6) as usize;
            let ranges: Vec<(u8, u8)> = (0..nr)
                .map(|_| {
                    let a = rng.byte();
                    let b = rng.byte();
                    (a.min(b), a.max(b))
                })
                .collect();
            let include_high = rng.next().is_multiple_of(2);
            let len = 32 + (rng.next() % 200) as usize;
            let hay: Vec<u8> = (0..len).map(|_| rng.byte()).collect();
            let mut scanner = RangeScanner::new(&ranges, include_high);
            for &from in &[0usize, 1, 17, 33, len] {
                for &min in &[0usize, 1, 8, 12, 16, 31, 32, 33] {
                    let want = semantic_find_run(&ranges, include_high, &hay, from, min);
                    for &backend in &super::super::backend::test_backends() {
                        for nibble in [false, true] {
                            if nibble && !scanner.high_ranges.is_empty() {
                                continue;
                            }
                            scanner.force(backend, nibble);
                            assert_eq!(
                                scanner.find_run(&hay, from, min),
                                want,
                                "backend {backend:?} nibble={nibble} min={min} \
                                 ranges={ranges:?} high={include_high} from={from}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn count_runs_counts_maximal_runs_once() {
        let scanner = RangeScanner::new(&[(b'A', b'Z')], false);
        assert_eq!(scanner.count_runs(b"", 3), 0);
        assert_eq!(scanner.count_runs(b"AA!AAA?AAAA", 3), 2);
        assert_eq!(scanner.count_runs(b"AAAAAA", 3), 1);
        assert_eq!(scanner.count_runs(b"!AAA!AAA!", 3), 2);
    }

    /// Exhaustively check that the active backend agrees with the scalar oracle on
    /// every possible single byte for a given class, in both scan directions.
    fn check_all_bytes(ranges: &[(u8, u8)], include_high: bool) {
        check_all_bytes_complement(ranges, include_high);
        let s = RangeScanner::new(ranges, include_high);
        // 64 bytes so the AVX2 path's 32-byte loop runs, then a partial tail.
        for target in 0u16..256 {
            let target = target as u8;
            let mut hay = vec![0u8; 70];
            // Put a value the scalar oracle classifies, scan, and compare.
            for pos in [0usize, 1, 15, 16, 31, 32, 33, 63, 64, 69] {
                hay.iter_mut()
                    .for_each(|b| *b = pick_nonmember(ranges, include_high));
                hay[pos] = target;
                assert_eq!(
                    s.find(&hay, 0),
                    semantic_find(ranges, include_high, &hay, 0, false),
                    "mismatch ranges={ranges:?} high={include_high} target={target} pos={pos}"
                );
            }
        }
    }

    /// The mirror of [`check_all_bytes`] for [`RangeScanner::find_complement`].
    ///
    /// The fill must be inverted too: a haystack of non-members would make the
    /// complement scan return 0 on the very first lane and never exercise the
    /// chunk loop, the inverted mask or the tails.
    fn check_all_bytes_complement(ranges: &[(u8, u8)], include_high: bool) {
        let s = RangeScanner::new(ranges, include_high);
        // An empty class has no member to fill the haystack with, and any byte
        // will do: its complement is every byte, so `find_complement` answers
        // `from` whatever the haystack holds, and the scalar oracle agrees.
        let fill = pick_member(ranges, include_high).unwrap_or(0);
        for target in 0u16..256 {
            let target = target as u8;
            let mut hay = vec![fill; 70];
            for pos in [0usize, 1, 15, 16, 31, 32, 33, 63, 64, 69] {
                hay.iter_mut().for_each(|b| *b = fill);
                hay[pos] = target;
                assert_eq!(
                    s.find_complement(&hay, 0),
                    semantic_find(ranges, include_high, &hay, 0, true),
                    "complement mismatch ranges={ranges:?} high={include_high} target={target} pos={pos}"
                );
            }
        }
    }

    /// A byte that IS a member of the class, if the class is non-empty.
    fn pick_member(ranges: &[(u8, u8)], include_high: bool) -> Option<u8> {
        (0u16..256)
            .map(|b| b as u8)
            .find(|&b| semantic_member(ranges, include_high, b))
    }

    /// A byte that is NOT a member of the class (so injected members are isolated).
    fn pick_nonmember(ranges: &[(u8, u8)], include_high: bool) -> u8 {
        (0u16..256)
            .map(|b| b as u8)
            .find(|&b| !semantic_member(ranges, include_high, b))
            .unwrap_or(0)
    }

    #[test]
    fn ascii_upper() {
        check_all_bytes(&[(b'A', b'Z')], false);
    }

    #[test]
    fn ascii_word() {
        check_all_bytes(
            &[(b'A', b'Z'), (b'a', b'z'), (b'0', b'9'), (b'_', b'_')],
            false,
        );
    }

    #[test]
    fn ascii_long_word_prefilter_agrees_with_scalar_at_every_offset() {
        let first = RangeScanner::new(
            &[(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')],
            false,
        );
        let word = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'_';
        let mut rng = Rng(0x1234_5678_9ABC_DEF0);
        for _ in 0..32 {
            let mut bytes: Vec<u8> = (0..160).map(|_| rng.byte()).collect();
            for start in [0, 5, 15, 16, 31, 63, 100, 145] {
                bytes[start..start + 14].copy_from_slice(b"Abcdefghi_0123");
            }
            for from in 0..=bytes.len() + 1 {
                let expected = (from..bytes.len()).find_map(|start| {
                    if !word(bytes[start]) || (start > from && word(bytes[start - 1])) {
                        return None;
                    }
                    let end = start
                        + bytes[start..]
                            .iter()
                            .position(|&byte| !word(byte))
                            .unwrap_or(bytes.len() - start);
                    (end - start >= 12).then_some((start, end))
                });
                assert_eq!(
                    find_ascii_long_word(&bytes, from, &first),
                    expected,
                    "from={from}, bytes={bytes:?}"
                );
            }
        }
    }

    #[test]
    fn with_high() {
        check_all_bytes(&[(b'A', b'Z')], true);
    }

    #[test]
    fn empty_ranges_high_only() {
        check_all_bytes(&[], true);
    }

    /// A class with nothing in it at all, through the same sweep.
    ///
    /// `empty_ranges_high_only` above keeps the high half, so it still has a
    /// member to fill a haystack with; this one has none, which is the case the
    /// complement sweep has to decline rather than measure.
    #[test]
    fn empty_ranges_and_no_high() {
        check_all_bytes(&[], false);
    }

    /// A range written backwards contributes nothing rather than corrupting the
    /// tables.
    ///
    /// `set_bits` and the nibble loops both walk `lo..=hi`, which is empty when
    /// the range is inverted -- but only after the guard rejects it. Without the
    /// guard `hi.min(0x7F)` below `lo` makes the byte loop empty while
    /// `set_bits` is free to interpret the pair however it likes, so the bitmap
    /// and the nibble tables can disagree, and the backends read different ones.
    #[test]
    fn an_inverted_range_is_ignored_by_every_path() {
        // Alone: the class is empty, so nothing matches.
        let s = RangeScanner::new(&[(b'z', b'a')], false);
        for b in 0u16..256 {
            assert!(!s.member(b as u8), "{b} matched an inverted range");
        }
        assert_eq!(s.find(b"the quick brown fox", 0), None);

        // Beside a real range: the good range still works and the inverted one
        // adds nothing, which is what "ignored" has to mean.
        check_all_bytes(&[(b'z', b'a'), (b'A', b'Z')], false);
        let s = RangeScanner::new(&[(b'z', b'a'), (b'A', b'Z')], false);
        let plain = RangeScanner::new(&[(b'A', b'Z')], false);
        for b in 0u16..256 {
            let b = b as u8;
            assert_eq!(s.member(b), plain.member(b), "byte {b}");
        }
    }

    #[test]
    fn empty_class_never_matches() {
        let s = RangeScanner::new(&[], false);
        assert_eq!(s.find(b"hello world", 0), None);
    }

    #[test]
    fn from_offset_is_respected() {
        let s = RangeScanner::new(&[(b'A', b'Z')], false);
        let hay = b"abcAdef";
        assert_eq!(s.find(hay, 0), Some(3));
        assert_eq!(s.find(hay, 4), None);
        assert_eq!(s.find(hay, 7), None);
    }

    #[test]
    fn random_against_scalar() {
        let mut rng = Rng(0x9E3779B97F4A7C15);
        for _ in 0..400 {
            // Random class: 0–4 ranges + random high flag.
            let nr = (rng.next() % 5) as usize;
            let mut ranges = Vec::new();
            for _ in 0..nr {
                let a = rng.byte();
                let b = rng.byte();
                ranges.push((a.min(b), a.max(b)));
            }
            let include_high = rng.next() & 1 == 0;
            let s = RangeScanner::new(&ranges, include_high);

            // Random haystack of a random length spanning the SIMD + tail paths.
            let len = (rng.next() % 200) as usize;
            let hay: Vec<u8> = (0..len).map(|_| rng.byte()).collect();
            for &from in &[0usize, 1, 7, 13] {
                if from > hay.len() {
                    continue;
                }
                assert_eq!(
                    s.find_scalar(&hay, from, false),
                    s.find(&hay, from),
                    "ranges={ranges:?} high={include_high} from={from} hay={hay:?}"
                );
                assert_eq!(
                    s.find_scalar(&hay, from, true),
                    s.find_complement(&hay, from),
                    "complement ranges={ranges:?} high={include_high} from={from} hay={hay:?}"
                );
            }
        }
    }

    /// The scalar path answers from a bitmap now, so it is no longer an
    /// independent oracle for itself: a wrong bitmap would make every backend
    /// agree with a wrong answer. This checks it against the range list directly,
    /// which is the only statement of what the class means.
    #[test]
    fn the_derived_classifiers_agree_with_the_range_list() {
        let mut rng = Rng(0xDEAD_BEEF_1234_5678);
        for _ in 0..200 {
            let nr = (rng.next() % 6) as usize;
            let mut ranges = Vec::new();
            for _ in 0..nr {
                let a = rng.byte();
                let b = rng.byte();
                ranges.push((a.min(b), a.max(b)));
            }
            let include_high = rng.next() & 1 == 0;
            let mut s = RangeScanner::new(&ranges, include_high);
            // `new` only builds the tables the class it was given will read; this
            // test is about whether they say the right thing when they are read.
            s.force(Backend::Scalar, true);
            for b in 0u16..256 {
                let b = b as u8;
                let naive = (include_high && b >= 0x80)
                    || ranges.iter().any(|&(lo, hi)| lo <= b && b <= hi);
                assert_eq!(
                    s.member(b),
                    naive,
                    "member disagrees on {b:#04x} for ranges={ranges:?} high={include_high}"
                );
                // The nibble tables carry the ASCII half of the same predicate.
                if b < 0x80 {
                    let by_table =
                        s.nibble_lo[(b & 0x0F) as usize] & s.nibble_hi[(b >> 4) as usize] != 0;
                    assert_eq!(
                        by_table, naive,
                        "nibble tables disagree on {b:#04x} for ranges={ranges:?}"
                    );
                }
            }
            // A byte above 0x7F must never be claimed by the tables, whose high
            // half is what keeps the `include_high` blanket the only authority
            // there.
            for h in 8..16u8 {
                assert_eq!(s.nibble_hi[h as usize], 0, "high nibble {h} is not blank");
            }
        }
    }

    /// 32 singleton ranges: enough that `Path::new` sends an SSE2-only CPU to
    /// the scalar loop rather than to a 32-deep compare chain.
    const SPREAD: [(u8, u8); 32] = {
        let mut r = [(0u8, 0u8); 32];
        let mut i = 0;
        while i < 32 {
            let b = 1 + (i as u8) * 2;
            r[i] = (b, b);
            i += 1;
        }
        r
    };

    #[test]
    fn every_backend_agrees_with_the_scalar_oracle() {
        // `new` picks whichever backend this CPU supports, so the other dispatch
        // arms are only reached by overriding the choice. Each must agree with the
        // scalar reference on the same inputs.
        let mut rng = Rng(0x5eed_1234_abcd_ef01);
        let mut hay = vec![0u8; 200];
        for b in &mut hay {
            *b = (rng.next() % 0x120) as u8;
        }
        for &(ranges, include_high) in &[
            (&[(b'a', b'z')][..], false),
            (&[(b'0', b'9'), (b'A', b'F')][..], true),
            (&[][..], true),
            // A class with member bytes above 0x7F that the `include_high`
            // blanket does not cover: the nibble tables cannot express these, so
            // this is the arm that keeps the compare-chain fallback honest.
            (&[(0x80, 0x8F)][..], false),
            (&[(b'a', b'z'), (0xC0, 0xFF)][..], false),
            // More ranges than an SSE2-only CPU will vectorise, so this is the
            // class that reaches the scalar-bitmap fallback in `Path::new`.
            (&SPREAD[..], false),
        ] {
            let mut s = RangeScanner::new(ranges, include_high);
            let oracle: Vec<(Option<usize>, Option<usize>)> = (0..=hay.len())
                .map(|from| {
                    s.force(Backend::Scalar, false);
                    (s.find(&hay, from), s.find_complement(&hay, from))
                })
                .collect();
            for &backend in &super::super::backend::test_backends() {
                // Both classifiers, whichever `new` picked: the table-driven one
                // and the compare chain answer for every class, and the choice
                // between them is a cost decision that must not change answers.
                for nibble in [false, true] {
                    s.force(backend, nibble);
                    for (from, expected) in oracle.iter().enumerate() {
                        assert_eq!(
                            (s.find(&hay, from), s.find_complement(&hay, from)),
                            *expected,
                            "backend {backend:?} with nibble={nibble} disagrees at {from}"
                        );
                    }
                }
            }
        }
    }
}
