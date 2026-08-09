//! Byte search with a wider unrolled AVX2 loop than `memchr`.
//!
//! `memchr` tests 128 bytes per loop iteration, and `memchr2` and `memchr3`
//! test 64 and 32. Testing 256 bytes per iteration folds eight lanes into one
//! branch, so a long scan executes fewer instructions. Most needle pairs and
//! triples also cost one compare per lane rather than one per needle: two
//! needles one bit apart, such as the two cases of a letter, compare after
//! that bit is set, and ASCII needles with distinct low nibbles compare
//! against a shuffle keyed by the low nibble. A short haystack is tested 16
//! bytes at a time with SSE2, which skips the indirect call and the checks
//! that `memchr` makes before its loop.

#[cfg(target_arch = "x86_64")]
use super::backend::{Backend, chunk, load128, load256, select_backend};
#[cfg(target_arch = "x86_64")]
use core::arch::x86_64::__m256i;

/// Below this length the wide loop cannot run a full window.
#[cfg(target_arch = "x86_64")]
const WIDE_MIN: usize = 32 + 256;

/// Below this length the SSE2 loop avoids `memchr`'s dispatch branches and
/// matches `WIDE_MIN` so mid-length slices do not split across two backends.
#[cfg(target_arch = "x86_64")]
const SHORT_MAX: usize = WIDE_MIN;

/// Below this length the SSE2 loop avoids `memchr2`'s dispatch branches and
/// matches `WIDE_MIN` so mid-length slices do not split across two backends.
#[cfg(target_arch = "x86_64")]
const SHORT_SET_MAX: usize = WIDE_MIN;

/// Whether every byte of `bytes` is ASCII.
///
/// A long input is tested 256 bytes per loop iteration, where
/// `<[u8]>::is_ascii` tests 64.
#[doc(hidden)]
#[inline]
#[must_use]
pub fn is_ascii(bytes: &[u8]) -> bool {
    #[cfg(target_arch = "x86_64")]
    if bytes.len() >= 256 && select_backend() == Backend::Avx2 {
        // SAFETY: the selected backend checks AVX2 support.
        return unsafe { is_ascii_avx2(bytes) };
    }
    bytes.is_ascii()
}

/// The first position of `needle` in `haystack`.
#[inline]
#[must_use]
pub(crate) fn memchr(needle: u8, haystack: &[u8]) -> Option<usize> {
    found(memchr_or_len(needle, haystack), haystack)
}

/// The first position of `first` or `second` in `haystack`.
#[inline]
#[must_use]
pub(crate) fn memchr2(first: u8, second: u8, haystack: &[u8]) -> Option<usize> {
    found(memchr2_or_len(first, second, haystack), haystack)
}

/// The first position of `first`, `second`, or `third` in `haystack`.
#[inline]
#[must_use]
pub(crate) fn memchr3(first: u8, second: u8, third: u8, haystack: &[u8]) -> Option<usize> {
    found(memchr3_or_len(first, second, third, haystack), haystack)
}

