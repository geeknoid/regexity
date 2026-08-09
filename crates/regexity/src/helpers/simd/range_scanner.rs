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

use core::arch;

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
    /// Whether the scalar membership test reads [`Self::bitmap`] rather than
    /// walking [`Self::ranges`].
    scalar_bitmap: bool,
    /// Membership of every byte, consulted by the scalar tail of a class with
    /// enough ranges that walking the list per byte costs more than the load.
    bitmap: [u64; 4],
    /// The class as two `(lo, hi - lo)` slots for the scalar walk, the second a
    /// copy of the first when only one range exists. Two unsigned compares on
    /// fixed slots cost less than a loop over [`Self::ranges`].
    walk: [(u8, u8); 2],
    /// The `pshufb`/`vqtbl1q` classifier tables for the ASCII members: `lo[l]`
    /// carries a bit per high nibble that pairs with low nibble `l`, and `hi[h]`
    /// selects that bit. A byte is an ASCII member iff `lo[b & 0xF] & hi[b >> 4]`
    /// is non-zero, which is a constant five vector operations per chunk for any
    /// class at all -- where testing the ranges directly costs two compares each.
    ///
    /// Eight bits is exactly enough because the high nibble of an ASCII byte is
    /// `0..8`: `hi[8..16]` is zero, so a byte above `0x7F` never matches the
    /// tables. The x86 classifiers test it with [`Self::nibble_high`], and the
    /// NEON ones with [`Self::include_high`] and [`Self::high_ranges`].
    nibble_lo: [u8; 16],
    nibble_hi: [u8; 16],
    /// The table [`Self::nibble_lo`] would be for the bytes above `0x7F`:
    /// `high[l]` carries bit `h - 8` for each member `h << 4 | l` with `h >= 8`.
    /// The x86 classifiers look it up with the byte's top bit flipped, so each
    /// table answers for its own half and the two results `or` together. That
    /// classifies every byte in three operations more than the ASCII tables,
    /// where testing the high ranges directly costs two compares each.
    #[cfg(target_arch = "x86_64")]
    nibble_high: [u8; 16],
    /// How the x86 classifiers treat the bytes above `0x7F`: [`HIGH_NONE`],
    /// [`HIGH_ALL`] or [`HIGH_TABLE`], so a class looks up
    /// [`Self::nibble_high`] only when the top bit alone does not decide.
    #[cfg(target_arch = "x86_64")]
    high_mode: u8,
    /// Member ranges above `0x7F` that the `include_high` blanket does not
    /// already cover, tested per chunk in the old compare-chain way beside
    /// either classifier.
    ///
    /// The emitter's presence scans use it for the exact lead bytes of a
    /// class's non-ASCII members, so the ASCII members keep the tables.
    high_ranges: Box<[(u8, u8)]>,
    /// The only member of a one-byte class, whose forward search is the
    /// unrolled single-byte search rather than a class test per vector.
    byte: Option<u8>,
    /// The members of a class of at most [`PAIR_BYTES`] bytes and their
    /// count, zero for any other class, which the pair scan compares one by
    /// one.
    #[cfg(target_arch = "x86_64")]
    small: ([u8; PAIR_BYTES], u8),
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
            // SSE2 without SSSE3 has no pshufb. Its compare-per-range path loses to
            // the scalar bitmap above two ranges, so use the bitmap beyond that cutoff.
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

/// The shortest rest below one vector that a 128-bit arm classifies with an
/// overlapping load rather than the scalar walk. Below it, the call and the
/// constants cost more than the bytes they replace.
#[cfg(target_arch = "x86_64")]
const SIMD_TAIL_MIN: usize = 6;

/// The most single bytes per class that the pair scan compares one by one.
/// Three compares and their two `or`s cost about as much as a nibble lookup.
#[cfg(target_arch = "x86_64")]
const PAIR_BYTES: usize = 3;

/// Drives a 32-start pair scan from `from`, where `block(ptr)` returns the
/// match mask of the 32 starts at `ptr` and reads the 33 bytes from it. One
/// overlapping block ends the scan instead of a scalar walk, with the starts
/// that earlier blocks already rejected masked off. A haystack shorter than
/// one block is copied into a padded block, unless fewer than
/// [`SIMD_TAIL_MIN`] bytes remain, which return `Err(from)` for the caller to
/// walk. Requires `from + 1 < haystack.len()`.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn pair_blocks(
    haystack: &[u8],
    from: usize,
    block: impl Fn(*const u8) -> u32,
) -> Result<Option<usize>, usize> {
    const LANES: usize = 32;
    let len = haystack.len();
    let Some(last) = len.checked_sub(LANES + 1) else {
        let rest = &haystack[from..];
        if rest.len() < SIMD_TAIL_MIN {
            return Err(from);
        }
        let padded = pad_block(rest);
        // Only the starts with a following byte inside the haystack count.
        let mask = block(padded.as_ptr()) & ((1u32 << (rest.len() - 1)) - 1);
        return Ok((mask != 0).then(|| from + mask.trailing_zeros() as usize));
    };
    // A pointer cursor keeps the base out of the loop's live registers.
    let base = haystack.as_ptr();
    let end = base.wrapping_add(last);
    let mut cursor = base.wrapping_add(from);
    while cursor <= end {
        let mask = block(cursor);
        if mask != 0 {
            return Ok(Some(
                cursor.addr() - base.addr() + mask.trailing_zeros() as usize,
            ));
        }
        cursor = cursor.wrapping_add(LANES);
    }
    let at = cursor.addr() - base.addr();
    if at + 1 >= len {
        return Ok(None);
    }
    // `last < at <= len - 2 == last + 31`, so the shift is within the word.
    let mask = block(end) & (u32::MAX << (at - last));
    Ok((mask != 0).then(|| last + mask.trailing_zeros() as usize))
}

/// The bytes of `ranges` and their count, or `None` when they are more than
/// [`PAIR_BYTES`] or none.
#[cfg(target_arch = "x86_64")]
fn small_byte_set(ranges: &[(u8, u8)]) -> Option<([u8; PAIR_BYTES], u8)> {
    let mut bytes = [0u8; PAIR_BYTES];
    let mut len = 0u8;
    for &(lo, hi) in ranges {
        for byte in lo..=hi {
            *bytes.get_mut(usize::from(len))? = byte;
            len += 1;
        }
    }
    (len > 0).then_some((bytes, len))
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// `rest`, at most 32 bytes, at the front of a zeroed block that one pair
/// load reads whole. Two overlapping fixed-size moves replace a
/// variable-length copy.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn pad_block(rest: &[u8]) -> [u8; 64] {
    let mut padded = [0u8; 64];
    let n = rest.len();
    if n >= 16 {
        padded[..16].copy_from_slice(&rest[..16]);
        padded[n - 16..n].copy_from_slice(&rest[n - 16..]);
    } else if n >= 8 {
        padded[..8].copy_from_slice(&rest[..8]);
        padded[n - 8..n].copy_from_slice(&rest[n - 8..]);
    } else if n >= 4 {
        padded[..4].copy_from_slice(&rest[..4]);
        padded[n - 4..n].copy_from_slice(&rest[n - 4..]);
    } else {
        padded[..n].copy_from_slice(rest);
    }
    padded
}

/// The shortest scan that a one-byte class hands to [`super::memchr`]. Below
/// it, `memchr` does not reach its 256-byte loop and its dispatch costs more
/// than the range path saves.
const ONE_BYTE_MEMCHR_MIN: usize = 32 + 256;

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

/// Whether the x86 nibble classifiers of `backend` also classify the bytes
/// above `0x7F` with tables, which is what lets a class with many high ranges
/// use them.
const fn tables_classify_high(backend: Backend) -> bool {
    match backend {
        #[cfg(target_arch = "x86_64")]
        Backend::Avx2 => true,
        _ => false,
    }
}

// How the x86 nibble classifiers treat the bytes above `0x7F`, as the `HIGH`
// parameter of [`Nibble256::select`] and [`Nibble128::select`].
/// No byte above `0x7F` is a member.
#[cfg(target_arch = "x86_64")]
const HIGH_NONE: u8 = 0;
/// Every byte above `0x7F` is a member, which the top bit alone decides.
#[cfg(target_arch = "x86_64")]
const HIGH_ALL: u8 = 1;
/// [`RangeScanner::nibble_high`] decides.
#[cfg(target_arch = "x86_64")]
const HIGH_TABLE: u8 = 2;

/// `ROWS[h]` is the bit that high nibble `h` owns in a row of the low-nibble
/// tables: the ASCII table owns rows `0..8`, and the high table rows `8..16`.
#[cfg(target_arch = "x86_64")]
const ROWS: [u8; 16] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];

/// The x86 nibble classifier of one class, with its tables in 256-bit
/// registers. `_mm256_shuffle_epi8` looks up within each 128-bit half, so each
/// half holds its own copy of each table.
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
struct Nibble256 {
    lo: arch::x86_64::__m256i,
    high: arch::x86_64::__m256i,
    rows: arch::x86_64::__m256i,
}