/// The position an `_or_len` search returned, unless it is the length.
#[inline]
fn found(at: usize, haystack: &[u8]) -> Option<usize> {
    (at < haystack.len()).then_some(at)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
#[inline]
unsafe fn head_mask<const N: usize>(chunk: &[u8; 16], needles: [u8; N]) -> u32 {
    use core::arch::x86_64::*;

    let lane = load128(chunk);
    let mut eq = _mm_cmpeq_epi8(lane, _mm_set1_epi8(needles[0].cast_signed()));
    let mut idx = 1;
    while idx < N {
        eq = _mm_or_si128(
            eq,
            _mm_cmpeq_epi8(lane, _mm_set1_epi8(needles[idx].cast_signed())),
        );
        idx += 1;
    }
    _mm_movemask_epi8(eq).cast_unsigned()
}

#[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
#[target_feature(enable = "avx2")]
#[inline]
unsafe fn head_mask_avx2<const N: usize>(chunk: &[u8; 32], needles: [u8; N]) -> u32 {
    use core::arch::x86_64::*;

    let lane = load256(chunk);
    let mut eq = _mm256_cmpeq_epi8(lane, _mm256_set1_epi8(needles[0].cast_signed()));
    let mut idx = 1;
    while idx < N {
        eq = _mm256_or_si256(
            eq,
            _mm256_cmpeq_epi8(lane, _mm256_set1_epi8(needles[idx].cast_signed())),
        );
        idx += 1;
    }
    _mm256_movemask_epi8(eq).cast_unsigned()
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline(never)]
fn find_medium_avx2<const N: usize>(needles: [u8; N], haystack: &[u8]) -> usize {
    use core::arch::x86_64::*;

    let len = haystack.len();
    let splats = needles.map(|needle| _mm256_set1_epi8(needle.cast_signed()));
    let lane_mask = |lane: &[u8; 32]| {
        let bytes = load256(lane);
        let eq = splats[1..]
            .iter()
            .fold(_mm256_cmpeq_epi8(bytes, splats[0]), |any, &splat| {
                _mm256_or_si256(any, _mm256_cmpeq_epi8(bytes, splat))
            });
        _mm256_movemask_epi8(eq).cast_unsigned()
    };
    let (lanes, rest) = haystack.as_chunks::<32>();
    for (index, lane) in lanes.iter().enumerate() {
        let mask = lane_mask(lane);
        if mask != 0 {
            return index * 32 + mask.trailing_zeros() as usize;
        }
    }
    if !rest.is_empty()
        && let Some(last) = haystack.last_chunk::<32>()
    {
        let mask = lane_mask(last) >> (32 - rest.len());
        if mask != 0 {
            return len - rest.len() + mask.trailing_zeros() as usize;
        }
    }
    len
}

#[cfg(target_arch = "x86_64")]
#[inline(never)]
fn memchr_tail(needle: u8, rest: &[u8]) -> usize {
    if rest.len() >= 32 && select_backend() == Backend::Avx2 {
        if rest.len() >= WIDE_MIN {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { find_avx2(needle, rest) }.unwrap_or(rest.len());
        }
        // SAFETY: the selected backend checks AVX2 support.
        return unsafe { find_medium_avx2([needle], rest) };
    }
    if rest.len() < SHORT_MAX {
        // SAFETY: SSE2 is part of the `x86_64` baseline.
        return unsafe { find_short([needle], rest) };
    }
    memchr::memchr(needle, rest).unwrap_or(rest.len())
}

#[cfg(target_arch = "x86_64")]
#[inline(never)]
fn memchr2_tail(first: u8, second: u8, rest: &[u8]) -> usize {
    if rest.len() >= 32 && select_backend() == Backend::Avx2 {
        if rest.len() >= WIDE_MIN {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { find_set_avx2([first, second], rest) }.unwrap_or(rest.len());
        }
        // SAFETY: the selected backend checks AVX2 support.
        return unsafe { find_medium_avx2([first, second], rest) };
    }
    if rest.len() < SHORT_SET_MAX {
        // SAFETY: SSE2 is part of the `x86_64` baseline.
        return unsafe { find_short([first, second], rest) };
    }
    memchr::memchr2(first, second, rest).unwrap_or(rest.len())
}

/// The first position of `needle` in `haystack`, or its length.
///
/// The `_or_len` searches return one index, so the short and the long paths
/// merge in one register instead of in an `Option` and its tag.
#[inline]
#[must_use]
pub(crate) fn memchr_or_len(needle: u8, haystack: &[u8]) -> usize {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    {
        if let Some(first_lane) = haystack.first_chunk::<32>() {
            // SAFETY: guarded by `cfg(target_feature = "avx2")`.
            let mask = unsafe { head_mask_avx2(first_lane, [needle]) };
            if mask != 0 {
                return mask.trailing_zeros() as usize;
            }
            if haystack.len() == 32 {
                return 32;
            }
            return 32 + memchr_tail(needle, &haystack[32..]);
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        let Some(first_lane) = haystack.first_chunk::<16>() else {
            let mut i = 0;
            while i < haystack.len() {
                if haystack[i] == needle {
                    return i;
                }
                i += 1;
            }
            return haystack.len();
        };
        // SAFETY: SSE2 is part of the `x86_64` baseline.
        let mask = unsafe { head_mask(first_lane, [needle]) };
        if mask != 0 {
            return mask.trailing_zeros() as usize;
        }
        if haystack.len() == 16 {
            return 16;
        }
        16 + memchr_tail(needle, &haystack[16..])
    }
    #[cfg(not(target_arch = "x86_64"))]
    memchr::memchr(needle, haystack).unwrap_or(haystack.len())
}

/// The first position of `first` or `second` in `haystack`, or its length.
#[inline]
#[must_use]
pub(crate) fn memchr2_or_len(first: u8, second: u8, haystack: &[u8]) -> usize {
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2"))]
    {
        if let Some(first_lane) = haystack.first_chunk::<32>() {
            // SAFETY: guarded by `cfg(target_feature = "avx2")`.
            let mask = unsafe { head_mask_avx2(first_lane, [first, second]) };
            if mask != 0 {
                return mask.trailing_zeros() as usize;
            }
            if haystack.len() == 32 {
                return 32;
            }
            return 32 + memchr2_tail(first, second, &haystack[32..]);
        }
    }
    #[cfg(target_arch = "x86_64")]
    {
        let Some(first_lane) = haystack.first_chunk::<16>() else {
            let mut i = 0;
            while i < haystack.len() {
                let b = haystack[i];
                if b == first || b == second {
                    return i;
                }
                i += 1;
            }
            return haystack.len();
        };
        // SAFETY: SSE2 is part of the `x86_64` baseline.
        let mask = unsafe { head_mask(first_lane, [first, second]) };
        if mask != 0 {
            return mask.trailing_zeros() as usize;
        }
        if haystack.len() == 16 {
            return 16;
        }
        16 + memchr2_tail(first, second, &haystack[16..])
    }
    #[cfg(not(target_arch = "x86_64"))]
    memchr::memchr2(first, second, haystack).unwrap_or(haystack.len())
}

/// The first position of `first`, `second`, or `third` in `haystack`, or its
/// length.
#[inline]
#[must_use]
pub(crate) fn memchr3_or_len(first: u8, second: u8, third: u8, haystack: &[u8]) -> usize {
    // Three compares per lane leave the SSE2 loop no cheaper than
    // `memchr3`, so only the word path runs.
    #[cfg(target_arch = "x86_64")]
    {
        if haystack.len() < 16 {
            // SAFETY: SSE2 is part of the `x86_64` baseline.
            return unsafe { find_short([first, second, third], haystack) };
        }
        if haystack.len() >= WIDE_MIN && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { find_set_avx2([first, second, third], haystack) }
                .unwrap_or(haystack.len());
        }
    }
    memchr::memchr3(first, second, third, haystack).unwrap_or(haystack.len())
}

/// The first position in `haystack` that is either non-ASCII (`>= 0x80`) or
/// equal to `needle`, or `haystack.len()` if none exists.
#[inline]
#[must_use]
pub(crate) fn find_non_ascii_or_byte(needle: u8, haystack: &[u8]) -> usize {
    #[cfg(target_arch = "x86_64")]
    if haystack.len() >= 16 {
        // SAFETY: SSE2 is part of the `x86_64` baseline.
        return unsafe { find_non_ascii_or_byte_sse2(needle, haystack) };
    }
    for (index, &byte) in haystack.iter().enumerate() {
        if byte >= 0x80 || byte == needle {
            return index;
        }
    }
    haystack.len()
}

/// Single-pass SSE2 scan for the first byte that is either `>= 0x80` or
/// `== needle`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
#[inline]
fn find_non_ascii_or_byte_sse2(needle: u8, haystack: &[u8]) -> usize {
    use core::arch::x86_64::*;

    let len = haystack.len();
    let splat = _mm_set1_epi8(needle.cast_signed());
    let stop_mask = |lane: &[u8; 16]| {
        let bytes = load128(lane);
        (_mm_movemask_epi8(_mm_or_si128(bytes, _mm_cmpeq_epi8(bytes, splat)))).cast_unsigned()
    };
    if len <= 32 {
        let (Some(first), Some(last)) = (haystack.first_chunk(), haystack.last_chunk()) else {
            unreachable!("a haystack of 16 bytes or more holds a lane at each end");
        };
        let mask =
            u64::from(stop_mask(first)) | u64::from(stop_mask(last)) << (len - 16) | 1u64 << len;
        return mask.trailing_zeros() as usize;
    }
    let (lanes, rest) = haystack.as_chunks::<16>();
    for (index, lane) in lanes.iter().enumerate() {
        let mask = stop_mask(lane);
        if mask != 0 {
            return index * 16 + mask.trailing_zeros() as usize;
        }
    }
    if !rest.is_empty() {
        let Some(last) = haystack.last_chunk() else {
            unreachable!("a haystack of 16 bytes or more holds a lane at its end");
        };
        let mask = stop_mask(last);
        if mask != 0 {
            return len - 16 + mask.trailing_zeros() as usize;
        }
    }
    len
}

/// Bitmask of positions equal to `needle` in a slice of at most 32 bytes.
#[inline]
#[must_use]
pub(crate) fn byte_mask_short(needle: u8, haystack: &[u8]) -> u32 {
    debug_assert!(haystack.len() <= 32);
    #[cfg(target_arch = "x86_64")]
    if haystack.len() >= 16 {
        // SAFETY: SSE2 is part of the `x86_64` baseline.
        return unsafe { byte_mask_short_sse2(needle, haystack) };
    }
    let mut mask = 0u32;
    for (index, &byte) in haystack.iter().enumerate() {
        if byte == needle {
            mask |= 1u32 << index;
        }
    }
    mask
}

/// SSE2 bitmask of positions equal to `needle` in a 16..=32-byte slice.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
#[inline]
fn byte_mask_short_sse2(needle: u8, haystack: &[u8]) -> u32 {
    use core::arch::x86_64::*;

    let splat = _mm_set1_epi8(needle.cast_signed());
    let lane_mask =
        |lane: &[u8; 16]| (_mm_movemask_epi8(_mm_cmpeq_epi8(load128(lane), splat))).cast_unsigned();
    let (Some(first), Some(last)) = (haystack.first_chunk(), haystack.last_chunk()) else {
        unreachable!("a haystack of 16 bytes or more holds a lane at each end");
    };
    lane_mask(first) | (lane_mask(last) << (haystack.len() - 16))
}

/// The first position of any of `needles` in a short haystack, or its length.
///
/// From 4 to 32 bytes, two overlapping chunks find it without a loop: two
/// lanes, two words, or below 8 bytes two halves packed into one word.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
#[inline(never)]
fn find_short<const N: usize>(needles: [u8; N], haystack: &[u8]) -> usize {
    use core::arch::x86_64::*;

    const ONES: u64 = u64::from_ne_bytes([1; 8]);
    const HIGHS: u64 = ONES << 7;
    // The lowest flagged byte of `word` is the first equal to a needle; a
    // borrow flags only bytes above an equal one.
    let word_flags = |word: u64| {
        needles.iter().fold(0, |flags, &needle| {
            let diff = word ^ (ONES * u64::from(needle));
            flags | (diff.wrapping_sub(ONES) & !diff & HIGHS)
        })
    };
    let len = haystack.len();
    if len < 16 {
        // A chunk of `W` bytes at `at`, read as a little-endian word.
        fn chunk<const W: usize>(haystack: &[u8], at: usize) -> [u8; W] {
            let mut chunk = [0; W];
            chunk.copy_from_slice(&haystack[at..at + W]);
            chunk
        }
        if len >= 8 {
            let flags = word_flags(u64::from_le_bytes(chunk(haystack, 0)));
            if flags != 0 {
                return flags.trailing_zeros() as usize / 8;
            }
            let flags = word_flags(u64::from_le_bytes(chunk(haystack, len - 8)));
            return if flags == 0 {
                len
            } else {
                len - 8 + flags.trailing_zeros() as usize / 8
            };
        }
        if len < 4 {
            return haystack
                .iter()
                .position(|byte| needles.contains(byte))
                .unwrap_or(len);
        }
        // The first four bytes fill the low half of the word and the last
        // four the high half, so a flag at `at` past the low half stands for
        // `len - 8 + at`.
        let word = u64::from(u32::from_le_bytes(chunk(haystack, 0)))
            | u64::from(u32::from_le_bytes(chunk(haystack, len - 4))) << 32;
        let flags = word_flags(word);
        if flags == 0 {
            return len;
        }
        let at = flags.trailing_zeros() as usize / 8;
        return if at < 4 { at } else { len + at - 8 };
    }
    let splats = needles.map(|needle| _mm_set1_epi8((needle).cast_signed()));
    let equal = |lane: &[u8; 16]| {
        let bytes = load128(lane);
        splats[1..]
            .iter()
            .fold(_mm_cmpeq_epi8(bytes, splats[0]), |any, &splat| {
                _mm_or_si128(any, _mm_cmpeq_epi8(bytes, splat))
            })
    };
    let lane_mask = |lane: &[u8; 16]| (_mm_movemask_epi8(equal(lane))).cast_unsigned();
    if len <= 32 {
        let (Some(first), Some(last)) = (haystack.first_chunk(), haystack.last_chunk()) else {
            unreachable!("a haystack of 16 bytes or more holds a lane at each end");
        };
        // The last lane's flags shift up to the positions they stand for, and
        // the bit at `len` stands for no match.
        let mask =
            u64::from(lane_mask(first)) | u64::from(lane_mask(last)) << (len - 16) | 1 << len;
        return mask.trailing_zeros() as usize;
    }
    let (pairs, _) = haystack.as_chunks::<32>();
    for (index, pair) in pairs.iter().enumerate() {
        let (halves, _) = pair.as_chunks::<16>();
        let (low, high) = (equal(&halves[0]), equal(&halves[1]));
        let mask = (_mm_movemask_epi8(low)).cast_unsigned()
            | (_mm_movemask_epi8(high)).cast_unsigned() << 16;
        if mask != 0 {
            return index * 32 + mask.trailing_zeros() as usize;
        }
    }
    let paired = pairs.len() * 32;
    let (lanes, rest) = haystack[paired..].as_chunks::<16>();
    if let Some(lane) = lanes.first() {
        let mask = lane_mask(lane);
        if mask != 0 {
            return paired + mask.trailing_zeros() as usize;
        }
    }
    let Some(last) = haystack.last_chunk::<16>().filter(|_| !rest.is_empty()) else {
        return len;
    };
    // One overlapping lane covers the rest; the shift drops the positions
    // already rejected.
    let mask = lane_mask(last) >> (16 - rest.len());
    if mask == 0 {
        len
    } else {
        len - rest.len() + mask.trailing_zeros() as usize
    }
}

/// The positions of `needles` in the 64 bytes of `bytes` from `at`: bit `i`
/// is set when `bytes[at + i]` is a needle.
///
/// A loop that rejects most candidates takes the next one from this mask
/// instead of searching again after each rejection.
#[inline]
#[must_use]
pub(crate) fn byte_set_window<const N: usize>(needles: [u8; N], bytes: &[u8], at: usize) -> u64 {
    debug_assert!(at < bytes.len());
    #[cfg(target_arch = "x86_64")]
    if bytes.len() >= 16 {
        // SAFETY: SSE2 is part of the `x86_64` baseline.
        return unsafe { byte_set_window_sse2(needles, bytes, at) };
    }
    bytes[at..]
        .iter()
        .take(64)
        .enumerate()
        .fold(0, |mask, (index, byte)| {
            mask | u64::from(needles.contains(byte)) << index
        })
}

/// [`byte_set_window`] over a haystack of at least 16 bytes, from four
/// lanes that end at the haystack's end rather than past it.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
fn byte_set_window_sse2<const N: usize>(needles: [u8; N], bytes: &[u8], at: usize) -> u64 {
    use core::arch::x86_64::*;

    let splats = needles.map(|needle| _mm_set1_epi8((needle).cast_signed()));
    let lane_mask = |lane_at: usize| {
        let Some(lane) = chunk::<16>(bytes, lane_at) else {
            unreachable!("every lane starts at least 16 bytes before the end");
        };
        let lane = load128(lane);
        let equal = splats[1..]
            .iter()
            .fold(_mm_cmpeq_epi8(lane, splats[0]), |any, &splat| {
                _mm_or_si128(any, _mm_cmpeq_epi8(lane, splat))
            });
        u64::from((_mm_movemask_epi8(equal)).cast_unsigned())
    };
    let len = bytes.len();
    if let Some(last) = len.checked_sub(64) {
        let start = at.min(last);
        let mask = (0..4).fold(0, |mask, lane| {
            mask | lane_mask(start + lane * 16) << (lane * 16)
        });
        return mask >> (at - start);
    }
    if len <= 32 {
        let tail = len - 16;
        let mask = lane_mask(0) | (lane_mask(tail) << tail);
        return mask >> at;
    }
    // Lanes clamped to the end overlap and cover the whole haystack.
    let mask = (0..4).fold(0, |mask, lane| {
        let lane_at = (lane * 16).min(len - 16);
        mask | lane_mask(lane_at) << lane_at
    });
    mask >> at
}

/// The last position of `needle` in `haystack`.
#[inline]
#[must_use]
pub(crate) fn memrchr(needle: u8, haystack: &[u8]) -> Option<usize> {
    if haystack.len() < 16 {
        let mut i = haystack.len();
        while i > 0 {
            i -= 1;
            if haystack[i] == needle {
                return Some(i);
            }
        }
        return None;
    }
    #[cfg(target_arch = "x86_64")]
    {
        if haystack.len() < 64 {
            // SAFETY: SSE2 is part of the `x86_64` baseline.
            return unsafe { rfind_short_sse2(needle, haystack) };
        }
        if haystack.len() >= WIDE_MIN && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { rfind_avx2(needle, haystack) };
        }
    }
    memchr::memrchr(needle, haystack)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
fn rfind_short_sse2(needle: u8, haystack: &[u8]) -> Option<usize> {
    use core::arch::x86_64::*;

    let target = _mm_set1_epi8(needle.cast_signed());
    let mut end = haystack.len();
    while end >= 16 {
        let start = end - 16;
        let lane = load128(haystack[start..end].try_into().expect("a 16-byte chunk"));
        let mask = _mm_movemask_epi8(_mm_cmpeq_epi8(lane, target)).cast_unsigned();
        if mask != 0 {
            return Some(start + (31 - mask.leading_zeros() as usize));
        }
        end = start;
    }
    if end > 0 {
        let lane = load128(
            haystack[..16]
                .try_into()
                .expect("haystack is at least 16 bytes"),
        );
        let valid = (1u32 << end) - 1;
        let mask = _mm_movemask_epi8(_mm_cmpeq_epi8(lane, target)).cast_unsigned() & valid;
        if mask != 0 {
            return Some(31 - mask.leading_zeros() as usize);
        }
    }
    None
}

/// The eight 32-byte lanes of a window; the constant length folds the checks.
#[cfg(target_arch = "x86_64")]
#[inline]
fn eighths(window: &[u8; 256]) -> &[[u8; 32]; 8] {
    let (lanes, _) = window.as_chunks::<32>();
    lanes
        .try_into()
        .expect("a 256-byte window holds eight lanes")
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline(never)]
fn is_ascii_avx2(bytes: &[u8]) -> bool {
    use core::arch::x86_64::*;

    let (windows, rest) = bytes.as_chunks::<256>();
    for window in windows {
        let lanes = eighths(window);
        let any = lanes[1..].iter().fold(load256(&lanes[0]), |any, lane| {
            _mm256_or_si256(any, load256(lane))
        });
        if _mm256_movemask_epi8(any) != 0 {
            return false;
        }
    }
    rest.is_ascii()
}

/// Whether `bytes` contains any byte in the inclusive ASCII range `lo..=hi`.
///
/// Requires `lo <= hi && hi < 0x80`.
#[inline]
#[must_use]
pub fn contains_ascii_range(bytes: &[u8], lo: u8, hi: u8) -> bool {
    debug_assert!(lo <= hi && hi < 0x80);
    let span = hi - lo;
    #[cfg(target_arch = "x86_64")]
    if bytes.len() >= 16 {
        if bytes.len() > 128 && matches!(select_backend(), Backend::Avx2) {
            // SAFETY: AVX2 was verified by `select_backend()` and `bytes.len() > 128`.
            return unsafe { contains_ascii_range_avx2(bytes, lo, span) };
        }
        // SAFETY: SSE2 is part of the `x86_64` baseline and `bytes.len() >= 16`.
        return unsafe { contains_ascii_range_sse2(bytes, lo, span) };
    }
    bytes.iter().any(|&b| b.wrapping_sub(lo) <= span)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sse2")]
#[inline]
fn contains_ascii_range_sse2(bytes: &[u8], lo: u8, span: u8) -> bool {
    use core::arch::x86_64::*;

    let offset = _mm_set1_epi8(lo.wrapping_add(128).cast_signed());
    let bound = _mm_set1_epi8(span.wrapping_sub(127).cast_signed());
    let (chunks, rest) = bytes.as_chunks::<16>();
    for chunk in chunks {
        let shifted = _mm_sub_epi8(load128(chunk), offset);
        if _mm_movemask_epi8(_mm_cmpgt_epi8(bound, shifted)) != 0 {
            return true;
        }
    }
    if !rest.is_empty() {
        let tail: &[u8; 16] = bytes[bytes.len() - 16..]
            .try_into()
            .expect("haystack is at least 16 bytes");
        let shifted = _mm_sub_epi8(load128(tail), offset);
        if _mm_movemask_epi8(_mm_cmpgt_epi8(bound, shifted)) != 0 {
            return true;
        }
    }
    false
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline(never)]
fn contains_ascii_range_avx2(bytes: &[u8], lo: u8, span: u8) -> bool {
    use core::arch::x86_64::*;

    let offset = _mm256_set1_epi8(lo.wrapping_add(128).cast_signed());
    let bound = _mm256_set1_epi8(span.wrapping_sub(127).cast_signed());
    let (chunks, rest) = bytes.as_chunks::<32>();
    for chunk in chunks {
        let shifted = _mm256_sub_epi8(load256(chunk), offset);
        if _mm256_movemask_epi8(_mm256_cmpgt_epi8(bound, shifted)) != 0 {
            return true;
        }
    }
    if !rest.is_empty() {
        let tail: &[u8; 32] = bytes[bytes.len() - 32..]
            .try_into()
            .expect("haystack is at least 32 bytes");
        let shifted = _mm256_sub_epi8(load256(tail), offset);
        if _mm256_movemask_epi8(_mm256_cmpgt_epi8(bound, shifted)) != 0 {
            return true;
        }
    }
    false
}

/// Requires `haystack.len() >= 32`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline(never)]
fn find_avx2(needle: u8, haystack: &[u8]) -> Option<usize> {
    use core::arch::x86_64::*;

    let splat = _mm256_set1_epi8((needle).cast_signed());
    find_wide(haystack, |lane| _mm256_cmpeq_epi8(load256(lane), splat))
}

/// How many leading bytes a set search tests one lane at a time with a
/// compare per needle.
#[cfg(target_arch = "x86_64")]
const SET_HEAD: usize = 128;

/// The first position of any of `needles` in `haystack`.
///
/// Requires `haystack.len() >= SET_HEAD + 32`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline(never)]
fn find_set_avx2<const N: usize>(needles: [u8; N], haystack: &[u8]) -> Option<usize> {
    use core::arch::x86_64::*;

    let splats = needles.map(|needle| _mm256_set1_epi8((needle).cast_signed()));
    let eq = |lane: &[u8; 32]| {
        let bytes = load256(lane);
        splats[1..]
            .iter()
            .fold(_mm256_cmpeq_epi8(bytes, splats[0]), |any, &splat| {
                _mm256_or_si256(any, _mm256_cmpeq_epi8(bytes, splat))
            })
    };
    // A frequent needle usually sits in the first few lanes, which are
    // tested before choosing how to compare the rest.
    let (lanes, _) = haystack.first_chunk::<SET_HEAD>()?.as_chunks::<32>();
    for (index, lane) in lanes.iter().enumerate() {
        let mask = (_mm256_movemask_epi8(eq(lane))).cast_unsigned();
        if mask != 0 {
            return Some(index * 32 + mask.trailing_zeros() as usize);
        }
    }
    let rest = &haystack[SET_HEAD..];
    let found = |at: Option<usize>| at.map(|at| SET_HEAD + at);
    // Setting the one bit two needles differ in maps both, and only them, to
    // one value.
    if let [first, second] = needles[..]
        && (first ^ second).is_power_of_two()
    {
        let bit = _mm256_set1_epi8((first ^ second).cast_signed());
        let splat = _mm256_set1_epi8((first | second).cast_signed());
        return found(find_wide(rest, |lane| {
            _mm256_cmpeq_epi8(_mm256_or_si256(load256(lane), bit), splat)
        }));
    }
    if let Some(table) = nibble_table(needles) {
        let table = _mm256_broadcastsi128_si256(load128(&table));
        return found(find_wide(rest, |lane| {
            let bytes = load256(lane);
            _mm256_cmpeq_epi8(_mm256_shuffle_epi8(table, bytes), bytes)
        }));
    }
    found(find_wide(rest, eq))
}

/// A shuffle table that maps each needle's low nibble to the needle, and
/// every other low nibble to a byte without that nibble, so a byte equals its
/// shuffle exactly when it is a needle. A shuffle maps a byte above `0x7F` to
/// zero, which no such byte equals, so every needle must be ASCII.
///
/// Returns `None` when a needle is not ASCII or two needles share a low
/// nibble.
#[cfg(target_arch = "x86_64")]
#[inline]
fn nibble_table<const N: usize>(needles: [u8; N]) -> Option<[u8; 16]> {
    let mut table: [u8; 16] = core::array::from_fn(|nibble| nibble as u8 ^ 1);
    let mut taken = 0u16;
    for needle in needles {
        let nibble = usize::from(needle & 0x0F);
        if !needle.is_ascii() || (taken >> nibble & 1 != 0 && table[nibble] != needle) {
            return None;
        }
        taken |= 1 << nibble;
        table[nibble] = needle;
    }
    Some(table)
}

/// The first position in `haystack` whose byte `eq` flags, where `eq` maps a
/// lane to all ones in each flagged byte and zero in every other.
///
/// Requires `haystack.len() >= 32`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn find_wide(haystack: &[u8], eq: impl Fn(&[u8; 32]) -> __m256i) -> Option<usize> {
    use core::arch::x86_64::*;

    let lane_mask = |lane: &[u8; 32]| (_mm256_movemask_epi8(eq(lane))).cast_unsigned();
    // A frequent needle usually sits in the first lane.
    let mask = lane_mask(chunk::<32>(haystack, 0)?);
    if mask != 0 {
        return Some(mask.trailing_zeros() as usize);
    }
    let (windows, _) = haystack[32..].as_chunks::<256>();
    for window in windows {
        let lanes = eighths(window);
        let eq = |lane: usize| eq(&lanes[lane]);
        let low = _mm256_or_si256(_mm256_or_si256(eq(0), eq(1)), _mm256_or_si256(eq(2), eq(3)));
        let high = _mm256_or_si256(_mm256_or_si256(eq(4), eq(5)), _mm256_or_si256(eq(6), eq(7)));
        // Every flagged byte has its high bit set, so the byte mask tests the
        // window in fewer instructions than `testz`, and the window's offset
        // comes from its address rather than from a counter the loop keeps.
        if _mm256_movemask_epi8(_mm256_or_si256(low, high)) != 0 {
            let base = window.as_ptr().addr() - haystack.as_ptr().addr();
            for (lane_index, lane) in lanes.iter().enumerate() {
                let mask = lane_mask(lane);
                if mask != 0 {
                    return Some(base + lane_index * 32 + mask.trailing_zeros() as usize);
                }
            }
        }
    }
    let mut at = 32 + windows.len() * 256;
    while at + 32 <= haystack.len() {
        let mask = lane_mask(chunk::<32>(haystack, at)?);
        if mask != 0 {
            return Some(at + mask.trailing_zeros() as usize);
        }
        at += 32;
    }
    if at == haystack.len() {
        return None;
    }
    // One overlapping lane covers the rest; the shift drops the positions
    // already rejected.
    let tail = haystack.len() - 32;
    let mask = lane_mask(chunk::<32>(haystack, tail)?) & (u32::MAX << (at - tail));
    (mask != 0).then(|| tail + mask.trailing_zeros() as usize)
}

/// Requires `haystack.len() >= 32`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline(never)]
fn rfind_avx2(needle: u8, haystack: &[u8]) -> Option<usize> {
    use core::arch::x86_64::*;

    let splat = _mm256_set1_epi8((needle).cast_signed());
    let lane_mask = |lane: &[u8; 32]| {
        (_mm256_movemask_epi8(_mm256_cmpeq_epi8(load256(lane), splat))).cast_unsigned()
    };
    let last = |at: usize, mask: u32| at + 31 - mask.leading_zeros() as usize;
    let end = haystack.len() - 32;
    let mask = lane_mask(chunk::<32>(haystack, end)?);
    if mask != 0 {
        return Some(last(end, mask));
    }
    let (front, windows) = haystack[..end].as_rchunks::<256>();
    for (index, window) in windows.iter().enumerate().rev() {
        let lanes = eighths(window);
        let eq = |lane: usize| _mm256_cmpeq_epi8(load256(&lanes[lane]), splat);
        let low = _mm256_or_si256(_mm256_or_si256(eq(0), eq(1)), _mm256_or_si256(eq(2), eq(3)));
        let high = _mm256_or_si256(_mm256_or_si256(eq(4), eq(5)), _mm256_or_si256(eq(6), eq(7)));
        let any = _mm256_or_si256(low, high);
        if _mm256_testz_si256(any, any) == 0 {
            let base = front.len() + index * 256;
            for (lane_index, lane) in lanes.iter().enumerate().rev() {
                let mask = lane_mask(lane);
                if mask != 0 {
                    return Some(last(base + lane_index * 32, mask));
                }
            }
        }
    }
    let mut below = front.len();
    while below >= 32 {
        below -= 32;
        let mask = lane_mask(chunk::<32>(haystack, below)?);
        if mask != 0 {
            return Some(last(below, mask));
        }
    }
    if below == 0 {
        return None;
    }
    // One overlapping lane at the start covers the rest; the shift drops the
    // positions already rejected.
    let mask = lane_mask(chunk::<32>(haystack, 0)?) & (u32::MAX >> (32 - below));
    (mask != 0).then(|| last(0, mask))
}

#[cfg(test)]
mod tests {
    use super::{
        byte_mask_short, byte_set_window, find_non_ascii_or_byte, is_ascii, memchr, memchr2,
        memchr3, memrchr,
    };
    use alloc::vec::Vec;

    #[test]
    fn byte_set_windows_match_a_byte_oracle() {
        let needles = [b'\\', 0xE9];
        for len in 1..150 {
            let haystack = (0..len)
                .map(|index| match index * 7 % 11 {
                    0 => b'\\',
                    3 => 0xE9,
                    _ => b'a',
                })
                .collect::<Vec<u8>>();
            for at in 0..len {
                let expected = (0..64)
                    .filter(|offset| {
                        haystack
                            .get(at + offset)
                            .is_some_and(|byte| needles.contains(byte))
                    })
                    .fold(0u64, |mask, offset| mask | 1 << offset);
                assert_eq!(
                    byte_set_window(needles, &haystack, at),
                    expected,
                    "{len} {at}"
                );
                assert_eq!(
                    byte_set_window([needles[0]], &haystack, at),
                    expected & byte_set_window([b'\\'], &haystack, at),
                    "{len} {at}"
                );
            }
        }
    }

    #[test]
    fn short_haystacks_find_the_same_positions_as_memchr() {
        let needles = [0xE9, b'y', 0x80];
        for len in 0..140 {
            // Every other byte value, so that bytes above 0x7F test the word path.
            let background = (0..len)
                .map(|index| (index * 37 % 251) as u8)
                .map(|byte| if needles.contains(&byte) { b'.' } else { byte })
                .collect::<Vec<u8>>();
            for position in 0..=len {
                for (which, &needle) in needles.iter().enumerate() {
                    let mut haystack = background.clone();
                    if position < len {
                        haystack[position] = needle;
                    }
                    if which == 2 && position + 3 < len {
                        haystack[position + 3] = needles[0];
                    }
                    assert_eq!(memchr(needle, &haystack), memchr::memchr(needle, &haystack));
                    assert_eq!(
                        memchr2(needles[1], needles[2], &haystack),
                        memchr::memchr2(needles[1], needles[2], &haystack),
                        "{len} {position} {which}"
                    );
                    assert_eq!(
                        memchr3(needles[0], needles[1], needles[2], &haystack),
                        memchr::memchr3(needles[0], needles[1], needles[2], &haystack),
                        "{len} {position} {which}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_zero_needle_matches_no_byte_past_a_short_haystack() {
        for len in 0..16 {
            for position in 0..=len {
                let mut haystack = alloc::vec![b'.'; len];
                if position < len {
                    haystack[position] = 0;
                }
                let found = (position < len).then_some(position);
                assert_eq!(memchr(0, &haystack), found, "{len} {position}");
                assert_eq!(memchr2(b'y', 0, &haystack), found, "{len} {position}");
                assert_eq!(memchr3(b'y', b'z', 0, &haystack), found, "{len} {position}");
            }
        }
    }

    #[test]
    fn finds_the_same_positions_as_memchr() {
        for len in [
            0usize, 1, 7, 8, 9, 15, 16, 17, 31, 32, 33, 47, 48, 63, 64, 65, 127, 128, 287, 288,
            289, 300, 543, 544, 545, 1_000, 4_133,
        ] {
            let mut haystack: Vec<u8> = (0..len).map(|index| b"abcdefg"[index % 7]).collect();
            for positions in [
                &[][..],
                &[0][..],
                &[len.saturating_sub(1)][..],
                &[31, 32][..],
                &[287, 288, 289][..],
                &[100, 600, 3_000][..],
                &[len / 2][..],
            ] {
                let mut hay = haystack.clone();
                for &position in positions {
                    if position < len {
                        hay[position] = b'#';
                    }
                }
                assert_eq!(
                    memchr(b'#', &hay),
                    memchr::memchr(b'#', &hay),
                    "{len} {positions:?}"
                );
                assert_eq!(
                    memrchr(b'#', &hay),
                    memchr::memrchr(b'#', &hay),
                    "{len} {positions:?}"
                );
            }
            haystack.fill(b'#');
            assert_eq!(memchr(b'#', &haystack), memchr::memchr(b'#', &haystack));
            assert_eq!(memrchr(b'#', &haystack), memchr::memrchr(b'#', &haystack));
        }
    }

    #[test]
    fn is_ascii_finds_a_non_ascii_byte_anywhere() {
        for len in [0usize, 255, 256, 257, 511, 512, 700] {
            let haystack = alloc::vec![b'a'; len];
            assert!(is_ascii(&haystack));
            for position in 0..len {
                let mut haystack = haystack.clone();
                haystack[position] = 0x80;
                assert!(!is_ascii(&haystack), "{len} {position}");
            }
        }
    }

    #[test]
    fn needle_sets_find_the_same_positions_as_memchr() {
        // Needles one bit apart, ASCII needles with distinct low nibbles,
        // needles that share a low nibble, and non-ASCII needles.
        let sets = [
            [b'a', b'A', b'#'],
            [b'p', b'e', b'#'],
            [b'p', b'0', b' '],
            [0xC0, 0xE0, 0x80],
        ];
        for len in [32usize, 33, 287, 288, 289, 545, 1_000, 4_133] {
            for set in sets {
                // Every byte value, so that the bytes sharing a needle's low
                // nibble and the bytes above 0x7F are all tested.
                let background = (0..len)
                    .map(|index| (index * 37 % 256) as u8)
                    .map(|byte| if set.contains(&byte) { b'.' } else { byte })
                    .collect::<Vec<u8>>();
                for position in [0, 31, 32, 288, 289, len / 2, len - 1, len] {
                    for needle in set {
                        let mut haystack = background.clone();
                        if let Some(byte) = haystack.get_mut(position) {
                            *byte = needle;
                        }
                        assert_eq!(
                            memchr2(set[0], set[1], &haystack),
                            memchr::memchr2(set[0], set[1], &haystack),
                            "{set:?} {len} {position}"
                        );
                        assert_eq!(
                            memchr3(set[0], set[1], set[2], &haystack),
                            memchr::memchr3(set[0], set[1], set[2], &haystack),
                            "{set:?} {len} {position}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_single_position_is_found_from_both_ends() {
        for len in [9, 15, 47, 100, 127, 32 + 256 * 2 + 45] {
            for position in 0..len {
                let mut haystack = alloc::vec![b'.'; len];
                haystack[position] = b'x';
                assert_eq!(memchr(b'x', &haystack), Some(position));
                assert_eq!(memrchr(b'x', &haystack), Some(position));
            }
        }
    }

    #[test]
    fn find_non_ascii_or_byte_matches_scalar_across_lengths() {
        for len in [0usize, 1, 15, 16, 17, 31, 32, 33, 47, 64, 127] {
            let base = alloc::vec![b'a'; len];
            assert_eq!(find_non_ascii_or_byte(b'x', &base), len, "len={len}");
            for pos in [0, 1, 15, 16, 17, 31, 32, len.saturating_sub(1)] {
                if pos >= len {
                    continue;
                }
                for marker in [b'x', 0x80, 0xFF] {
                    let mut hay = base.clone();
                    hay[pos] = marker;
                    let expected = hay
                        .iter()
                        .position(|&b| b == b'x' || b >= 0x80)
                        .unwrap_or(len);
                    assert_eq!(
                        find_non_ascii_or_byte(b'x', &hay),
                        expected,
                        "len={len} pos={pos} marker={marker:#x}"
                    );
                }
            }
            if len >= 18 {
                let mut hay = base.clone();
                hay[17] = b'x';
                hay[3] = 0xC3;
                assert_eq!(find_non_ascii_or_byte(b'x', &hay), 3);
                hay[2] = b'x';
                assert_eq!(find_non_ascii_or_byte(b'x', &hay), 2);
            }
        }
    }

    #[test]
    fn byte_mask_short_matches_scalar_for_all_short_lengths() {
        for len in 0usize..=32 {
            let mut hay = alloc::vec![b'.'; len];
            assert_eq!(byte_mask_short(b':', &hay), 0, "empty mask len={len}");
            let mut expected = 0u32;
            for pos in (0..len).step_by(3) {
                hay[pos] = b':';
                expected |= 1u32 << pos;
            }
            assert_eq!(byte_mask_short(b':', &hay), expected, "step mask len={len}");
            if len > 0 {
                let mut single = alloc::vec![b'.'; len];
                single[len - 1] = b':';
                assert_eq!(
                    byte_mask_short(b':', &single),
                    1u32 << (len - 1),
                    "tail bit len={len}"
                );
            }
        }
    }

    #[test]
    fn memchr_or_len_and_memchr2_or_len_match_scalar_across_thresholds() {
        use super::{memchr_or_len, memchr2_or_len};

        let lengths = [
            0usize, 1, 7, 15, 16, 17, 31, 32, 33, 63, 64, 65, 287, 288, 289, 320, 321, 360,
        ];
        for len in lengths {
            let empty = alloc::vec![b'.'; len];
            assert_eq!(memchr_or_len(b'{', &empty), len, "absent1 len={len}");
            assert_eq!(
                memchr2_or_len(b'{', b'\n', &empty),
                len,
                "absent2 len={len}"
            );
            let mut positions = alloc::vec![];
            for p in [0, 1, 15, 16, 17, 31, 32, 33, 63, 64, 287, 288, 319, 320] {
                if p < len {
                    positions.push(p);
                }
            }
            if len > 0 {
                positions.push(len - 1);
            }
            for pos in positions {
                let mut hay = alloc::vec![b'.'; len];
                hay[pos] = b'{';
                assert_eq!(memchr_or_len(b'{', &hay), pos, "one len={len} pos={pos}");
                assert_eq!(
                    memchr2_or_len(b'{', b'\n', &hay),
                    pos,
                    "two-first len={len} pos={pos}"
                );
                hay[pos] = b'\n';
                assert_eq!(
                    memchr2_or_len(b'{', b'\n', &hay),
                    pos,
                    "two-second len={len} pos={pos}"
                );
            }
        }
    }
}