#[cfg(target_arch = "x86_64")]
impl Nibble256 {
    #[target_feature(enable = "avx2")]
    #[inline]
    fn new(scanner: &RangeScanner) -> Self {
        use core::arch::x86_64::*;
        Self {
            lo: _mm256_broadcastsi128_si256(load128(&scanner.nibble_lo)),
            high: _mm256_broadcastsi128_si256(load128(&scanner.nibble_high)),
            rows: _mm256_broadcastsi128_si256(load128(&ROWS)),
        }
    }

    /// A vector that is non-zero in exactly the lanes of `v` that are members.
    ///
    /// A lane index with the top bit set looks up zero, so the ASCII table
    /// answers for the ASCII bytes alone, and flipping the top bit hands the
    /// other half to the high table.
    #[target_feature(enable = "avx2")]
    #[inline]
    fn select<const HIGH: u8>(self, v: arch::x86_64::__m256i) -> arch::x86_64::__m256i {
        use core::arch::x86_64::*;
        let top = _mm256_set1_epi8(0x80u8 as i8);
        let mut row = _mm256_shuffle_epi8(self.lo, v);
        if HIGH == HIGH_TABLE {
            row = _mm256_or_si256(
                row,
                _mm256_shuffle_epi8(self.high, _mm256_xor_si256(v, top)),
            );
        }
        let nibble = _mm256_and_si256(_mm256_srli_epi16(v, 4), _mm256_set1_epi8(0x0F));
        let selected = _mm256_and_si256(row, _mm256_shuffle_epi8(self.rows, nibble));
        if HIGH == HIGH_ALL {
            _mm256_or_si256(selected, _mm256_and_si256(v, top))
        } else {
            selected
        }
    }

    /// The lanes of `v` that are not members, all ones, for a `HIGH` chosen
    /// at run time.
    #[target_feature(enable = "avx2")]
    #[inline]
    fn misses(self, v: arch::x86_64::__m256i, mode: u8) -> arch::x86_64::__m256i {
        use core::arch::x86_64::*;
        let selected = match mode {
            HIGH_NONE => self.select::<{ HIGH_NONE }>(v),
            HIGH_ALL => self.select::<{ HIGH_ALL }>(v),
            _ => self.select::<{ HIGH_TABLE }>(v),
        };
        _mm256_cmpeq_epi8(selected, _mm256_setzero_si256())
    }

    /// The member lanes of `v` as a bit mask, for a `HIGH` chosen at run time.
    #[target_feature(enable = "avx2")]
    #[inline]
    fn members(self, v: arch::x86_64::__m256i, mode: u8) -> u32 {
        !(arch::x86_64::_mm256_movemask_epi8(self.misses(v, mode)) as u32)
    }
}

/// [`Nibble256`] in 128-bit registers, for the SSSE3 arms.
#[cfg(target_arch = "x86_64")]
#[derive(Clone, Copy)]
struct Nibble128 {
    lo: arch::x86_64::__m128i,
    high: arch::x86_64::__m128i,
    rows: arch::x86_64::__m128i,
}

#[cfg(target_arch = "x86_64")]
impl Nibble128 {
    #[target_feature(enable = "ssse3")]
    #[inline]
    fn new(scanner: &RangeScanner) -> Self {
        Self {
            lo: load128(&scanner.nibble_lo),
            high: load128(&scanner.nibble_high),
            rows: load128(&ROWS),
        }
    }

    /// As [`Nibble256::select`].
    #[target_feature(enable = "ssse3")]
    #[inline]
    fn select<const HIGH: u8>(self, v: arch::x86_64::__m128i) -> arch::x86_64::__m128i {
        use core::arch::x86_64::*;
        let top = _mm_set1_epi8(0x80u8 as i8);
        let mut row = _mm_shuffle_epi8(self.lo, v);
        if HIGH == HIGH_TABLE {
            row = _mm_or_si128(row, _mm_shuffle_epi8(self.high, _mm_xor_si128(v, top)));
        }
        let nibble = _mm_and_si128(_mm_srli_epi16(v, 4), _mm_set1_epi8(0x0F));
        let selected = _mm_and_si128(row, _mm_shuffle_epi8(self.rows, nibble));
        if HIGH == HIGH_ALL {
            _mm_or_si128(selected, _mm_and_si128(v, top))
        } else {
            selected
        }
    }
}

/// Find the first hit in whole 128-byte blocks with the nibble tables, four
/// chunks per branch. `Ok` holds the offset of the hit, and `Err` the number
/// of bytes that hold none. `HIGH` is as in [`Nibble256::select`], and
/// `NEGATE` finds the first non-member instead.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn find_avx2_blocks<const HIGH: u8, const NEGATE: bool>(
    blocks: &[[u8; 128]],
    tables: Nibble256,
) -> Result<usize, usize> {
    use core::arch::x86_64::*;
    let zero = _mm256_setzero_si256();
    let classify = |block: &[u8; 128], offset: usize| {
        let v = load256(
            block[offset..offset + 32]
                .try_into()
                .expect("fixed-width chunk"),
        );
        tables.select::<HIGH>(v)
    };
    for (n, block) in blocks.iter().enumerate() {
        let lanes = [0, 32, 64, 96].map(|offset| classify(block, offset));
        let hit = if NEGATE {
            let min = _mm256_min_epu8(
                _mm256_min_epu8(lanes[0], lanes[1]),
                _mm256_min_epu8(lanes[2], lanes[3]),
            );
            _mm256_movemask_epi8(_mm256_cmpeq_epi8(min, zero)) != 0
        } else {
            let any = _mm256_or_si256(
                _mm256_or_si256(lanes[0], lanes[1]),
                _mm256_or_si256(lanes[2], lanes[3]),
            );
            _mm256_testz_si256(any, any) == 0
        };
        if hit {
            for (index, lane) in lanes.into_iter().enumerate() {
                let misses = _mm256_movemask_epi8(_mm256_cmpeq_epi8(lane, zero)) as u32;
                let mask = if NEGATE { misses } else { !misses };
                if mask != 0 {
                    return Ok(n * 128 + index * 32 + mask.trailing_zeros() as usize);
                }
            }
        }
    }
    Err(blocks.len() * 128)
}

/// Find the first byte at or after `from` whose membership in the class of the
/// two `(lo, hi - lo)` slots differs from `NEGATE`, in whole 32-byte chunks: the
/// first chunk alone, so a near hit pays for one chunk only, then four chunks
/// per branch. `Ok` holds the position of the hit, and `Err` the position where
/// the unscanned rest, shorter than one chunk, starts.
///
/// A member byte `b` has `b - lo <= span` unsigned, which `min` turns into an
/// equality: three operations per slot, where testing `lo <= b <= hi` costs five.
/// `TWO` is false when both slots hold the same range.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[inline]
fn find_avx2_slots<const TWO: bool, const NEGATE: bool>(
    haystack: &[u8],
    from: usize,
    walk: [(u8, u8); 2],
) -> Result<usize, usize> {
    use core::arch::x86_64::*;
    let [(lo0, span0), (lo1, span1)] = walk;
    let lo0 = _mm256_set1_epi8(lo0 as i8);
    let span0 = _mm256_set1_epi8(span0 as i8);
    let lo1 = _mm256_set1_epi8(lo1 as i8);
    let span1 = _mm256_set1_epi8(span1 as i8);
    let ones = _mm256_set1_epi8(-1);
    let classify = |chunk: &[u8]| {
        let v = load256(chunk.try_into().expect("fixed-width chunk"));
        let d0 = _mm256_sub_epi8(v, lo0);
        let member = _mm256_cmpeq_epi8(_mm256_min_epu8(d0, span0), d0);
        if TWO {
            let d1 = _mm256_sub_epi8(v, lo1);
            _mm256_or_si256(member, _mm256_cmpeq_epi8(_mm256_min_epu8(d1, span1), d1))
        } else {
            member
        }
    };
    let hits = |member: __m256i| {
        let mask = _mm256_movemask_epi8(member) as u32;
        if NEGATE { !mask } else { mask }
    };
    let (chunks, _) = haystack[from..].as_chunks::<32>();
    let Some(first) = chunks.first() else {
        return Err(from);
    };
    let mask = hits(classify(first));
    if mask != 0 {
        return Ok(from + mask.trailing_zeros() as usize);
    }
    let mut at = from + 32;
    let (blocks, _) = haystack[at..].as_chunks::<128>();
    for block in blocks {
        let lanes = [0, 32, 64, 96].map(|offset| classify(&block[offset..offset + 32]));
        // Without `NEGATE`, a hit is any member lane; with it, any lane that
        // is not a member, which is a block whose `and` is not all ones.
        let hit = if NEGATE {
            let all = _mm256_and_si256(
                _mm256_and_si256(lanes[0], lanes[1]),
                _mm256_and_si256(lanes[2], lanes[3]),
            );
            _mm256_testc_si256(all, ones) == 0
        } else {
            let any = _mm256_or_si256(
                _mm256_or_si256(lanes[0], lanes[1]),
                _mm256_or_si256(lanes[2], lanes[3]),
            );
            _mm256_testz_si256(any, any) == 0
        };
        if hit {
            for (index, lane) in lanes.into_iter().enumerate() {
                let mask = hits(lane);
                if mask != 0 {
                    return Ok(at + index * 32 + mask.trailing_zeros() as usize);
                }
            }
        }
        at += 128;
    }
    let (chunks, _) = haystack[at..].as_chunks::<32>();
    for chunk in chunks {
        let mask = hits(classify(chunk));
        if mask != 0 {
            return Ok(at + mask.trailing_zeros() as usize);
        }
        at += 32;
    }
    Err(at)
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
        let walk = Self::walk_slots(ranges, include_high);
        // The ASCII tables beat the compare chain from a few ASCII ranges up.
        // Where the tables also classify the high bytes, they beat it for any
        // class too wide for the two walk slots, because the chain pays two
        // compares per range on every chunk.
        let ascii_ranges = ranges.iter().filter(|&&(lo, _)| lo < 0x80).count();
        let nibble = ascii_ranges >= nibble_min_ranges(backend)
            || (walk.is_none() && tables_classify_high(backend));

        // The tables are built only when the classifier that reads them was
        // chosen: the build walks the member bytes, and a scanner is built once
        // per pattern behind a `OnceLock` -- but that once happens inside the
        // measured work, so building tables a class will never consult was
        // visible in the instruction count of the small `class/*` cases.
        let scalar_bitmap = Self::scalar_bitmap(nibble, walk.is_none());
        let tables = if nibble {
            Self::tables(ranges, include_high)
        } else if scalar_bitmap {
            Tables {
                bitmap: Self::bitmap(ranges, include_high),
                ..Tables::default()
            }
        } else {
            Tables::default()
        };

        Self {
            ranges: ranges.to_vec().into_boxed_slice(),
            include_high,
            path: Path::new(backend, nibble, ranges.len()),
            bitmap: tables.bitmap,
            walk: walk.unwrap_or_default(),
            nibble,
            scalar_bitmap,
            nibble_lo: tables.lo,
            nibble_hi: tables.hi,
            #[cfg(target_arch = "x86_64")]
            high_mode: tables.high_mode(),
            #[cfg(target_arch = "x86_64")]
            nibble_high: tables.high,
            high_ranges: high_ranges.into_boxed_slice(),
            byte: match ranges {
                [(lo, hi)] if lo == hi && !include_high => Some(*lo),
                _ => None,
            },
            #[cfg(target_arch = "x86_64")]
            small: small_byte_set(ranges)
                .filter(|_| !include_high)
                .unwrap_or_default(),
        }
    }
}

/// Scalar state for [`RangeScanner::count_qualified_runs`].
#[derive(Default)]
struct QualifiedRuns {
    count: usize,
    open: bool,
    failed: bool,
}

impl QualifiedRuns {
    #[inline]
    fn push(&mut self, member: bool, first: bool, rest: bool) {
        if member {
            if self.open {
                self.failed |= !rest;
            } else {
                self.open = true;
                self.failed = !first;
            }
        } else if self.open {
            self.count += usize::from(!self.failed);
            self.open = false;
        }
    }

    #[inline]
    fn finish(self) -> usize {
        self.count + usize::from(self.open && !self.failed)
    }
}

const ASCII_WORD: [bool; 256] = {
    let mut table = [false; 256];
    let mut byte = 0usize;
    while byte < 128 {
        let b = byte as u8;
        table[byte] = b.is_ascii_alphanumeric() || b == b'_';
        byte += 1;
    }
    table
};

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
    let mut at = from.min(bytes.len());
    while at < bytes.len() && ASCII_WORD[bytes[at] as usize] {
        at += 1;
    }
    at
}

/// Find the first index `>= from` whose byte lies in `lo..=hi` and is not
/// preceded by an ASCII word byte (`[0-9A-Za-z_]`).
#[doc(hidden)]
#[inline]
#[must_use]
pub fn find_ascii_word_start_in_range(bytes: &[u8], from: usize, lo: u8, hi: u8) -> Option<usize> {
    if from >= bytes.len() || lo > hi {
        return None;
    }
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if hi < 128 && bytes.len() - from >= 32 && std::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 was detected immediately above and `hi < 128` keeps
        // `hi - lo < 127` for the biased signed range comparison.
        return unsafe { find_ascii_word_start_in_range_avx2(bytes, from, lo, hi) };
    }
    let mut at = from;
    while at < bytes.len() {
        let byte = bytes[at];
        if byte >= lo && byte <= hi && (at == 0 || !ASCII_WORD[bytes[at - 1] as usize]) {
            return Some(at);
        }
        at += 1;
    }
    None
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
unsafe fn find_ascii_word_start_in_range_avx2(
    bytes: &[u8],
    from: usize,
    lo: u8,
    hi: u8,
) -> Option<usize> {
    use core::arch::x86_64::{
        _mm256_cmpeq_epi8, _mm256_cmpgt_epi8, _mm256_loadu_si256, _mm256_movemask_epi8,
        _mm256_or_si256, _mm256_set1_epi8, _mm256_sub_epi8,
    };

    let off_target = _mm256_set1_epi8(lo.wrapping_sub(0x80).cast_signed());
    let thr_target = _mm256_set1_epi8(i8::MIN.wrapping_add((hi - lo).cast_signed() + 1));
    let off_dig = _mm256_set1_epi8(b'0'.wrapping_sub(0x80).cast_signed());
    let thr_dig = _mm256_set1_epi8(i8::MIN.wrapping_add(10));
    let off_alpha = _mm256_set1_epi8(b'a'.wrapping_sub(0x80).cast_signed());
    let thr_alpha = _mm256_set1_epi8(i8::MIN.wrapping_add(26));
    let bit_20 = _mm256_set1_epi8(0x20);
    let under = _mm256_set1_epi8(b'_'.cast_signed());

    let ptr = bytes.as_ptr();
    let len = bytes.len();
    let mut at = from;
    while at + 32 <= len {
        // SAFETY: `at + 32 <= len` keeps `ptr.add(at)` within `bytes`.
        let chunk_ptr = unsafe { ptr.add(at) };
        // SAFETY: `at + 32 <= len` keeps the 32-byte unaligned load in bounds.
        let v = unsafe { _mm256_loadu_si256(chunk_ptr.cast()) };
        let in_target = _mm256_cmpgt_epi8(thr_target, _mm256_sub_epi8(v, off_target));
        let target_mask = _mm256_movemask_epi8(in_target).cast_unsigned();
        if target_mask != 0 {
            let in_dig = _mm256_cmpgt_epi8(thr_dig, _mm256_sub_epi8(v, off_dig));
            let lower = _mm256_or_si256(v, bit_20);
            let in_alpha = _mm256_cmpgt_epi8(thr_alpha, _mm256_sub_epi8(lower, off_alpha));
            let is_under = _mm256_cmpeq_epi8(v, under);
            let word_vec = _mm256_or_si256(_mm256_or_si256(in_dig, in_alpha), is_under);
            let word_mask = _mm256_movemask_epi8(word_vec).cast_unsigned();
            let prev_bit = if at > 0 {
                // SAFETY: `0 < at` and `at + 32 <= len`, so `at - 1 < len`.
                let prev_ptr = unsafe { ptr.add(at - 1) };
                // SAFETY: `prev_ptr` points to a valid byte in `bytes`.
                let prev = unsafe { *prev_ptr };
                u32::from(ASCII_WORD[usize::from(prev)])
            } else {
                0
            };
            let prev_word_mask = (word_mask << 1) | prev_bit;
            let valid = target_mask & !prev_word_mask;
            if valid != 0 {
                return Some(at + valid.trailing_zeros() as usize);
            }
        }
        at += 32;
    }
    while at < len {
        let byte = bytes[at];
        if byte >= lo && byte <= hi && (at == 0 || !ASCII_WORD[bytes[at - 1] as usize]) {
            return Some(at);
        }
        at += 1;
    }
    None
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

#[cfg(all(feature = "std", target_arch = "x86_64"))]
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

#[cfg(all(feature = "std", target_arch = "x86_64"))]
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

/// The membership bitmap and the nibble tables of a class.
#[derive(Default)]
struct Tables {
    bitmap: [u64; 4],
    lo: [u8; 16],
    hi: [u8; 16],
    #[cfg(target_arch = "x86_64")]
    high: [u8; 16],
}

#[cfg(target_arch = "x86_64")]
impl Tables {
    /// The [`RangeScanner::high_mode`] of these tables.
    fn high_mode(&self) -> u8 {
        if self.high == [0; 16] {
            HIGH_NONE
        } else if self.high == [0xFF; 16] {
            HIGH_ALL
        } else {
            HIGH_TABLE
        }
    }
}

impl RangeScanner {
    /// The membership bitmap and the nibble tables for `ranges`, derived from
    /// the range list itself rather than by sweeping all 256 bytes.
    ///
    /// The ASCII part of a range reaches `lo` and `hi`, and the part above
    /// `0x7F` reaches `high` alone, together with `include_high`.
    fn tables(ranges: &[(u8, u8)], include_high: bool) -> Tables {
        let mut tables = Tables {
            bitmap: Self::bitmap(ranges, include_high),
            ..Tables::default()
        };
        for &(lo, hi) in ranges {
            for b in lo..=hi.min(0x7F) {
                tables.lo[(b & 0x0F) as usize] |= 1 << (b >> 4);
                tables.hi[(b >> 4) as usize] |= 1 << (b >> 4);
            }
            #[cfg(target_arch = "x86_64")]
            for b in lo.max(0x80)..=hi {
                tables.high[(b & 0x0F) as usize] |= 1 << ((b >> 4) - 8);
            }
        }
        #[cfg(target_arch = "x86_64")]
        if include_high {
            tables.high = [0xFF; 16];
        }
        tables
    }

    /// The membership bitmap alone, for a class whose scalar test reads it
    /// without the nibble tables.
    fn bitmap(ranges: &[(u8, u8)], include_high: bool) -> [u64; 4] {
        let mut bitmap = [0u64; 4];
        for &(lo, hi) in ranges {
            if lo <= hi {
                set_bits(&mut bitmap, lo, hi);
            }
        }
        if include_high {
            set_bits(&mut bitmap, 0x80, 0xFF);
        }
        bitmap
    }

    /// Whether the scalar test reads the bitmap. The nibble classifier always
    /// builds it. Without that classifier, a walk of one or two ranges beats
    /// the load, but a longer walk does not, and a class whose non-ASCII
    /// members add lead-byte ranges reaches that length with few ASCII ranges.
    const fn scalar_bitmap(nibble: bool, no_walk: bool) -> bool {
        nibble || no_walk
    }

    /// The `(lo, hi - lo)` slots of [`Self::walk`], counting `include_high` as
    /// the range `0x80..=0xFF`, or `None` when the class has no member or more
    /// than two ranges. Inverted ranges are empty and are left out.
    fn walk_slots(ranges: &[(u8, u8)], include_high: bool) -> Option<[(u8, u8); 2]> {
        let mut slots = ranges
            .iter()
            .filter(|&&(lo, hi)| lo <= hi)
            .map(|&(lo, hi)| (lo, hi - lo))
            .chain(include_high.then_some((0x80, 0x7F)));
        let first = slots.next()?;
        let second = slots.next().unwrap_or(first);
        slots.next().is_none().then_some([first, second])
    }

    /// Force a backend and classifier, rebuilding whatever tables that choice
    /// reads. Tests use it to hold every path against the scalar oracle on one
    /// class, which `new` cannot do: it picks exactly one.
    #[cfg(test)]
    fn force(&mut self, backend: Backend, nibble: bool) {
        self.path = Path::new(backend, nibble, self.ranges.len());
        self.byte = None;
        #[cfg(target_arch = "x86_64")]
        {
            self.small = ([0; PAIR_BYTES], 0)
        };
        self.nibble = nibble;
        let walk = Self::walk_slots(&self.ranges, self.include_high);
        self.walk = walk.unwrap_or_default();
        self.scalar_bitmap = Self::scalar_bitmap(nibble, walk.is_none());
        let tables = Self::tables(&self.ranges, self.include_high);
        self.bitmap = tables.bitmap;
        self.nibble_lo = tables.lo;
        self.nibble_hi = tables.hi;
        #[cfg(target_arch = "x86_64")]
        {
            self.high_mode = tables.high_mode();
            self.nibble_high = tables.high;
        }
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
        if self.scalar_bitmap {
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
        let [(lo0, span0), (lo1, span1)] = self.walk;
        (b.wrapping_sub(lo0) <= span0) | (b.wrapping_sub(lo1) <= span1)
    }

    /// The byte offset of the first class member at or after `from`, if any.
    #[inline]
    #[must_use]
    pub fn find(&self, haystack: &[u8], from: usize) -> Option<usize> {
        self.find_impl(haystack, from, false)
    }

    /// [`Self::find_pair`], found as `find` finds members of this class, with
    /// a test of the byte after each, until rejected members come dense. Then
    /// one pair scan goes on, where restarting `find` for every rejection costs
    /// more than the scan.
    #[inline]
    #[must_use]
    pub fn find_pair_sparse(
        &self,
        second: &Self,
        haystack: &[u8],
        from: usize,
        find: impl Fn(&[u8], usize) -> Option<usize>,
    ) -> Option<usize> {
        let mut at = from;
        let mut misses = 0usize;
        loop {
            let candidate = find(haystack, at)?;
            if haystack
                .get(candidate + 1)
                .is_some_and(|&byte| second.member(byte))
            {
                return Some(candidate);
            }
            misses += 1;
            at = candidate + 1;
            if misses >= 2 && misses * 128 > at - from {
                return self.find_pair(second, haystack, at);
            }
        }
    }

    /// The first position whose byte belongs to this class and whose following
    /// byte belongs to `second`.
    #[expect(
        clippy::inline_always,
        reason = "inlining the short single-byte second fast path avoids AVX2 register spills in callers"
    )]
    #[inline(always)]
    #[must_use]
    pub fn find_pair(&self, second: &Self, haystack: &[u8], from: usize) -> Option<usize> {
        if from >= haystack.len().saturating_sub(1) {
            return None;
        }
        if let Some(needle) = second.byte
            && second.high_ranges.is_empty()
            && haystack.len() - from < 128
        {
            let mut at = from + 1;
            while let Some(rel) = super::byte_search::memchr(needle, &haystack[at..]) {
                let hit = at + rel;
                if self.member(haystack[hit - 1]) {
                    return Some(hit - 1);
                }
                at = hit + 1;
            }
            return None;
        }
        self.find_pair_slow(second, haystack, from)
    }

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    #[inline(never)]
    fn find_pair_slow(&self, second: &Self, haystack: &[u8], from: usize) -> Option<usize> {
        #[cfg(target_arch = "x86_64")]
        if matches!(self.path, Path::Avx2Nibble | Path::Avx2Ranges)
            && matches!(second.path, Path::Avx2Nibble | Path::Avx2Ranges)
            && self.small.1 != 0
            && second.small.1 != 0
            // SAFETY: both paths are selected only after AVX2 detection.
            && let Some(found) = unsafe {
                Self::find_pair_avx2_byte_sets(
                    &self.small.0[..usize::from(self.small.1)],
                    &second.small.0[..usize::from(second.small.1)],
                    haystack,
                    from,
                )
            }
        {
            return found;
        }
        #[cfg(target_arch = "x86_64")]
        if self.path == Path::Avx2Nibble
            && second.path == Path::Avx2Nibble
            && !self.include_high
            && !second.include_high
            && self.high_ranges.is_empty()
            && second.high_ranges.is_empty()
        {
            // SAFETY: both paths are selected only after AVX2 detection.
            return unsafe { self.find_pair_avx2_nibble(second, haystack, from) };
        }
        #[cfg(target_arch = "x86_64")]
        if matches!(self.path, Path::Avx2Nibble | Path::Avx2Ranges)
            && matches!(second.path, Path::Avx2Nibble | Path::Avx2Ranges)
            && !self.include_high
            && !second.include_high
            && !(self.ranges.len() == 1 && second.ranges.len() == 1)
        {
            // Bounds held in registers beat both the tables and a range walk
            // for two small classes.
            // SAFETY: both paths are selected only after AVX2 detection.
            let found = unsafe {
                match (&*self.ranges, &*second.ranges) {
                    ([a], [b, c]) => {
                        Some(Self::find_pair_avx2_small([*a], [*b, *c], haystack, from))
                    }
                    ([a, b], [c]) => {
                        Some(Self::find_pair_avx2_small([*a, *b], [*c], haystack, from))
                    }
                    ([a, b], [c, d]) => Some(Self::find_pair_avx2_small(
                        [*a, *b],
                        [*c, *d],
                        haystack,
                        from,
                    )),
                    _ => None,
                }
            };
            if let Some(found) = found {
                return found;
            }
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

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2_nibble(&self, second: &Self, haystack: &[u8], from: usize) -> Option<usize> {
        use core::arch::x86_64::*;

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

        let block = |ptr: *const u8| {
            // SAFETY: `pair_blocks` only passes pointers to 33 readable
            // bytes, which both loads cover.
            let first_bytes = unsafe { _mm256_loadu_si256(ptr.cast()) };
            // SAFETY: the same 33-byte window covers the shifted 32-byte load.
            let second_bytes = unsafe { _mm256_loadu_si256(ptr.add(1).cast()) };
            let nonmembers = _mm256_or_si256(
                classify(first_bytes, first_lo, first_hi),
                classify(second_bytes, second_lo, second_hi),
            );
            !(_mm256_movemask_epi8(nonmembers) as u32)
        };
        let mut at = match pair_blocks(haystack, from, block) {
            Ok(found) => return found,
            Err(at) => at,
        };
        while at + 1 < haystack.len() {
            if self.member(haystack[at]) && second.member(haystack[at + 1]) {
                return Some(at);
            }
            at += 1;
        }
        None
    }

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2_single(
        (first_lo, first_hi): (u8, u8),
        (second_lo, second_hi): (u8, u8),
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let first_lo_v = _mm256_set1_epi8(first_lo as i8);
        let first_hi_v = _mm256_set1_epi8(first_hi as i8);
        let second_lo_v = _mm256_set1_epi8(second_lo as i8);
        let second_hi_v = _mm256_set1_epi8(second_hi as i8);
        let block = |ptr: *const u8| {
            // SAFETY: `pair_blocks` only passes pointers to 33 readable
            // bytes, which both loads cover.
            let first_bytes = unsafe { _mm256_loadu_si256(ptr.cast()) };
            // SAFETY: the same 33-byte window covers the shifted 32-byte load.
            let second_bytes = unsafe { _mm256_loadu_si256(ptr.add(1).cast()) };
            let first_members = _mm256_and_si256(
                _mm256_cmpeq_epi8(_mm256_max_epu8(first_bytes, first_lo_v), first_bytes),
                _mm256_cmpeq_epi8(_mm256_min_epu8(first_bytes, first_hi_v), first_bytes),
            );
            let second_members = _mm256_and_si256(
                _mm256_cmpeq_epi8(_mm256_max_epu8(second_bytes, second_lo_v), second_bytes),
                _mm256_cmpeq_epi8(_mm256_min_epu8(second_bytes, second_hi_v), second_bytes),
            );
            _mm256_movemask_epi8(_mm256_and_si256(first_members, second_members)) as u32
        };
        let mut at = match pair_blocks(haystack, from, block) {
            Ok(found) => return found,
            Err(at) => at,
        };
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

    #[expect(
        clippy::option_option,
        reason = "the outer option reports applicability and the inner option reports a match or retained node"
    )]
    /// [`Self::find_pair_avx2_bytes`] when each class holds one to
    /// [`PAIR_BYTES`] bytes, or `None` to try the other scans.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2_byte_sets(
        first: &[u8],
        second: &[u8],
        haystack: &[u8],
        from: usize,
    ) -> Option<Option<usize>> {
        match *first {
            [a] => Self::find_pair_avx2_second_bytes([a], second, haystack, from),
            [a, b] => Self::find_pair_avx2_second_bytes([a, b], second, haystack, from),
            [a, b, c] => Self::find_pair_avx2_second_bytes([a, b, c], second, haystack, from),
            _ => None,
        }
    }

    #[expect(
        clippy::option_option,
        reason = "the outer option reports applicability and the inner option reports a match or retained node"
    )]
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2_second_bytes<const FIRST: usize>(
        first: [u8; FIRST],
        second: &[u8],
        haystack: &[u8],
        from: usize,
    ) -> Option<Option<usize>> {
        Some(match *second {
            [a] => Self::find_pair_avx2_bytes(first, [a], haystack, from),
            [a, b] => Self::find_pair_avx2_bytes(first, [a, b], haystack, from),
            [a, b, c] => Self::find_pair_avx2_bytes(first, [a, b, c], haystack, from),
            _ => return None,
        })
    }

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    /// The pair scan for two small sets of single bytes, one compare per
    /// member where a range costs three and the nibble tables five.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2_bytes<const FIRST: usize, const SECOND: usize>(
        first: [u8; FIRST],
        second: [u8; SECOND],
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let first_v = first.map(|byte| _mm256_set1_epi8(byte as i8));
        let second_v = second.map(|byte| _mm256_set1_epi8(byte as i8));
        let members = |bytes, set: &[__m256i]| {
            set.iter().fold(_mm256_setzero_si256(), |members, &byte| {
                _mm256_or_si256(members, _mm256_cmpeq_epi8(bytes, byte))
            })
        };
        let block = |ptr: *const u8| {
            // SAFETY: `pair_blocks` only passes pointers to 33 readable
            // bytes, which both loads cover.
            let first_bytes = unsafe { _mm256_loadu_si256(ptr.cast()) };
            // SAFETY: the same 33-byte window covers the shifted 32-byte load.
            let second_bytes = unsafe { _mm256_loadu_si256(ptr.add(1).cast()) };
            _mm256_movemask_epi8(_mm256_and_si256(
                members(first_bytes, &first_v),
                members(second_bytes, &second_v),
            )) as u32
        };
        let mut at = match pair_blocks(haystack, from, block) {
            Ok(found) => return found,
            Err(at) => at,
        };
        while at < haystack.len().saturating_sub(1) {
            if first.contains(&haystack[at]) && second.contains(&haystack[at + 1]) {
                return Some(at);
            }
            at += 1;
        }
        None
    }

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    /// The pair scan for classes of at most two ranges each, with every bound
    /// broadcast once. A byte is in `lo..=hi` iff `max(byte, lo) == min(byte, hi)`,
    /// which also rejects every byte for an inverted range.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2_small<const FIRST: usize, const SECOND: usize>(
        first: [(u8, u8); FIRST],
        second: [(u8, u8); SECOND],
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let bounds = |(lo, hi): (u8, u8)| (_mm256_set1_epi8(lo as i8), _mm256_set1_epi8(hi as i8));
        let first_v = first.map(bounds);
        let second_v = second.map(bounds);
        let members = |bytes, ranges: &[(__m256i, __m256i)]| {
            let mut members = _mm256_setzero_si256();
            for &(lo, hi) in ranges {
                members = _mm256_or_si256(
                    members,
                    _mm256_cmpeq_epi8(_mm256_max_epu8(bytes, lo), _mm256_min_epu8(bytes, hi)),
                );
            }
            members
        };
        let block = |ptr: *const u8| {
            // SAFETY: `pair_blocks` only passes pointers to 33 readable
            // bytes, which both loads cover.
            let first_bytes = unsafe { _mm256_loadu_si256(ptr.cast()) };
            // SAFETY: the same 33-byte window covers the shifted 32-byte load.
            let second_bytes = unsafe { _mm256_loadu_si256(ptr.add(1).cast()) };
            _mm256_movemask_epi8(_mm256_and_si256(
                members(first_bytes, &first_v),
                members(second_bytes, &second_v),
            )) as u32
        };
        let mut at = match pair_blocks(haystack, from, block) {
            Ok(found) => return found,
            Err(at) => at,
        };
        let member = |byte: u8, ranges: &[(u8, u8)]| {
            ranges.iter().any(|&(lo, hi)| (lo..=hi).contains(&byte))
        };
        while at < haystack.len().saturating_sub(1) {
            if member(haystack[at], &first) && member(haystack[at + 1], &second) {
                return Some(at);
            }
            at += 1;
        }
        None
    }

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_avx2<const FIRST_NIBBLE: bool, const SECOND_NIBBLE: bool>(
        &self,
        second: &Self,
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let first_tables = Nibble256::new(self);
        let second_tables = Nibble256::new(second);
        let block = |ptr: *const u8| {
            // SAFETY: `pair_blocks` only passes pointers to 33 readable
            // bytes, which both loads cover.
            let first_bytes = unsafe { _mm256_loadu_si256(ptr.cast()) };
            // SAFETY: as above, the 33 bytes include this shifted load.
            let second_bytes = unsafe { _mm256_loadu_si256(ptr.add(1).cast()) };
            let first_members = self.pair_members_avx2::<FIRST_NIBBLE>(first_bytes, first_tables);
            let second_members =
                second.pair_members_avx2::<SECOND_NIBBLE>(second_bytes, second_tables);
            _mm256_movemask_epi8(_mm256_and_si256(first_members, second_members)) as u32
        };
        let mut at = match pair_blocks(haystack, from, block) {
            Ok(found) => return found,
            Err(at) => at,
        };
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
        bytes: arch::x86_64::__m256i,
        tables: Nibble256,
    ) -> arch::x86_64::__m256i {
        use core::arch::x86_64::*;

        // Specialize the two classifiers independently, outside the scan loop.
        if NIBBLE {
            return _mm256_xor_si256(tables.misses(bytes, self.high_mode), _mm256_set1_epi8(-1));
        }
        let mut members = _mm256_setzero_si256();
        for &(lo, hi) in &self.ranges {
            let ge = _mm256_cmpeq_epi8(_mm256_max_epu8(bytes, _mm256_set1_epi8(lo as i8)), bytes);
            let le = _mm256_cmpeq_epi8(_mm256_min_epu8(bytes, _mm256_set1_epi8(hi as i8)), bytes);
            members = _mm256_or_si256(members, _mm256_and_si256(ge, le));
        }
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
        // Runs are often empty, and one scalar test costs less than setting up
        // a vector pass that would stop on its first byte.
        let &first = haystack.get(from)?;
        if !self.member(first) {
            return Some(from);
        }
        self.find_impl(haystack, from + 1, true)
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
        let offset = if self.scalar_bitmap {
            range.iter().rposition(|&byte| self.member_bitmap(byte))
        } else {
            range.iter().rposition(|&byte| self.member_walk(byte))
        };
        offset.map(|offset| floor + offset)
    }

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn rfind_avx2(&self, haystack: &[u8]) -> Option<usize> {
        use core::arch::x86_64::*;

        const LANES: usize = 32;
        let tables = Nibble256::new(self);
        let mut end = haystack.len();
        while end >= LANES {
            let start = end - LANES;
            // SAFETY: `start..end` is a complete 32-byte chunk.
            let v = unsafe { _mm256_loadu_si256(haystack.as_ptr().add(start).cast()) };
            let mask = tables.members(v, self.high_mode);
            if mask != 0 {
                return Some(start + mask.ilog2() as usize);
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
        if haystack.len().saturating_sub(from) < min {
            return None;
        }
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
        if self.scalar_bitmap {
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

    /// Count maximal member runs whose first byte belongs to `first` and whose
    /// other bytes all belong to `rest`.
    #[inline(never)]
    #[must_use]
    pub fn count_qualified_runs(&self, first: &Self, rest: &Self, haystack: &[u8]) -> usize {
        #[cfg(target_arch = "x86_64")]
        if [self.path, first.path, rest.path]
            .iter()
            .all(|path| matches!(path, Path::Avx2Nibble | Path::Avx2Ranges))
        {
            // SAFETY: both paths require AVX2 detection at construction.
            return unsafe { self.count_qualified_runs_avx2(first, rest, haystack) };
        }
        let mut runs = QualifiedRuns::default();
        for &byte in haystack {
            runs.push(self.member(byte), first.member(byte), rest.member(byte));
        }
        runs.finish()
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn count_qualified_runs_avx2(&self, first: &Self, rest: &Self, haystack: &[u8]) -> usize {
        let (chunks, _) = haystack.as_chunks::<32>();
        let shared = core::ptr::eq(first, rest);
        let mut count = 0usize;
        // Bit 0 of `open` says a run reaches the end of the previous block, and
        // bit 0 of `tainted` says that run has already failed.
        let mut open = 0u64;
        let mut tainted = 0u64;
        let mut chunk = 0;
        while chunks.len() - chunk >= 2 {
            let low = load256(&chunks[chunk]);
            let high = load256(&chunks[chunk + 1]);
            let mask = |scanner: &Self| {
                u64::from(scanner.member_mask_avx2(low, scanner.nibble))
                    | (u64::from(scanner.member_mask_avx2(high, scanner.nibble)) << 32)
            };
            let members = mask(self);
            let rest_members = mask(rest);
            let first_members = if shared { rest_members } else { mask(first) };
            count += (open & !members & !tainted & 1) as usize;
            let starts = members & !((members << 1) | open);
            let mut bad = (starts & !first_members)
                | (members & !starts & !rest_members)
                | (tainted & open & members);
            // Spread each failure to the end of its run: `link` marks bits
            // whose run extends `2^k` positions back.
            let mut link = members & (members << 1);
            bad |= (bad << 1) & link;
            link &= link << 1;
            bad |= (bad << 2) & link;
            link &= link << 2;
            bad |= (bad << 4) & link;
            link &= link << 4;
            bad |= (bad << 8) & link;
            link &= link << 8;
            bad |= (bad << 16) & link;
            link &= link << 16;
            bad |= (bad << 32) & link;
            let ends = members & !(members >> 1) & !(1 << 63);
            count += (ends & !bad).count_ones() as usize;
            open = members >> 63;
            tainted = bad >> 63;
            chunk += 2;
        }
        let mut runs = QualifiedRuns {
            count,
            open: open != 0,
            failed: tainted != 0,
        };
        for &byte in &haystack[chunk * 32..] {
            runs.push(self.member(byte), first.member(byte), rest.member(byte));
        }
        runs.finish()
    }

    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx2")]
    fn member_mask_avx2(&self, value: arch::x86_64::__m256i, nibble: bool) -> u32 {
        use core::arch::x86_64::*;

        if nibble {
            return Nibble256::new(self).members(value, self.high_mode);
        }
        let mut selected = _mm256_setzero_si256();
        for &(lo, hi) in &self.ranges {
            let ge = _mm256_cmpeq_epi8(_mm256_max_epu8(value, _mm256_set1_epi8(lo as i8)), value);
            let le = _mm256_cmpeq_epi8(_mm256_min_epu8(value, _mm256_set1_epi8(hi as i8)), value);
            selected = _mm256_or_si256(selected, _mm256_and_si256(ge, le));
        }
        let mut members = _mm256_movemask_epi8(selected) as u32;
        if self.include_high {
            members |= _mm256_movemask_epi8(value) as u32;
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
        if min >= LANES {
            // A run of at least LANES bytes either fills an entire chunk or
            // straddles a chunk boundary, so no intra-chunk shift-AND loop is needed.
            while chunk < chunks.len() {
                let v = load256(&chunks[chunk]);
                let members = self.member_mask_avx2(v, nibble);
                if members == u32::MAX {
                    carry += LANES;
                    if carry >= min {
                        return Some(at + LANES - carry);
                    }
                } else {
                    if carry + members.trailing_ones() as usize >= min {
                        return Some(at - carry);
                    }
                    carry = members.leading_ones() as usize;
                }
                at += LANES;
                chunk += 1;
            }
        } else {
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
                // No complete run remains in this chunk, so its suffix is shorter
                // than min and is the only state needed by the next disjoint load.
                carry = members.leading_ones() as usize;
                at += LANES;
                chunk += 1;
            }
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
        let remaining = haystack.len() - from;
        // Below one vector, a haystack of at least one vector still lets a
        // 128-bit arm classify the rest with a single load that ends at the
        // haystack end. A shorter haystack gathers the rest into one vector,
        // and a rest too short to repay either call runs the scalar walk.
        if remaining < 16 {
            #[cfg(target_arch = "x86_64")]
            if remaining >= SIMD_TAIL_MIN && self.path != Path::Scalar {
                if haystack.len() >= 16 {
                    match self.path {
                        Path::Scalar => {}
                        // SAFETY: SSE2 is part of the x86_64 baseline.
                        Path::Sse2 | Path::Avx2Ranges => unsafe {
                            return self.find_sse2(haystack, from, negate);
                        },
                        // SAFETY: `Avx2Nibble` means AVX2 was confirmed present, and
                        // AVX2 implies SSSE3.
                        Path::Avx2Nibble => unsafe {
                            return self.find_ssse3(haystack, from, negate);
                        },
                    }
                }
                return self
                    .find_short(&haystack[from..], negate)
                    .map(|at| from + at);
            }
            return self.find_scalar_range(haystack, from, haystack.len(), negate);
        }
        // Shorter scans would pay `memchr`'s dispatch without reaching its
        // wide loop.
        if !negate && remaining >= ONE_BYTE_MEMCHR_MIN {
            if let Some(byte) = self.byte {
                return Self::find_one_byte(byte, haystack, from);
            }
            #[cfg(target_arch = "x86_64")]
            match self.small {
                ([a, b, ..], 2) => {
                    return super::byte_search::memchr2(a, b, &haystack[from..])
                        .map(|relative| from + relative);
                }
                ([a, b, c, ..], 3) => {
                    return super::byte_search::memchr3(a, b, c, &haystack[from..])
                        .map(|relative| from + relative);
                }
                _ => {}
            }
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
            // AVX2 implies SSSE3, and below one AVX2 vector the 128-bit pass is
            // the tail the AVX2 arm would run.
            #[cfg(target_arch = "x86_64")]
            Path::Avx2Nibble if remaining < 32 => unsafe {
                self.find_ssse3(haystack, from, negate)
            },
            #[cfg(target_arch = "x86_64")]
            // SAFETY: Avx2Nibble is selected only after detecting AVX2 support.
            Path::Avx2Nibble => unsafe { self.find_avx2(haystack, from, negate) },
            #[cfg(target_arch = "x86_64")]
            // SAFETY: SSE2 is part of the x86_64 baseline.
            Path::Avx2Ranges if remaining < 32 => unsafe { self.find_sse2(haystack, from, negate) },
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

    // Kept out of line: inlined, the `memchr` dispatch raises register pressure
    // in the generated walk loops that inline `find`, and the scan it fronts is
    // long enough that the call costs nothing measurable.
    #[inline(never)]
    fn find_one_byte(byte: u8, haystack: &[u8], from: usize) -> Option<usize> {
        super::memchr(byte, &haystack[from..]).map(|offset| from + offset)
    }

    /// The first member, or nonmember under `negate`, of a rest of
    /// [`SIMD_TAIL_MIN`] to 15 bytes in a haystack too short for one vector
    /// load. Its leading and trailing halves overlap to fill one vector, so a
    /// single classification replaces the byte-at-a-time walk.
    #[cfg(target_arch = "x86_64")]
    #[inline(never)]
    fn find_short(&self, rest: &[u8], negate: bool) -> Option<usize> {
        let len = rest.len();
        debug_assert!((SIMD_TAIL_MIN..16).contains(&len));
        let mut block = [0u8; 16];
        let half = if len >= 8 {
            block[..8].copy_from_slice(&rest[..8]);
            block[8..].copy_from_slice(&rest[len - 8..]);
            8
        } else {
            block[..4].copy_from_slice(&rest[..4]);
            block[4..8].copy_from_slice(&rest[len - 4..]);
            4
        };
        let lane = match self.path {
            Path::Scalar => return self.find_scalar_range(rest, 0, len, negate),
            // SAFETY: SSE2 is part of the x86_64 baseline.
            Path::Sse2 | Path::Avx2Ranges => unsafe { self.find_sse2(&block, 0, negate) },
            // SAFETY: `Avx2Nibble` means AVX2 was confirmed present, and AVX2
            // implies SSSE3.
            Path::Avx2Nibble => unsafe { self.find_ssse3(&block, 0, negate) },
        }?;
        // The trailing half starts `len - half` bytes in, and any lanes past it
        // are padding.
        if lane < half {
            Some(lane)
        } else if lane < 2 * half {
            Some(len - half + (lane - half))
        } else {
            None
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
        let chunk_mask = |c: &[u8; LANES]| {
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
            let mask = _mm_movemask_epi8(acc) as u32;
            if negate { !mask & 0xFFFF } else { mask }
        };
        let (chunks, tail) = haystack[from..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let mask = chunk_mask(c);
            if mask != 0 {
                return Some(from + n * LANES + mask.trailing_zeros() as usize);
            }
        }
        let done = from + chunks.len() * LANES;
        self.find_overlapping_tail(haystack, done, tail.len(), negate, chunk_mask)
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
        match (self.high_mode, negate) {
            (HIGH_NONE, false) => self.find_ssse3_with::<HIGH_NONE, false>(haystack, from),
            (HIGH_NONE, true) => self.find_ssse3_with::<HIGH_NONE, true>(haystack, from),
            (HIGH_ALL, false) => self.find_ssse3_with::<HIGH_ALL, false>(haystack, from),
            (HIGH_ALL, true) => self.find_ssse3_with::<HIGH_ALL, true>(haystack, from),
            (_, false) => self.find_ssse3_with::<HIGH_TABLE, false>(haystack, from),
            (_, true) => self.find_ssse3_with::<HIGH_TABLE, true>(haystack, from),
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "ssse3")]
    #[inline]
    fn find_ssse3_with<const HIGH: u8, const NEGATE: bool>(
        &self,
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;
        const LANES: usize = 16;
        let tables = Nibble128::new(self);
        let zero = _mm_setzero_si128();
        let chunk_mask = |c: &[u8; LANES]| {
            let selected = tables.select::<HIGH>(load128(c));
            // `cmpeq` marks the *non*-members, so the movemask is inverted to
            // get the members; the re-mask keeps the 16 lanes that exist.
            let misses = _mm_movemask_epi8(_mm_cmpeq_epi8(selected, zero)) as u32;
            if NEGATE { misses } else { !misses & 0xFFFF }
        };
        let (chunks, tail) = haystack[from..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let mask = chunk_mask(c);
            if mask != 0 {
                return Some(from + n * LANES + mask.trailing_zeros() as usize);
            }
        }
        let done = from + chunks.len() * LANES;
        self.find_overlapping_tail(haystack, done, tail.len(), NEGATE, chunk_mask)
    }

    /// Classify the last `tail` bytes, which start at `done`, with one 16-byte
    /// vector that ends where the haystack ends. The lanes of that vector before
    /// `done` were already scanned, so the shift drops them. A haystack shorter
    /// than one vector has no such load and walks the tail byte by byte.
    #[cfg(target_arch = "x86_64")]
    #[inline]
    fn find_overlapping_tail(
        &self,
        haystack: &[u8],
        done: usize,
        tail: usize,
        negate: bool,
        chunk_mask: impl Fn(&[u8; 16]) -> u32,
    ) -> Option<usize> {
        if tail == 0 {
            return None;
        }
        match haystack.last_chunk::<16>() {
            Some(last) => {
                let mask = chunk_mask(last) >> (16 - tail);
                (mask != 0).then(|| done + mask.trailing_zeros() as usize)
            }
            None => self.find_scalar_range(haystack, done, haystack.len(), negate),
        }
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
        // A class of one or two ranges, counting `include_high` as one, has its
        // walk slots, which test each byte in fewer operations.
        if !self.scalar_bitmap {
            let found = match (self.walk[0] != self.walk[1], negate) {
                (false, false) => find_avx2_slots::<false, false>(haystack, from, self.walk),
                (false, true) => find_avx2_slots::<false, true>(haystack, from, self.walk),
                (true, false) => find_avx2_slots::<true, false>(haystack, from, self.walk),
                (true, true) => find_avx2_slots::<true, true>(haystack, from, self.walk),
            };
            return match found {
                Ok(at) => Some(at),
                Err(at) if at >= haystack.len() => None,
                Err(at) => self.find_sse2(haystack, at, negate),
            };
        }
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
        let tail_from = from + chunks.len() * LANES;
        if tail_from >= haystack.len() {
            return None;
        }
        self.find_sse2(haystack, tail_from, negate)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[inline(never)]
    fn find_avx2(&self, haystack: &[u8], from: usize, negate: bool) -> Option<usize> {
        match (self.high_mode, negate) {
            (HIGH_NONE, false) => self.find_avx2_with::<HIGH_NONE, false>(haystack, from),
            (HIGH_NONE, true) => self.find_avx2_with::<HIGH_NONE, true>(haystack, from),
            (HIGH_ALL, false) => self.find_avx2_with::<HIGH_ALL, false>(haystack, from),
            (HIGH_ALL, true) => self.find_avx2_with::<HIGH_ALL, true>(haystack, from),
            (_, false) => self.find_avx2_with::<HIGH_TABLE, false>(haystack, from),
            (_, true) => self.find_avx2_with::<HIGH_TABLE, true>(haystack, from),
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    #[inline]
    fn find_avx2_with<const HIGH: u8, const NEGATE: bool>(
        &self,
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        use core::arch::x86_64::*;
        const LANES: usize = 32;
        let tables = Nibble256::new(self);
        let zero = _mm256_setzero_si256();
        let chunk_mask = |c: &[u8; LANES]| {
            let selected = tables.select::<HIGH>(load256(c));
            // 32 lanes exactly fill the `u32`, so no re-masking is needed here.
            let misses = _mm256_movemask_epi8(_mm256_cmpeq_epi8(selected, zero)) as u32;
            if NEGATE { misses } else { !misses }
        };
        let (chunks, _) = haystack[from..].as_chunks::<LANES>();
        // The first chunk goes alone, so a near hit pays for one chunk only.
        // Past it, four chunks share one branch.
        let mut start = 0;
        if let Some(first) = chunks.first() {
            let mask = chunk_mask(first);
            if mask != 0 {
                return Some(from + mask.trailing_zeros() as usize);
            }
            start = LANES;
            let (blocks, _) = haystack[from + LANES..].as_chunks::<{ 4 * LANES }>();
            match find_avx2_blocks::<HIGH, NEGATE>(blocks, tables) {
                Ok(at) => return Some(from + LANES + at),
                Err(clean) => start += clean,
            }
        }
        let (chunks, _) = haystack[from + start..].as_chunks::<LANES>();
        for (n, c) in chunks.iter().enumerate() {
            let mask = chunk_mask(c);
            if mask != 0 {
                return Some(from + start + n * LANES + mask.trailing_zeros() as usize);
            }
        }
        // Tail (< 32 bytes): a 128-bit pass then scalar. AVX2 implies SSSE3, so
        // the tail uses the same classifier the main loop just used.
        let tail_from = from + start + chunks.len() * LANES;
        if tail_from >= haystack.len() {
            return None;
        }
        self.find_ssse3_with::<HIGH, NEGATE>(haystack, tail_from)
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

    use super::super::rng::Rng;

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
    #[expect(
        clippy::type_complexity,
        reason = "the test matrix records optional match spans and their capture or callback data explicitly"
    )]
    fn small_pair_classes_find_a_lone_pair_at_every_offset() {
        // The pairs with a NUL second byte must not be completed by the
        // padding of a short haystack. The single-byte sets list their
        // lowest byte, the one placed, in each position.
        let classes: [(&[(u8, u8)], &[(u8, u8)]); 12] = [
            (&[(b'\n', b'\n'), (b' ', b' ')], &[(b' ', b' ')]),
            (&[(b'a', b'c')], &[(b'x', b'x'), (0xC0, 0xFF)]),
            (&[(b'z', b'a'), (b'q', b'q')], &[(b'0', b'9'), (b'!', b'!')]),
            (&[(b'q', b'q'), (0x80, 0xBF)], &[(b'!', b'!')]),
            (&[(b'a', b'f')], &[(b'0', b'9')]),
            (
                &[(b'&', b'&'), (b'?', b'?'), (b'a', b'c')],
                &[(b'0', b'9'), (b'x', b'z'), (b'!', b'!')],
            ),
            (&[(b'a', b'c'), (b'q', b'q')], &[(0, 0), (b'!', b'!')]),
            (&[(b'/', b'/')], &[(0xC3, 0xC3)]),
            (
                &[(b'\\', b'\\'), (b'/', b'/')],
                &[(b's', b's'), (b'D', b'D')],
            ),
            (
                &[(b'z', b'z'), (b'/', b'/'), (b'\\', b'\\')],
                &[(b'x', b'x'), (b'D', b'D'), (b's', b's')],
            ),
            (&[(b'?', b'?'), (b'&', b'&'), (0xFE, 0xFE)], &[(b't', b't')]),
            (&[(b'q', b'q')], &[(b'!', b'!'), (0, 0)]),
        ];
        for (first_ranges, second_ranges) in classes {
            let first = RangeScanner::new(first_ranges, false);
            let second = RangeScanner::new(second_ranges, false);
            let lead = pick_member(first_ranges, false).unwrap_or(b'q');
            let follow = pick_member(second_ranges, false).unwrap_or(b'!');
            // Lengths on both sides of one block and of the padded copy.
            for len in [100, 34, 33, 32, 17, 6, 5, 2] {
                for at in 0..len {
                    let mut hay = vec![b'.'; len];
                    hay[at] = lead;
                    if at + 1 < hay.len() {
                        hay[at + 1] = follow;
                    }
                    for from in [0, at.saturating_sub(1), at, at + 1] {
                        assert_eq!(
                            first.find_pair(&second, &hay, from),
                            semantic_find_pair(first_ranges, second_ranges, &hay, from),
                            "first={first_ranges:?} second={second_ranges:?} len={len} at={at} \
                             from={from}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn pair_scan_agrees_with_the_semantic_oracle() {
        let mut rng = Rng(0x13198A2E03707344);
        for _ in 0..200 {
            // Several ranges reach the table classifier, and a range that
            // crosses 0x7F gives it high ranges to test beside the tables.
            // A third of the classes are single bytes, for the compare scan.
            let ranges = |rng: &mut Rng| -> Vec<(u8, u8)> {
                let singles = rng.next().is_multiple_of(3);
                (0..=(rng.next() % 3))
                    .map(|_| {
                        let (a, b) = (rng.byte(), rng.byte());
                        if singles {
                            (a, a)
                        } else {
                            (a.min(b), a.max(b))
                        }
                    })
                    .collect()
            };
            let first_ranges = ranges(&mut rng);
            let second_ranges = ranges(&mut rng);
            let hay: Vec<u8> = (0..(rng.next() % 200) as usize)
                .map(|_| rng.byte())
                .collect();
            let first = RangeScanner::new(&first_ranges, false);
            let second = RangeScanner::new(&second_ranges, false);
            for &from in &[0, 1, 17, 33, hay.len()] {
                let expected = semantic_find_pair(&first_ranges, &second_ranges, &hay, from);
                assert_eq!(
                    first.find_pair(&second, &hay, from),
                    expected,
                    "first={first_ranges:?} second={second_ranges:?} from={from}"
                );
                assert_eq!(
                    first.find_pair_sparse(&second, &hay, from, |hay, at| first.find(hay, at)),
                    expected,
                    "sparse first={first_ranges:?} second={second_ranges:?} from={from}"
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
            // A quarter fit no vector load, where the scan gathers overlapping
            // halves into one block.
            let len = if rng.next().is_multiple_of(4) {
                (rng.next() % 16) as usize
            } else {
                (rng.next() % 200) as usize
            };
            let hay: Vec<u8> = (0..len).map(|_| rng.byte()).collect();

            for &from in &[0usize, 1, 3, 17, 33] {
                if from >= hay.len() {
                    continue;
                }

                for negate in [false, true] {
                    let want = semantic_find(&ranges, include_high, &hay, from, negate);
                    for &backend in &super::super::backend::test_backends() {
                        // Both classifiers, since `new` commits to one and the
                        // other is then unreachable for this class.
                        for nibble in [false, true] {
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
    fn every_path_finds_a_lone_hit_at_every_offset_of_a_long_haystack() {
        let classes: [&[(u8, u8)]; 3] = [
            &[(b'&', b'&'), (b'/', b'/'), (b':', b':'), (b'\\', b'\\')],
            &[(b'/', b'/'), (b':', b':')],
            &[(b'&', b'/')],
        ];
        for ranges in classes {
            for include_high in [false, true] {
                let mut s = RangeScanner::new(ranges, include_high);
                for (filler, hit) in [(b'a', b'/'), (0xe9, b'/'), (b'a', 0xe9), (b'/', b'a')] {
                    for at in (0..600).step_by(5) {
                        let mut hay = vec![filler; 600];
                        hay[at] = hit;
                        for from in [0, 3] {
                            for negate in [false, true] {
                                let want = semantic_find(ranges, include_high, &hay, from, negate);
                                for &backend in &super::super::backend::test_backends() {
                                    for nibble in [false, true] {
                                        s.force(backend, nibble);
                                        let got = if negate {
                                            s.find_complement(&hay, from)
                                        } else {
                                            s.find(&hay, from)
                                        };
                                        assert_eq!(
                                            got, want,
                                            "backend {backend:?} nibble={nibble} negate={negate} \
                                             ranges={ranges:?} high={include_high} at={at} from={from}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_path_finds_a_lone_hit_from_every_offset_of_a_short_haystack() {
        let classes: [&[(u8, u8)]; 3] = [
            &[(b'a', b'z')],
            &[(b'0', b'9'), (b'_', b'_')],
            &[(b'A', b'F'), (b'x', b'x'), (b'#', b'#')],
        ];
        for ranges in classes {
            for include_high in [false, true] {
                let mut s = RangeScanner::new(ranges, include_high);
                for len in 1..=40 {
                    for at in 0..len {
                        let mut hay = vec![b'-'; len];
                        hay[at] = ranges[0].0;
                        for from in 0..len {
                            for negate in [false, true] {
                                let want = semantic_find(ranges, include_high, &hay, from, negate);
                                for &backend in &super::super::backend::test_backends() {
                                    for nibble in [false, true] {
                                        s.force(backend, nibble);
                                        let got = if negate {
                                            s.find_complement(&hay, from)
                                        } else {
                                            s.find(&hay, from)
                                        };
                                        assert_eq!(
                                            got, want,
                                            "backend {backend:?} nibble={nibble} negate={negate} \
                                             ranges={ranges:?} high={include_high} len={len} at={at} from={from}"
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn one_byte_classes_find_and_skip_like_the_semantic_oracle() {
        for (byte, include_high) in [(b'{', false), (0xe9, false), (b'{', true)] {
            let ranges = [(byte, byte)];
            let s = RangeScanner::new(&ranges, include_high);
            for (filler, hit) in [(b'a', byte), (byte, b'a'), (0xe9, b'{')] {
                for len in [0, 15, 16, 40, 600] {
                    for at in (0..len).step_by(7) {
                        let mut hay = vec![filler; len];
                        hay[at] = hit;
                        for from in [0, 3, len] {
                            assert_eq!(
                                s.find(&hay, from),
                                semantic_find(&ranges, include_high, &hay, from, false),
                                "byte={byte} high={include_high} len={len} at={at} from={from}"
                            );
                            assert_eq!(
                                s.find_complement(&hay, from),
                                semantic_find(&ranges, include_high, &hay, from, true),
                                "byte={byte} high={include_high} len={len} at={at} from={from}"
                            );
                        }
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
                for &min in &[0usize, 1, 8, 12, 16, 31, 32, 33, 47, 64, 65] {
                    let want = semantic_find_run(&ranges, include_high, &hay, from, min);
                    for &backend in &super::super::backend::test_backends() {
                        for nibble in [false, true] {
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

    #[test]
    fn every_path_counts_qualified_runs_like_the_semantic_oracle() {
        let word = [(b'0', b'9'), (b'A', b'Z'), (b'_', b'_'), (b'a', b'z')];
        let first = [(b'a', b'f')];
        let rest = [(b'0', b'9'), (b'a', b'f')];
        let alphabet = b"a0f9_gZ- \x80";
        let mut rng = Rng(0x1319_8A2E_0370_7344);
        let mut scanners =
            [&word[..], &first, &rest].map(|ranges| RangeScanner::new(ranges, false));
        for _ in 0..400 {
            let len = (rng.next() % 300) as usize;
            let gap = 1 + rng.next() % 90;
            let hay: Vec<u8> = (0..len)
                .map(|_| {
                    if rng.next().is_multiple_of(gap) {
                        b' '
                    } else {
                        alphabet[(rng.next() % 8) as usize]
                    }
                })
                .collect();
            let mut want = 0;
            for run in hay.split(|&b| !semantic_member(&word, false, b)) {
                if let Some((&head, tail)) = run.split_first() {
                    want += usize::from(
                        semantic_member(&first, false, head)
                            && tail.iter().all(|&b| semantic_member(&rest, false, b)),
                    );
                }
            }
            for &backend in &super::super::backend::test_backends() {
                for nibble in [false, true] {
                    scanners.iter_mut().for_each(|s| s.force(backend, nibble));
                    let [w, f, r] = &scanners;
                    assert_eq!(
                        w.count_qualified_runs(f, r, &hay),
                        want,
                        "backend {backend:?} nibble={nibble} hay={hay:?}"
                    );
                    assert_eq!(
                        w.count_qualified_runs(r, r, &hay),
                        w.count_qualified_runs(&r.clone(), r, &hay),
                        "shared scanner backend {backend:?} nibble={nibble}"
                    );
                }
            }
        }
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

    #[test]
    fn find_pair_single_byte_second_fast_path_matches_oracle() {
        let first = RangeScanner::new(
            &[
                (b'+', b'+'),
                (b'-', b'.'),
                (b'0', b'9'),
                (b'A', b'Z'),
                (b'_', b'_'),
                (b'a', b'z'),
            ],
            true,
        );
        let second = RangeScanner::new(&[(b'@', b'@')], false);
        let haystacks: &[&[u8]] = &[
            b"",
            b"@",
            b"a@",
            b" @@@!@user@host",
            "prefix @ \u{00E9}@tail".as_bytes(),
            br"([\p{L}0-9\.\-\_\+]+@([\p{L}0-9\-\_]+(\.)?)+(com|net|[a-z]{2})?)",
        ];
        for &hay in haystacks {
            for from in 0..=hay.len() {
                let expected = (from..hay.len().saturating_sub(1))
                    .find(|&i| first.member(hay[i]) && hay[i + 1] == b'@');
                assert_eq!(
                    first.find_pair(&second, hay, from),
                    expected,
                    "hay={hay:?} from={from}"
                );
            }
        }
    }
}
