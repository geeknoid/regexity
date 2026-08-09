//! Scanning the runs of one byte class.

#[cfg(target_arch = "x86_64")]
use super::backend::{Backend, chunk, load128, load256, select_backend};

/// Runs shorter than this end before a vector would pay for itself.
const SCALAR_PREFIX: usize = 16;

/// Length of the leading run whose bytes belong to the ASCII mask.
#[inline]
pub(crate) fn ascii_mask_prefix_len(bytes: &[u8], mask: u128) -> usize {
    #[cfg(target_arch = "x86_64")]
    if bytes.len() >= 16 && select_backend() == Backend::Avx2 {
        // SAFETY: the selected backend checks AVX2 support.
        return unsafe { ascii_mask_prefix_len_avx2(bytes, mask) };
    }
    bytes
        .iter()
        .position(|&byte| !byte.is_ascii() || mask >> byte & 1 == 0)
        .unwrap_or(bytes.len())
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn ascii_mask_prefix_len_avx2(bytes: &[u8], mask: u128) -> usize {
    use core::arch::x86_64::*;

    // Four ASCII bits select a mask byte. Three select its membership bit.
    let table = _mm256_broadcastsi128_si256(load128(&mask.to_le_bytes()));
    let bits = _mm256_set1_epi64x(i64::from_le_bytes([1, 2, 4, 8, 16, 32, 64, 128]));
    let group_mask = _mm256_set1_epi8(15);
    let bit_mask = _mm256_set1_epi8(7);
    let mut chunks = bytes.chunks_exact(32);
    let mut at = 0;
    for chunk in &mut chunks {
        let input = load256(chunk.try_into().expect("a 32-byte chunk"));
        let groups = _mm256_and_si256(_mm256_srli_epi16::<3>(input), group_mask);
        let selected = _mm256_shuffle_epi8(table, groups);
        let selected_bits = _mm256_shuffle_epi8(bits, _mm256_and_si256(input, bit_mask));
        let absent = _mm256_cmpeq_epi8(
            _mm256_and_si256(selected, selected_bits),
            _mm256_setzero_si256(),
        );
        let misses = (_mm256_movemask_epi8(absent) | _mm256_movemask_epi8(input)).cast_unsigned();
        if misses != 0 {
            return at + misses.trailing_zeros() as usize;
        }
        at += 32;
    }
    let remaining = bytes.len() - at;
    let misses16 = |chunk: &[u8]| {
        let input = load128(chunk.try_into().expect("a 16-byte chunk"));
        let groups = _mm_and_si128(
            _mm_srli_epi16::<3>(input),
            _mm256_castsi256_si128(group_mask),
        );
        let selected = _mm_shuffle_epi8(_mm256_castsi256_si128(table), groups);
        let selected_bits = _mm_shuffle_epi8(
            _mm256_castsi256_si128(bits),
            _mm_and_si128(input, _mm256_castsi256_si128(bit_mask)),
        );
        let absent = _mm_cmpeq_epi8(_mm_and_si128(selected, selected_bits), _mm_setzero_si128());
        (_mm_movemask_epi8(absent) | _mm_movemask_epi8(input)).cast_unsigned()
    };
    if remaining > 16 {
        let misses = misses16(&bytes[at..at + 16]);
        if misses != 0 {
            return at + misses.trailing_zeros() as usize;
        }
    }
    if remaining != 0 {
        // The overlap contains only bytes that the preceding vectors accepted.
        let start = bytes.len() - 16;
        let misses = misses16(&bytes[start..]);
        if misses != 0 {
            return start + misses.trailing_zeros() as usize;
        }
    }
    bytes.len()
}

/// Count non-overlapping leftmost-first ASCII two-byte matches in
/// `start..limit` whose first byte belongs to `first_mask` and second byte
/// belongs to `second_mask`, returning `(count, next_at)`.
///
/// Callers must ensure `limit < bytes.len()` whenever `start < limit`.
#[inline]
pub(crate) fn ascii_edge_pair_count(
    bytes: &[u8],
    start: usize,
    limit: usize,
    first_mask: u128,
    second_mask: u128,
) -> (usize, usize) {
    #[cfg(target_arch = "x86_64")]
    if limit.saturating_sub(start) >= 32 && limit < bytes.len() && select_backend() == Backend::Avx2
    {
        // SAFETY: the selected backend checks AVX2 support and `limit < bytes.len()`.
        return unsafe { ascii_edge_pair_count_avx2(bytes, start, limit, first_mask, second_mask) };
    }
    (0, start)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn ascii_edge_pair_count_avx2(
    bytes: &[u8],
    start: usize,
    limit: usize,
    first_mask: u128,
    second_mask: u128,
) -> (usize, usize) {
    use core::arch::x86_64::*;

    let bits = _mm256_set1_epi64x(i64::from_le_bytes([1, 2, 4, 8, 16, 32, 64, 128]));
    let group_mask = _mm256_set1_epi8(15);
    let bit_mask = _mm256_set1_epi8(7);
    let zero = _mm256_setzero_si256();
    let first_table = _mm256_broadcastsi128_si256(load128(&first_mask.to_le_bytes()));
    let second_table = _mm256_broadcastsi128_si256(load128(&second_mask.to_le_bytes()));

    let first_count = first_mask.count_ones();
    let first_a = first_mask.trailing_zeros() as u8;
    let first_b = if first_count == 2 {
        (first_mask & !(1u128 << first_a)).trailing_zeros() as u8
    } else {
        first_a
    };
    let fast_first = first_count == 1 || first_count == 2;
    let first_vec_a = _mm256_set1_epi8(first_a.cast_signed());
    let first_vec_b = _mm256_set1_epi8(first_b.cast_signed());

    let mut count = 0usize;
    let mut at = start;
    let mut skip_first = false;
    while at + 32 <= limit {
        let v0 = load256(bytes[at..at + 32].try_into().expect("a 32-byte chunk"));
        let m0 = if fast_first {
            let eq = if first_count == 1 {
                _mm256_cmpeq_epi8(v0, first_vec_a)
            } else {
                _mm256_or_si256(
                    _mm256_cmpeq_epi8(v0, first_vec_a),
                    _mm256_cmpeq_epi8(v0, first_vec_b),
                )
            };
            _mm256_movemask_epi8(eq).cast_unsigned()
        } else {
            let groups = _mm256_and_si256(_mm256_srli_epi16::<3>(v0), group_mask);
            let selected = _mm256_shuffle_epi8(first_table, groups);
            let selected_bits = _mm256_shuffle_epi8(bits, _mm256_and_si256(v0, bit_mask));
            let absent = _mm256_cmpeq_epi8(_mm256_and_si256(selected, selected_bits), zero);
            !(_mm256_movemask_epi8(absent) | _mm256_movemask_epi8(v0)).cast_unsigned()
        };
        if m0 == 0 {
            skip_first = false;
            at += 32;
            continue;
        }
        let v1 = load256(bytes[at + 1..at + 33].try_into().expect("a 32-byte chunk"));
        let groups1 = _mm256_and_si256(_mm256_srli_epi16::<3>(v1), group_mask);
        let selected1 = _mm256_shuffle_epi8(second_table, groups1);
        let selected_bits1 = _mm256_shuffle_epi8(bits, _mm256_and_si256(v1, bit_mask));
        let absent1 = _mm256_cmpeq_epi8(_mm256_and_si256(selected1, selected_bits1), zero);
        let m1 = !(_mm256_movemask_epi8(absent1) | _mm256_movemask_epi8(v1)).cast_unsigned();
        let mut hits = m0 & m1;
        if skip_first {
            hits &= !1u32;
        }
        if hits == 0 {
            skip_first = false;
        } else if (hits & (hits >> 1)) == 0 {
            count += hits.count_ones() as usize;
            skip_first = (hits >> 31) != 0;
        } else {
            let mut remaining = hits;
            let mut last_was_31 = false;
            while remaining != 0 {
                let bit = remaining.trailing_zeros();
                count += 1;
                if bit == 31 {
                    last_was_31 = true;
                    break;
                }
                remaining &= !(3u32 << bit);
            }
            skip_first = last_was_31;
        }
        at += 32;
    }
    (count, at + usize::from(skip_first))
}

/// Nibble lookup tables: byte `b` belongs when `lo[b & 15] & hi[b >> 4]` is
/// not zero.
#[derive(Clone, Copy, Debug)]
struct Nibbles {
    lo: [u8; 16],
    hi: [u8; 16],
}

impl Nibbles {
    const EMPTY: Self = Self {
        lo: [0; 16],
        hi: [0; 16],
    };

    /// The tables for the members whose high nibble is in `from..to`, where
    /// bit `l` of `rows[h]` stands for byte `h * 16 + l`. Each distinct row
    /// takes one of the eight bits, so more than eight distinct rows do not
    /// fit.
    const fn new(rows: &[u16; 16], from: usize, to: usize) -> Option<Self> {
        let mut patterns = [0u16; 8];
        let mut distinct = 0;
        let mut tables = Self::EMPTY;
        let mut high = from;
        while high < to {
            let row = rows[high];
            if row != 0 {
                let mut bit = 0;
                while bit < distinct && patterns[bit] != row {
                    bit += 1;
                }
                if bit == distinct {
                    if distinct == patterns.len() {
                        return None;
                    }
                    patterns[distinct] = row;
                    distinct += 1;
                }
                tables.hi[high] = 1 << bit;
                let mut low = 0;
                while low < 16 {
                    if (row >> low) & 1 != 0 {
                        tables.lo[low] |= 1 << bit;
                    }
                    low += 1;
                }
            }
            high += 1;
        }
        Some(tables)
    }
}

/// At most three bytes, which `memchr` finds faster than a nibble lookup.
#[derive(Clone, Copy, Debug)]
pub(super) struct Few {
    /// How many of `bytes` are in use, or [`Few::MANY`].
    len: u8,
    bytes: [u8; 3],
}

impl Few {
    const MANY: u8 = u8::MAX;

    /// Whether more than three bytes qualified.
    pub(super) const fn is_many(self) -> bool {
        self.len == Self::MANY
    }

    /// The bytes, repeating the first in the unused slots, unless none or
    /// more than three qualified.
    #[cfg(target_arch = "x86_64")]
    pub(super) const fn filled(self) -> Option<[u8; 3]> {
        let [first, second, third] = self.bytes;
        match self.len {
            1 => Some([first; 3]),
            2 => Some([first, second, first]),
            3 => Some([first, second, third]),
            _ => None,
        }
    }

    /// The bytes whose membership is `member`.
    pub(super) const fn new(members: &[bool; 256], member: bool) -> Self {
        let mut bytes = [0; 3];
        let mut len = 0;
        let mut byte = 0;
        while byte < 256 {
            if members[byte] == member {
                if len == bytes.len() {
                    return Self {
                        len: Self::MANY,
                        bytes,
                    };
                }
                bytes[len] = byte as u8;
                len += 1;
            }
            byte += 1;
        }
        Self {
            len: len as u8,
            bytes,
        }
    }

    /// The first index from `at` whose byte is one of these, or the length of
    /// `bytes`.
    #[inline]
    pub(super) fn find(self, bytes: &[u8], at: usize) -> usize {
        let haystack = &bytes[at..];
        let [first, second, third] = self.bytes;
        at + match self.len {
            0 => haystack.len(),
            1 => super::memchr_or_len(first, haystack),
            2 => super::memchr2_or_len(first, second, haystack),
            _ => super::memchr3_or_len(first, second, third, haystack),
        }
    }
}

/// A compile-time set of bytes that a vector backend tests 32 bytes at a time
/// with nibble lookups.
#[doc(hidden)]
#[derive(Debug)]
pub struct ByteClass {
    members: [bool; 256],
    /// The members below `0x80`, bit `b` for byte `b`.
    ascii: u128,
    /// The tables for every member, or for those below `0x80` when `split`.
    low: Nibbles,
    /// The tables for the members at or above `0x80` when `split`.
    high: Nibbles,
    /// Whether the members take more distinct rows than one pair of tables
    /// holds.
    split: bool,
    few_members: Few,
    few_outside: Few,
    /// Single contiguous byte range `lo..=hi` (with `hi - lo < 255`) when the
    /// class is exactly that range, enabling a 2-instruction AVX2 range test.
    range: Option<(u8, u8)>,
    /// When the ASCII members form a contiguous range `lo..=hi` optionally
    /// minus one hole `exclude` (`0xFF` when none) and plus up to two extra
    /// ASCII bytes `extra1`, `extra2` (`== lo` when unused), enables an inline
    /// SSE2 short-prefix scan. `high_mode`: `0` = no high bytes (`upper == 0`),
    /// `1` = all high bytes (`upper == u128::MAX`), `2` = partial high bytes.
    ascii_range_plus: Option<(u8, u8, u8, u8, u8, u8)>,
}

/// Match a non-empty ASCII bitmask `bits` (bits 0..128) against a single
/// contiguous range `lo..=hi` optionally minus one hole `exclude` (`0xFF` if
/// none).
const fn ascii_single_range_or_hole(bits: u128) -> Option<(u8, u8, u8)> {
    let count = bits.count_ones();
    if count == 0 || count >= 128 {
        return None;
    }
    let lo = bits.trailing_zeros();
    let hi = bits.ilog2();
    let span = hi - lo + 1;
    if count == span {
        Some((lo as u8, hi as u8, 0xFF))
    } else if count + 1 == span && span >= 3 {
        let full = if span == 128 {
            u128::MAX
        } else {
            ((1u128 << span) - 1) << lo
        };
        let hole = (full & !bits).trailing_zeros() as u8;
        Some((lo as u8, hi as u8, hole))
    } else {
        None
    }
}

/// Detect whether `ascii` is a contiguous range (optionally minus one hole)
/// plus up to two extra ASCII bytes, returning `(lo, hi, extra1, extra2,
/// exclude, high_mode)`.
const fn detect_ascii_range_plus(ascii: u128, upper: u128) -> Option<(u8, u8, u8, u8, u8, u8)> {
    let count = ascii.count_ones();
    if count == 0 || count >= 128 {
        return None;
    }
    let high_mode = if upper == 0 {
        0
    } else if upper == u128::MAX {
        1
    } else {
        2
    };
    if let Some((lo, hi, exclude)) = ascii_single_range_or_hole(ascii) {
        return Some((lo, hi, lo, lo, exclude, high_mode));
    }
    let lo = ascii.trailing_zeros();
    let hi = ascii.ilog2();
    let rem_lo = ascii & !(1u128 << lo);
    if let Some((r_lo, r_hi, exclude)) = ascii_single_range_or_hole(rem_lo) {
        return Some((r_lo, r_hi, lo as u8, r_lo, exclude, high_mode));
    }
    let rem_hi = ascii & !(1u128 << hi);
    if let Some((r_lo, r_hi, exclude)) = ascii_single_range_or_hole(rem_hi) {
        return Some((r_lo, r_hi, hi as u8, r_lo, exclude, high_mode));
    }
    let rem_both = rem_lo & !(1u128 << hi);
    if let Some((r_lo, r_hi, exclude)) = ascii_single_range_or_hole(rem_both) {
        return Some((r_lo, r_hi, lo as u8, hi as u8, exclude, high_mode));
    }
    if rem_lo != 0 {
        let lo2 = rem_lo.trailing_zeros();
        let rem_lo2 = rem_lo & !(1u128 << lo2);
        if let Some((r_lo, r_hi, exclude)) = ascii_single_range_or_hole(rem_lo2) {
            return Some((r_lo, r_hi, lo as u8, lo2 as u8, exclude, high_mode));
        }
    }
    if rem_hi != 0 {
        let hi2 = rem_hi.ilog2();
        let rem_hi2 = rem_hi & !(1u128 << hi2);
        if let Some((r_lo, r_hi, exclude)) = ascii_single_range_or_hole(rem_hi2) {
            return Some((r_lo, r_hi, hi as u8, hi2 as u8, exclude, high_mode));
        }
    }
    None
}

impl ByteClass {
    /// Build the set whose members are the bytes `b` with bit `b` of `ascii`
    /// and the bytes `0x80 + b` with bit `b` of `upper`.
    #[must_use]
    pub const fn new(ascii: u128, upper: u128) -> Self {
        let mut members = [false; 256];
        let mut rows = [0u16; 16];
        let mut byte = 0;
        let mut first_member = 256usize;
        let mut last_member = 0usize;
        let mut member_count = 0usize;
        while byte < 256 {
            let member = if byte < 128 {
                (ascii >> byte) & 1 != 0
            } else {
                (upper >> (byte - 128)) & 1 != 0
            };
            members[byte] = member;
            if member {
                rows[byte >> 4] |= 1 << (byte & 15);
                if first_member == 256 {
                    first_member = byte;
                }
                last_member = byte;
                member_count += 1;
            }
            byte += 1;
        }
        let range = if member_count > 0
            && member_count < 256
            && member_count == last_member - first_member + 1
        {
            Some((first_member as u8, last_member as u8))
        } else {
            None
        };
        let ascii_range_plus = detect_ascii_range_plus(ascii, upper);
        let (low, high, split) = match Nibbles::new(&rows, 0, 16) {
            Some(all) => (all, Nibbles::EMPTY, false),
            None => match (Nibbles::new(&rows, 0, 8), Nibbles::new(&rows, 8, 16)) {
                (Some(low), Some(high)) => (low, high, true),
                _ => panic!("eight rows always fit"),
            },
        };
        Self {
            members,
            ascii,
            low,
            high,
            split,
            few_members: Few::new(&members, true),
            few_outside: Few::new(&members, false),
            range,
            ascii_range_plus,
        }
    }

    /// The members below `0x80`, bit `b` for byte `b`.
    #[inline]
    #[must_use]
    pub const fn ascii(&self) -> u128 {
        self.ascii
    }

    /// Whether `byte` is a member.
    #[inline]
    #[must_use]
    pub const fn contains(&self, byte: u8) -> bool {
        self.members[byte as usize]
    }

    /// The low and high nibble tables of a class without members at or above
    /// `0x80`.
    #[cfg(target_arch = "x86_64")]
    pub(super) const fn nibbles(&self) -> (&[u8; 16], &[u8; 16]) {
        (&self.low.lo, &self.low.hi)
    }

    /// The first index from `from` up to `end` whose byte is not a member, or
    /// `end` when every byte between them is.
    ///
    /// # Panics
    ///
    /// Panics if `from > end` or `end > bytes.len()`.
    #[inline]
    #[must_use]
    pub fn run_end(&self, bytes: &[u8], from: usize, end: usize) -> usize {
        let bytes = &bytes[..end];
        let short = end.min(from.saturating_add(SCALAR_PREFIX));
        let mut at = from;
        while at < short {
            if !self.contains(bytes[at]) {
                return at;
            }
            at += 1;
        }
        if at < end {
            return self.scan::<false>(bytes, at);
        }
        at
    }

    /// The first index at or after `from` whose byte is a member, or `None`
    /// when no later byte is.
    #[expect(
        clippy::inline_always,
        reason = "inlining lets static ByteClass callers constant-fold few_members and ascii_range_plus"
    )]
    #[inline(always)]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        if self.few_members.len != Few::MANY {
            if from >= bytes.len() {
                return None;
            }
            let at = self.few_members.find(bytes, from);
            return (at < bytes.len()).then_some(at);
        }
        #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
        if let Some((lo, hi, extra1, extra2, exclude, high_mode)) = self.ascii_range_plus
            && bytes.len() >= 16
        {
            let short = bytes.len().min(from.saturating_add(4));
            let mut at = from;
            while at < short {
                if self.contains(bytes[at]) {
                    return Some(at);
                }
                at += 1;
            }
            if at < bytes.len() {
                return self.find_range_plus_sse2_short(
                    bytes, at, lo, hi, extra1, extra2, exclude, high_mode,
                );
            }
            return None;
        }
        let short = bytes.len().min(from.saturating_add(SCALAR_PREFIX));
        let mut at = from;
        while at < short {
            if self.contains(bytes[at]) {
                return Some(at);
            }
            at += 1;
        }
        if at < bytes.len() {
            let at = self.scan::<true>(bytes, at);
            return (at < bytes.len()).then_some(at);
        }
        None
    }

    /// Inline SSE2 scan for an ASCII range (optionally minus one hole and plus
    /// up to two extra ASCII bytes) over the first 128 bytes from `at`,
    /// handling `high_mode == 1` (`upper == u128::MAX`) directly via sign bits
    /// and delegating partial high bytes or longer tails to `scan`.
    #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
    #[inline(always)]
    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "baseline SSE2 intrinsics share the same cfg(target_feature = \"sse2\") proof"
    )]
    #[expect(
        clippy::too_many_arguments,
        reason = "unpacked const ByteClass descriptor fields fold away when inlined"
    )]
    fn find_range_plus_sse2_short(
        &self,
        bytes: &[u8],
        mut at: usize,
        lo: u8,
        hi: u8,
        extra1: u8,
        extra2: u8,
        exclude: u8,
        high_mode: u8,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        // SAFETY: `cfg(target_feature = "sse2")` guarantees SSE2 availability.
        unsafe {
            let offset = _mm_set1_epi8(lo.wrapping_add(128).cast_signed());
            let thresh = _mm_set1_epi8((hi - lo).wrapping_sub(128).cast_signed());
            let extra1_vec = _mm_set1_epi8(extra1.cast_signed());
            let extra2_vec = _mm_set1_epi8(extra2.cast_signed());
            let excl_vec = _mm_set1_epi8(exclude.cast_signed());
            let len = bytes.len();
            let end = len.min(at.saturating_add(128));
            while at + 16 <= end {
                let chunk: &[u8; 16] = bytes[at..at + 16].try_into().expect("16 bytes");
                let v = load128(chunk);
                let out = _mm_cmpgt_epi8(_mm_sub_epi8(v, offset), thresh);
                let mut hits = (!_mm_movemask_epi8(out)) & 0xFFFF;
                if exclude != 0xFF {
                    hits &= !_mm_movemask_epi8(_mm_cmpeq_epi8(v, excl_vec));
                }
                if extra1 != lo {
                    hits |= _mm_movemask_epi8(_mm_cmpeq_epi8(v, extra1_vec));
                }
                if extra2 != lo {
                    hits |= _mm_movemask_epi8(_mm_cmpeq_epi8(v, extra2_vec));
                }
                if high_mode == 1 {
                    hits |= _mm_movemask_epi8(v) & 0xFFFF;
                    if hits != 0 {
                        return Some(at + hits.trailing_zeros() as usize);
                    }
                } else if high_mode == 2 {
                    let non_ascii = _mm_movemask_epi8(v) & 0xFFFF;
                    if non_ascii != 0 {
                        if hits != 0 && hits.trailing_zeros() < non_ascii.trailing_zeros() {
                            return Some(at + hits.trailing_zeros() as usize);
                        }
                        let hit =
                            self.scan::<true>(bytes, at + non_ascii.trailing_zeros() as usize);
                        return (hit < len).then_some(hit);
                    }
                    if hits != 0 {
                        return Some(at + hits.trailing_zeros() as usize);
                    }
                } else if hits != 0 {
                    return Some(at + hits.trailing_zeros() as usize);
                }
                at += 16;
            }
            if end < len {
                let hit = self.scan::<true>(bytes, at);
                return (hit < len).then_some(hit);
            }
            if at < len {
                let tail_start = len - 16;
                let shift = at - tail_start;
                let chunk: &[u8; 16] = bytes[tail_start..len].try_into().expect("16 bytes");
                let v = load128(chunk);
                let out = _mm_cmpgt_epi8(_mm_sub_epi8(v, offset), thresh);
                let mut hits = (!_mm_movemask_epi8(out)) & 0xFFFF;
                if exclude != 0xFF {
                    hits &= !_mm_movemask_epi8(_mm_cmpeq_epi8(v, excl_vec));
                }
                if extra1 != lo {
                    hits |= _mm_movemask_epi8(_mm_cmpeq_epi8(v, extra1_vec));
                }
                if extra2 != lo {
                    hits |= _mm_movemask_epi8(_mm_cmpeq_epi8(v, extra2_vec));
                }
                if high_mode == 1 {
                    hits |= _mm_movemask_epi8(v) & 0xFFFF;
                    hits >>= shift;
                } else if high_mode == 2 {
                    hits >>= shift;
                    let non_ascii = (_mm_movemask_epi8(v) & 0xFFFF) >> shift;
                    if non_ascii != 0 {
                        if hits != 0 && hits.trailing_zeros() < non_ascii.trailing_zeros() {
                            return Some(at + hits.trailing_zeros() as usize);
                        }
                        let hit =
                            self.scan::<true>(bytes, at + non_ascii.trailing_zeros() as usize);
                        return (hit < len).then_some(hit);
                    }
                } else {
                    hits >>= shift;
                }
                if hits != 0 {
                    return Some(at + hits.trailing_zeros() as usize);
                }
            }
        }
        None
    }

    /// The first member at or after `from`, for a class whose members are
    /// rare enough that the vector scan should start after one byte.
    ///
    /// The byte at `from` is tested alone because a caller often stands on a
    /// member already, and the vector scan costs far more to set up.
    #[expect(
        clippy::inline_always,
        reason = "inlining lets static ByteClass callers constant-fold few_members and ascii_range_plus"
    )]
    #[inline(always)]
    #[must_use]
    pub fn find_far(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let &first = bytes.get(from)?;
        if self.contains(first) {
            return Some(from);
        }
        let next = from + 1;
        if next < bytes.len() {
            if self.few_members.len != Few::MANY {
                let at = self.few_members.find(bytes, next);
                return (at < bytes.len()).then_some(at);
            }
            #[cfg(all(target_arch = "x86_64", target_feature = "sse2"))]
            if let Some((lo, hi, extra1, extra2, exclude, high_mode)) = self.ascii_range_plus
                && bytes.len() >= 16
            {
                return self.find_range_plus_sse2_short(
                    bytes, next, lo, hi, extra1, extra2, exclude, high_mode,
                );
            }
            let at = self.scan::<true>(bytes, next);
            return (at < bytes.len()).then_some(at);
        }
        None
    }

    /// The first member at or after `from` that `accept` takes, or `None`.
    /// After a member `accept` rejects, the search goes on `STEP` bytes later.
    ///
    /// Each member is found as [`Self::find_far`] (`FAR`) or [`Self::find`]
    /// finds it until rejected members come dense. Then one vector pass tests
    /// `accept` at each member in place, where restarting the scan for every
    /// rejection costs more than the test.
    #[inline]
    pub fn find_where<const FAR: bool, const STEP: usize>(
        &self,
        bytes: &[u8],
        from: usize,
        accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        self.find_sparse::<FAR, STEP, _>(bytes, from, accept, |from, accept| {
            self.find_streamed::<STEP>(bytes, from, accept)
        })
    }

    /// Find an accepted member whose following byte belongs to `next`.
    #[doc(hidden)]
    #[inline]
    pub fn find_adjacent_where(
        &self,
        next: &Self,
        bytes: &[u8],
        from: usize,
        mut accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        fn sparse_cost(few: Few, ascii: u128) -> u32 {
            if few.len == 0 || few.len > 3 {
                return 1024 + ascii.count_ones();
            }
            let mut total = 0u32;
            let mut i = 0usize;
            while i < usize::from(few.len) {
                let b = few.bytes[i];
                total += match b {
                    b' ' | b'e' | b't' | b'a' | b'o' | b'i' | b'n' | b's' | b'r' => 64,
                    b'a'..=b'z' => 24,
                    b'A'..=b'Z' | b'0'..=b'9' => 12,
                    b'.' | b',' | b'\n' | b'-' | b'/' => 6,
                    _ => 2,
                };
                i += 1;
            }
            total
        }
        let last = bytes.len().checked_sub(1)?;
        if from >= last {
            return None;
        }
        if sparse_cost(next.few_members, next.ascii) < sparse_cost(self.few_members, self.ascii) {
            return next.find_sparse::<true, 1, _>(
                &bytes[1..],
                from,
                |at| self.contains(bytes[at]) && accept(at),
                |from, accept| {
                    #[cfg(target_arch = "x86_64")]
                    if bytes.len() - from >= 33 && select_backend() == Backend::Avx2 {
                        // SAFETY: the selected backend checks AVX2 support.
                        return unsafe { self.find_adjacent_avx2(next, bytes, from, accept) };
                    }
                    next.streamed_scalar::<1>(&bytes[1..], from, accept)
                },
            );
        }
        self.find_sparse::<true, 1, _>(
            &bytes[..last],
            from,
            |at| next.contains(bytes[at + 1]) && accept(at),
            |from, accept| {
                #[cfg(target_arch = "x86_64")]
                if bytes.len() - from >= 33 && select_backend() == Backend::Avx2 {
                    // SAFETY: the selected backend checks AVX2 support.
                    return unsafe { self.find_adjacent_avx2(next, bytes, from, accept) };
                }
                self.streamed_scalar::<1>(&bytes[..last], from, accept)
            },
        )
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_adjacent_avx2(
        &self,
        next: &Self,
        bytes: &[u8],
        from: usize,
        accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let [a, b, c] = self
            .few_members
            .bytes
            .map(|byte| _mm256_set1_epi8(byte.cast_signed()));
        let [na, nb, nc] = next
            .few_members
            .bytes
            .map(|byte| _mm256_set1_epi8(byte.cast_signed()));
        let next_hits = |input: __m256i| match next.few_members.len {
            1 => _mm256_cmpeq_epi8(input, na),
            2 => _mm256_or_si256(_mm256_cmpeq_epi8(input, na), _mm256_cmpeq_epi8(input, nb)),
            3 => _mm256_or_si256(
                _mm256_or_si256(_mm256_cmpeq_epi8(input, na), _mm256_cmpeq_epi8(input, nb)),
                _mm256_cmpeq_epi8(input, nc),
            ),
            _ if next.split => next.hits::<true>(input),
            _ => next.hits::<false>(input),
        };
        match self.few_members.len {
            1 => self.find_adjacent_avx2_loop::<true>(
                next,
                bytes,
                from,
                accept,
                |input| _mm256_cmpeq_epi8(input, a),
                next_hits,
            ),
            2 => self.find_adjacent_avx2_loop::<true>(
                next,
                bytes,
                from,
                accept,
                |input| _mm256_or_si256(_mm256_cmpeq_epi8(input, a), _mm256_cmpeq_epi8(input, b)),
                next_hits,
            ),
            3 => self.find_adjacent_avx2_loop::<true>(
                next,
                bytes,
                from,
                accept,
                |input| {
                    _mm256_or_si256(
                        _mm256_or_si256(_mm256_cmpeq_epi8(input, a), _mm256_cmpeq_epi8(input, b)),
                        _mm256_cmpeq_epi8(input, c),
                    )
                },
                next_hits,
            ),
            _ if self.split => self.find_adjacent_avx2_loop::<false>(
                next,
                bytes,
                from,
                accept,
                |input| self.hits::<true>(input),
                next_hits,
            ),
            _ => self.find_adjacent_avx2_loop::<false>(
                next,
                bytes,
                from,
                accept,
                |input| self.hits::<false>(input),
                next_hits,
            ),
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx2")]
    fn find_adjacent_avx2_loop<const FIRST_MASK: bool>(
        &self,
        next: &Self,
        bytes: &[u8],
        mut from: usize,
        mut accept: impl FnMut(usize) -> bool,
        first_hits: impl Fn(core::arch::x86_64::__m256i) -> core::arch::x86_64::__m256i,
        second_hits: impl Fn(core::arch::x86_64::__m256i) -> core::arch::x86_64::__m256i,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let zero = _mm256_setzero_si256();
        let pair = |first: __m256i, second: __m256i| {
            let f = first_hits(first);
            let s = second_hits(second);
            if FIRST_MASK {
                _mm256_and_si256(f, s)
            } else {
                _mm256_andnot_si256(_mm256_cmpeq_epi8(f, zero), s)
            }
        };
        let mask_of =
            |v: __m256i| !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(v, zero))).cast_unsigned();
        while let Some(block) = chunk::<129>(bytes, from) {
            let p0 = pair(
                load256(block[0..32].try_into().expect("32 bytes")),
                load256(block[1..33].try_into().expect("32 bytes")),
            );
            let p1 = pair(
                load256(block[32..64].try_into().expect("32 bytes")),
                load256(block[33..65].try_into().expect("32 bytes")),
            );
            let p2 = pair(
                load256(block[64..96].try_into().expect("32 bytes")),
                load256(block[65..97].try_into().expect("32 bytes")),
            );
            let p3 = pair(
                load256(block[96..128].try_into().expect("32 bytes")),
                load256(block[97..129].try_into().expect("32 bytes")),
            );
            let any = _mm256_or_si256(_mm256_or_si256(p0, p1), _mm256_or_si256(p2, p3));
            if _mm256_testz_si256(any, any) == 0 {
                for (lane_offset, vec) in [(0usize, p0), (32, p1), (64, p2), (96, p3)] {
                    let mut candidates = mask_of(vec);
                    while candidates != 0 {
                        let at = from + lane_offset + candidates.trailing_zeros() as usize;
                        if accept(at) {
                            return Some(at);
                        }
                        candidates &= candidates - 1;
                    }
                }
            }
            from += 128;
        }
        while let Some(block) = chunk::<33>(bytes, from) {
            let first = load256(block[..32].try_into().expect("32 bytes"));
            let second = load256(block[1..].try_into().expect("32 bytes"));
            let mut candidates = mask_of(pair(first, second));
            while candidates != 0 {
                let at = from + candidates.trailing_zeros() as usize;
                if accept(at) {
                    return Some(at);
                }
                candidates &= candidates - 1;
            }
            from += 32;
        }
        while from + 1 < bytes.len() {
            if self.contains(bytes[from]) && next.contains(bytes[from + 1]) && accept(from) {
                return Some(from);
            }
            from += 1;
        }
        None
    }

    /// [`Self::find_where`] with a step of two, for a scan that steps over the
    /// pairs `accept` rejects, given the bytes after a member that may make
    /// `accept` take it.
    ///
    /// `accept` must reject every member followed by a byte that is not in
    /// `next` and, when `HIGH`, is below `0x80`, unless the member itself is
    /// at or above `0x80` and `HIGH`. The dense pass then tests only the
    /// members followed by such a byte, and passes the others in bulk.
    #[inline]
    pub fn find_pairs_where<const FAR: bool, const HIGH: bool>(
        &self,
        bytes: &[u8],
        from: usize,
        next: [u8; 3],
        accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        self.find_sparse::<FAR, 2, _>(bytes, from, accept, |from, accept| {
            #[cfg(target_arch = "x86_64")]
            if bytes.len() >= 32 && select_backend() == Backend::Avx2 {
                // SAFETY: the selected backend checks AVX2 support.
                return unsafe { self.find_pairs_avx2::<HIGH>(bytes, from, next, accept) };
            }
            let _ = next;
            self.streamed_scalar::<2>(bytes, from, accept)
        })
    }

    /// Like [`Self::find_pairs_where`], but the following stop bytes belong to
    /// an ASCII [`ByteClass`] `next` rather than at most three literal bytes.
    #[inline]
    pub fn find_pair_class_where<const FAR: bool, const HIGH: bool>(
        &self,
        next: &Self,
        bytes: &[u8],
        from: usize,
        accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        self.find_sparse::<FAR, 2, _>(bytes, from, accept, |from, accept| {
            #[cfg(target_arch = "x86_64")]
            if bytes.len() >= 33 && select_backend() == Backend::Avx2 {
                // SAFETY: the selected backend checks AVX2 support.
                return unsafe { self.find_pair_class_avx2::<HIGH>(next, bytes, from, accept) };
            }
            let _ = next;
            self.streamed_scalar::<2>(bytes, from, accept)
        })
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The search of [`Self::find_where`] until rejected members come dense,
    /// and then `streamed` from the next index to test.
    #[inline(always)]
    fn find_sparse<const FAR: bool, const STEP: usize, A: FnMut(usize) -> bool>(
        &self,
        bytes: &[u8],
        mut from: usize,
        mut accept: A,
        streamed: impl FnOnce(usize, A) -> Option<usize>,
    ) -> Option<usize> {
        const { assert!(STEP >= 1 && STEP <= 32, "a step stays within one vector") };
        let find = |from| {
            if FAR {
                self.find_far(bytes, from)
            } else {
                self.find(bytes, from)
            }
        };
        let search_from = from;
        let mut at = find(from)?;
        let mut misses = 0usize;
        while !accept(at) {
            misses += 1;
            from = at + STEP;
            if misses >= 2 && misses * 128 > from - search_from {
                return streamed(from, accept);
            }
            at = find(from)?;
        }
        Some(at)
    }

    /// [`Self::find_where`] after its rejections came dense.
    fn find_streamed<const STEP: usize>(
        &self,
        bytes: &[u8],
        from: usize,
        accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        #[cfg(target_arch = "x86_64")]
        if bytes.len() >= 32 && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { self.find_streamed_avx2::<STEP>(bytes, from, accept) };
        }
        self.streamed_scalar::<STEP>(bytes, from, accept)
    }

    /// [`Self::find_streamed`] one byte at a time.
    fn streamed_scalar<const STEP: usize>(
        &self,
        bytes: &[u8],
        mut from: usize,
        mut accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        while from < bytes.len() {
            if !self.contains(bytes[from]) {
                from += 1;
            } else if accept(from) {
                return Some(from);
            } else {
                from += STEP;
            }
        }
        None
    }

    /// The dense pass of [`Self::find_pairs_where`] over at least 32 bytes.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pairs_avx2<const HIGH: bool>(
        &self,
        bytes: &[u8],
        from: usize,
        next: [u8; 3],
        accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let [na, nb, nc] = next.map(|byte| _mm256_set1_epi8((byte).cast_signed()));
        let stops_of = |after: __m256i| {
            _mm256_or_si256(
                _mm256_or_si256(_mm256_cmpeq_epi8(after, na), _mm256_cmpeq_epi8(after, nb)),
                _mm256_cmpeq_epi8(after, nc),
            )
        };
        self.dispatch_paired_avx2::<HIGH>(bytes, from, accept, stops_of)
    }

    /// The dense pass of [`Self::find_pair_class_where`] over at least 33 bytes.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_pair_class_avx2<const HIGH: bool>(
        &self,
        next: &Self,
        bytes: &[u8],
        from: usize,
        accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let zero = _mm256_setzero_si256();
        if let Some((lo, hi)) = next.range {
            let offset = _mm256_set1_epi8(lo.wrapping_add(128).cast_signed());
            let thresh = _mm256_set1_epi8((hi - lo).wrapping_sub(128).cast_signed());
            let stops_of = |after: __m256i| {
                _mm256_cmpeq_epi8(
                    _mm256_cmpgt_epi8(_mm256_sub_epi8(after, offset), thresh),
                    zero,
                )
            };
            self.dispatch_paired_avx2::<HIGH>(bytes, from, accept, stops_of)
        } else {
            let all_ones = _mm256_set1_epi8(-1);
            let stops_of = |after: __m256i| {
                _mm256_andnot_si256(_mm256_cmpeq_epi8(next.hits::<false>(after), zero), all_ones)
            };
            self.dispatch_paired_avx2::<HIGH>(bytes, from, accept, stops_of)
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx2")]
    fn dispatch_paired_avx2<const HIGH: bool>(
        &self,
        bytes: &[u8],
        from: usize,
        accept: impl FnMut(usize) -> bool,
        stops_of: impl Fn(core::arch::x86_64::__m256i) -> core::arch::x86_64::__m256i,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let [a, b, c] = self
            .few_members
            .bytes
            .map(|byte| _mm256_set1_epi8((byte).cast_signed()));
        match self.few_members.len {
            1 => self.paired_avx2::<HIGH>(
                bytes,
                from,
                accept,
                |input| _mm256_cmpeq_epi8(input, a),
                stops_of,
            ),
            2 => self.paired_avx2::<HIGH>(
                bytes,
                from,
                accept,
                |input| _mm256_or_si256(_mm256_cmpeq_epi8(input, a), _mm256_cmpeq_epi8(input, b)),
                stops_of,
            ),
            3 => self.paired_avx2::<HIGH>(
                bytes,
                from,
                accept,
                |input| {
                    _mm256_or_si256(
                        _mm256_or_si256(_mm256_cmpeq_epi8(input, a), _mm256_cmpeq_epi8(input, b)),
                        _mm256_cmpeq_epi8(input, c),
                    )
                },
                stops_of,
            ),
            _ if self.split => self.paired_avx2::<HIGH>(
                bytes,
                from,
                accept,
                |input| self.hits::<true>(input),
                stops_of,
            ),
            _ => self.paired_avx2::<HIGH>(
                bytes,
                from,
                accept,
                |input| self.hits::<false>(input),
                stops_of,
            ),
        }
    }

    /// The loop of [`Self::find_pairs_avx2`] and [`Self::find_pair_class_avx2`],
    /// where `hits` maps 32 bytes to a vector that is not zero exactly at the
    /// members and `stops_of` returns `0xFF`/`0x00` per lane for stopping
    /// following bytes.
    ///
    /// A member is a candidate when `stops_of(after)` is `0xFF`, or when
    /// `HIGH` and either byte is at or above `0x80`. Every other member is a
    /// pair `accept` rejects, so 64 bytes without a candidate pass in one
    /// test. A candidate is tested only if the scan reaches it: the scan
    /// steps over the byte after each member it rejects, so a run of members
    /// before a candidate hides it when the run is odd.
    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx2")]
    fn paired_avx2<const HIGH: bool>(
        &self,
        bytes: &[u8],
        from: usize,
        mut accept: impl FnMut(usize) -> bool,
        hits: impl Fn(core::arch::x86_64::__m256i) -> core::arch::x86_64::__m256i,
        stops_of: impl Fn(core::arch::x86_64::__m256i) -> core::arch::x86_64::__m256i,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        const LANES: usize = 32;
        let zero = _mm256_setzero_si256();
        let candidates = |input: __m256i, after: __m256i| {
            let mut stops = stops_of(after);
            if HIGH {
                let high = _mm256_cmpgt_epi8(zero, _mm256_or_si256(input, after));
                stops = _mm256_or_si256(stops, high);
            }
            _mm256_and_si256(hits(input), stops)
        };
        let lanes = |v: __m256i| {
            u64::from(!(_mm256_movemask_epi8(_mm256_cmpeq_epi8(v, zero))).cast_unsigned())
        };
        // The scan reaches `resume`, and every member from `resume` up to the
        // next candidate is a pair `accept` rejects.
        let mut resume = from;
        // The first index of the run of members that ends just before `at`,
        // not before `resume`.
        let run_start = |at: usize, resume: usize| {
            let mut start = at;
            while start > resume && self.contains(bytes[start - 1]) {
                start -= 1;
            }
            start
        };
        let mut base = from;
        while let Some(block) = chunk::<{ 2 * LANES + 1 }>(bytes, base) {
            let lane = |offset: usize| {
                load256(block[offset..offset + LANES].try_into().expect("32 bytes"))
            };
            let first = candidates(lane(0), lane(1));
            let second = candidates(lane(LANES), lane(LANES + 1));
            let either = _mm256_or_si256(first, second);
            if _mm256_testz_si256(either, either) == 0 {
                let found = lanes(first) | (lanes(second) << LANES);
                let mut mask = from_lane(found, resume.saturating_sub(base));
                while mask != 0 {
                    let at = base + mask.trailing_zeros() as usize;
                    if (at - run_start(at, resume)) % 2 == 1 {
                        resume = at + 1;
                    } else if accept(at) {
                        return Some(at);
                    } else {
                        resume = at + 2;
                    }
                    mask = from_lane(found, resume - base);
                }
            }
            base += 2 * LANES;
        }
        if let Some(block) = chunk::<{ LANES + 1 }>(bytes, base) {
            let first = candidates(
                load256(block[0..LANES].try_into().expect("32 bytes")),
                load256(block[1..=LANES].try_into().expect("32 bytes")),
            );
            if _mm256_testz_si256(first, first) == 0 {
                let found = lanes(first);
                let mut mask = from_lane(found, resume.saturating_sub(base));
                while mask != 0 {
                    let at = base + mask.trailing_zeros() as usize;
                    if (at - run_start(at, resume)) % 2 == 1 {
                        resume = at + 1;
                    } else if accept(at) {
                        return Some(at);
                    } else {
                        resume = at + 2;
                    }
                    mask = from_lane(found, resume - base);
                }
            }
            base += LANES;
        }
        if resume < base && (base - run_start(base, resume)) % 2 == 1 {
            resume = base + 1;
        } else {
            resume = resume.max(base);
        }
        streamed_avx2::<2>(bytes, resume, accept, hits)
    }

    /// [`Self::find_streamed`] over at least 32 bytes.
    ///
    /// Three members or fewer are tested with byte compares, which cost less
    /// than the nibble lookup.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_streamed_avx2<const STEP: usize>(
        &self,
        bytes: &[u8],
        from: usize,
        accept: impl FnMut(usize) -> bool,
    ) -> Option<usize> {
        use core::arch::x86_64::*;

        let [a, b, c] = self
            .few_members
            .bytes
            .map(|byte| _mm256_set1_epi8((byte).cast_signed()));
        match self.few_members.len {
            1 => streamed_avx2::<STEP>(bytes, from, accept, |input| _mm256_cmpeq_epi8(input, a)),
            2 => streamed_avx2::<STEP>(bytes, from, accept, |input| {
                _mm256_or_si256(_mm256_cmpeq_epi8(input, a), _mm256_cmpeq_epi8(input, b))
            }),
            3 => streamed_avx2::<STEP>(bytes, from, accept, |input| {
                _mm256_or_si256(
                    _mm256_or_si256(_mm256_cmpeq_epi8(input, a), _mm256_cmpeq_epi8(input, b)),
                    _mm256_cmpeq_epi8(input, c),
                )
            }),
            _ if self.split => {
                streamed_avx2::<STEP>(bytes, from, accept, |input| self.hits::<true>(input))
            }
            _ => streamed_avx2::<STEP>(bytes, from, accept, |input| self.hits::<false>(input)),
        }
    }

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    /// The first index from `at` whose byte is a member (`MEMBER`) or is not
    /// one, or the length of `bytes`.
    #[inline(never)]
    fn scan<const MEMBER: bool>(&self, bytes: &[u8], mut at: usize) -> usize {
        let few = if MEMBER {
            self.few_members
        } else {
            self.few_outside
        };
        if few.len != Few::MANY {
            return few.find(bytes, at);
        }
        // A tail shorter than a block is read through the last block, which
        // overlaps bytes before `at`.
        #[cfg(target_arch = "x86_64")]
        if bytes.len() >= 16 && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe {
                if let Some((lo, hi)) = self.range {
                    Self::scan_range_avx2::<MEMBER>(bytes, at, lo, hi)
                } else if self.split {
                    self.scan_avx2::<true, MEMBER>(bytes, at)
                } else {
                    self.scan_avx2::<false, MEMBER>(bytes, at)
                }
            };
        }
        while at < bytes.len() && self.contains(bytes[at]) != MEMBER {
            at += 1;
        }
        at
    }

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    /// Count the maximal runs of members at least `min` bytes long.
    #[inline(never)]
    #[must_use]
    pub fn count_runs(&self, bytes: &[u8], min: usize) -> usize {
        let min = min.max(1);
        #[cfg(target_arch = "x86_64")]
        if bytes.len() >= 64 && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe {
                if self.split {
                    self.count_runs_avx2::<true>(bytes, min)
                } else {
                    self.count_runs_avx2::<false>(bytes, min)
                }
            };
        }
        self.count_runs_scalar(bytes, 0, 0, min)
    }

    /// Count from `at` the runs at least `min` bytes long, given that the
    /// `run` bytes before `at` are members.
    fn count_runs_scalar(&self, bytes: &[u8], at: usize, mut run: usize, min: usize) -> usize {
        let mut count = 0;
        for &byte in &bytes[at..] {
            if self.contains(byte) {
                run += 1;
            } else {
                count += usize::from(run >= min);
                run = 0;
            }
        }
        count + usize::from(run >= min)
    }

    /// Bit `i` says whether byte `i` of the 32 bytes at `bytes` is a member.
    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx2")]
    pub(super) fn members_avx2(&self, bytes: &[u8; 32]) -> u32 {
        use core::arch::x86_64::*;

        let input = load256(bytes);
        let hits = if self.split {
            self.hits::<true>(input)
        } else {
            self.hits::<false>(input)
        };
        !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(hits, _mm256_setzero_si256()))).cast_unsigned()
    }

    /// The nibble lookup of 32 bytes: zero for a non-member, and not zero for
    /// a member.
    #[cfg(target_arch = "x86_64")]
    #[inline]
    #[target_feature(enable = "avx2")]
    fn hits<const SPLIT: bool>(
        &self,
        input: core::arch::x86_64::__m256i,
    ) -> core::arch::x86_64::__m256i {
        use core::arch::x86_64::*;

        let nibble = _mm256_set1_epi8(15);
        let low_nibbles = _mm256_and_si256(input, nibble);
        let high_nibbles = _mm256_and_si256(_mm256_srli_epi16(input, 4), nibble);
        let lookup = |tables: &Nibbles| {
            _mm256_and_si256(
                _mm256_shuffle_epi8(
                    _mm256_broadcastsi128_si256(load128(&tables.lo)),
                    low_nibbles,
                ),
                _mm256_shuffle_epi8(
                    _mm256_broadcastsi128_si256(load128(&tables.hi)),
                    high_nibbles,
                ),
            )
        };
        if SPLIT {
            _mm256_or_si256(lookup(&self.low), lookup(&self.high))
        } else {
            lookup(&self.low)
        }
    }

    /// [`Self::scan`] over a haystack of at least 16 bytes for a single
    /// contiguous byte range `lo..=hi` (`hi - lo < 255`).
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn scan_range_avx2<const MEMBER: bool>(bytes: &[u8], mut at: usize, lo: u8, hi: u8) -> usize {
        use core::arch::x86_64::*;

        let offset = _mm256_set1_epi8(lo.wrapping_add(128).cast_signed());
        let thresh = _mm256_set1_epi8((hi - lo).wrapping_sub(128).cast_signed());
        // Lane is 0xFF when outside `lo..=hi`, 0x00 when inside.
        let outside = |input: __m256i| _mm256_cmpgt_epi8(_mm256_sub_epi8(input, offset), thresh);
        let stops = |out: __m256i| {
            let mask = (_mm256_movemask_epi8(out)).cast_unsigned();
            if MEMBER { !mask } else { mask }
        };
        let len = bytes.len();
        if len < 32 {
            let (Some(first), Some(last)) = (bytes.first_chunk(), bytes.last_chunk()) else {
                unreachable!("a haystack of 16 bytes or more holds a lane at each end");
            };
            let halves = u64::from(stops(outside(_mm256_set_m128i(
                load128(last),
                load128(first),
            ))));
            let mask = (halves & 0xFFFF) | (halves >> 16) << (len - 16) | 1 << len;
            return at + (mask >> at).trailing_zeros() as usize;
        }
        while let Some(block) = chunk::<128>(bytes, at) {
            let o0 = outside(load256(block[0..32].try_into().expect("32 bytes")));
            let o1 = outside(load256(block[32..64].try_into().expect("32 bytes")));
            let o2 = outside(load256(block[64..96].try_into().expect("32 bytes")));
            let o3 = outside(load256(block[96..128].try_into().expect("32 bytes")));
            let any = if MEMBER {
                let all_out = _mm256_and_si256(_mm256_and_si256(o0, o1), _mm256_and_si256(o2, o3));
                _mm256_movemask_epi8(all_out) != -1
            } else {
                let any_out = _mm256_or_si256(_mm256_or_si256(o0, o1), _mm256_or_si256(o2, o3));
                _mm256_movemask_epi8(any_out) != 0
            };
            if any {
                for (lane_offset, vec) in [(0usize, o0), (32, o1), (64, o2), (96, o3)] {
                    let s = stops(vec);
                    if s != 0 {
                        return at + lane_offset + s.trailing_zeros() as usize;
                    }
                }
            }
            at += 128;
        }
        while let Some(block) = chunk::<32>(bytes, at) {
            let s = stops(outside(load256(block)));
            if s != 0 {
                return at + s.trailing_zeros() as usize;
            }
            at += 32;
        }
        if at == bytes.len() {
            return at;
        }
        let last = bytes.len() - 32;
        let s = chunk::<32>(bytes, last).map_or(0, |block| stops(outside(load256(block))))
            >> (at - last);
        if s == 0 {
            bytes.len()
        } else {
            at + s.trailing_zeros() as usize
        }
    }

    /// [`Self::scan`] over a haystack of at least 16 bytes.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn scan_avx2<const SPLIT: bool, const MEMBER: bool>(
        &self,
        bytes: &[u8],
        mut at: usize,
    ) -> usize {
        use core::arch::x86_64::*;

        let zero = _mm256_setzero_si256();
        // Bit `i` says whether byte `i` ends the scan.
        let stops = |hits: __m256i| {
            let outside = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(hits, zero))).cast_unsigned();
            if MEMBER { !outside } else { outside }
        };
        let len = bytes.len();
        if len < 32 {
            let (Some(first), Some(last)) = (bytes.first_chunk(), bytes.last_chunk()) else {
                unreachable!("a haystack of 16 bytes or more holds a lane at each end");
            };
            // The halves overlap, so the last half's flags shift up to the
            // positions they stand for, and the bit at `len` ends the scan.
            let halves = u64::from(stops(
                self.hits::<SPLIT>(_mm256_set_m128i(load128(last), load128(first))),
            ));
            let mask = (halves & 0xFFFF) | (halves >> 16) << (len - 16) | 1 << len;
            return at + (mask >> at).trailing_zeros() as usize;
        }
        while let Some(block) = chunk::<64>(bytes, at) {
            let (first, second) = block.split_at(32);
            let first = self.hits::<SPLIT>(load256(first.try_into().expect("32 bytes")));
            let second = self.hits::<SPLIT>(load256(second.try_into().expect("32 bytes")));
            let any = if MEMBER {
                let either = _mm256_or_si256(first, second);
                _mm256_testz_si256(either, either) == 0
            } else {
                _mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_min_epu8(first, second), zero)) != 0
            };
            if any {
                let stops = u64::from(stops(first)) | (u64::from(stops(second)) << 32);
                return at + stops.trailing_zeros() as usize;
            }
            at += 64;
        }
        if let Some(block) = chunk::<32>(bytes, at) {
            let stops = stops(self.hits::<SPLIT>(load256(block)));
            if stops != 0 {
                return at + stops.trailing_zeros() as usize;
            }
            at += 32;
        }
        if at == bytes.len() {
            return at;
        }
        // The last block overlaps bytes already scanned.
        let last = bytes.len() - 32;
        let stops = chunk::<32>(bytes, last)
            .map_or(0, |block| stops(self.hits::<SPLIT>(load256(block))))
            >> (at - last);
        if stops == 0 {
            bytes.len()
        } else {
            at + stops.trailing_zeros() as usize
        }
    }

    /// [`Self::count_runs`] over at least 64 bytes.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn count_runs_avx2<const SPLIT: bool>(&self, bytes: &[u8], min: usize) -> usize {
        use core::arch::x86_64::*;

        let zero = _mm256_setzero_si256();
        let members = |block: &[u8; 32]| {
            !(_mm256_movemask_epi8(_mm256_cmpeq_epi8(self.hits::<SPLIT>(load256(block)), zero)))
                .cast_unsigned()
        };
        let mut count = 0usize;
        // With `min == 1` a run counts where it starts, and `run` only says
        // whether one is open. Otherwise it counts where it ends, and `run`
        // is its length so far.
        let mut run = 0usize;
        let mut at = 0usize;
        while let Some(block) = chunk::<64>(bytes, at) {
            let (first, second) = block.split_at(32);
            let members = u64::from(members(first.try_into().expect("32 bytes")))
                | (u64::from(members(second.try_into().expect("32 bytes"))) << 32);
            if members == 0 {
                if min > 1 {
                    count += usize::from(run >= min);
                }
                run = 0;
                at = self.scan::<true>(bytes, at + 64);
                continue;
            }
            if min == 1 {
                count += (members & !((members << 1) | run as u64)).count_ones() as usize;
                run = (members >> 63) as usize;
            } else {
                let mut remaining = members;
                while remaining != 0 {
                    let gap = remaining.trailing_zeros();
                    if gap != 0 {
                        count += usize::from(run >= min);
                        run = 0;
                        remaining >>= gap;
                    }
                    let width = remaining.trailing_ones();
                    run += width as usize;
                    remaining = remaining.checked_shr(width).unwrap_or(0);
                }
                if members >> 63 == 0 {
                    count += usize::from(run >= min);
                    run = 0;
                }
            }
            at += 64;
        }
        // The scalar tail counts an open run again where it ends.
        let counted = usize::from(min == 1 && run != 0);
        count + self.count_runs_scalar(bytes, at, run, min) - counted
    }
}

/// The loop of [`ByteClass::find_streamed_avx2`] over at least 32 bytes,
/// where `hits` maps 32 bytes to a vector that is not zero exactly at the
/// members.
///
/// The excursions between the dense members come rare, so 64 bytes without a
/// member pass in one test.
#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "avx2")]
fn streamed_avx2<const STEP: usize>(
    bytes: &[u8],
    from: usize,
    mut accept: impl FnMut(usize) -> bool,
    hits: impl Fn(core::arch::x86_64::__m256i) -> core::arch::x86_64::__m256i,
) -> Option<usize> {
    use core::arch::x86_64::*;

    const LANES: usize = 32;
    let zero = _mm256_setzero_si256();
    let members = |hits: __m256i| {
        u64::from(!(_mm256_movemask_epi8(_mm256_cmpeq_epi8(hits, zero))).cast_unsigned())
    };
    if from >= bytes.len() {
        return None;
    }
    let mut base = from;
    // The first index still to test, which may lie past this block.
    let mut resume = from;
    while let Some(block) = chunk::<{ 2 * LANES }>(bytes, base) {
        let (first, second) = block.split_at(LANES);
        let first = hits(load256(first.try_into().expect("32 bytes")));
        let second = hits(load256(second.try_into().expect("32 bytes")));
        let either = _mm256_or_si256(first, second);
        if _mm256_testz_si256(either, either) == 0 {
            let mut mask = from_lane(members(first) | (members(second) << LANES), resume - base);
            while mask != 0 {
                let at = base + mask.trailing_zeros() as usize;
                if accept(at) {
                    return Some(at);
                }
                resume = at + STEP;
                mask = from_lane(mask, resume - base);
            }
        }
        base += 2 * LANES;
        resume = resume.max(base);
    }
    // Recheck overlapping final vectors instead of a scalar tail.
    let last = bytes.len() - LANES;
    base = base.min(last);
    loop {
        let block = chunk::<LANES>(bytes, base)?;
        let mut mask = from_lane(members(hits(load256(block))), resume - base);
        while mask != 0 {
            let at = base + mask.trailing_zeros() as usize;
            if accept(at) {
                return Some(at);
            }
            resume = at + STEP;
            mask = from_lane(mask, resume - base);
        }
        if base == last {
            return None;
        }
        resume = resume.max(base + LANES);
        base = (base + LANES).min(last);
    }
}

/// The bits of `mask` from bit `lane` on.
#[cfg(target_arch = "x86_64")]
#[inline]
fn from_lane(mask: u64, lane: usize) -> u64 {
    u32::try_from(lane)
        .ok()
        .and_then(|lane| u64::MAX.checked_shl(lane))
        .map_or(0, |keep| mask & keep)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dynamic_ascii_masks_match_all_bytes_across_vector_and_slice_edges() {
        for mask in [
            0,
            u128::MAX,
            0x5555_5555_5555_5555_5555_5555_5555_5555,
            (1 << 127) | (1 << b'a'),
            ((1u128 << 26) - 1) << b'a',
        ] {
            let member = mask.trailing_zeros().min(127) as u8;
            for len in [
                0_usize, 1, 7, 8, 15, 16, 17, 31, 32, 33, 47, 48, 49, 63, 64, 65, 127, 129,
            ] {
                for stop in [0, len / 2, len.saturating_sub(1)] {
                    for byte in 0..=u8::MAX {
                        let mut text = vec![member; len];
                        if stop < len {
                            text[stop] = byte;
                        }
                        for from in [0, 1, 7].into_iter().filter(|&from| from <= len) {
                            for end in [len, len.saturating_sub(3).max(from)] {
                                let haystack = &text[from..end];
                                let expected = haystack
                                    .iter()
                                    .position(|&byte| !byte.is_ascii() || mask >> byte & 1 == 0)
                                    .unwrap_or(haystack.len());
                                assert_eq!(
                                    ascii_mask_prefix_len(haystack, mask),
                                    expected,
                                    "{mask:x}, {len}, {stop}, {byte}, {from}, {end}",
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn run_end_stops_at_the_first_non_member() {
        let lower = (u128::from(b'a')..=u128::from(b'z')).fold(0, |mask, byte| mask | (1 << byte));
        // Continuation bytes and the lead C3 join the run, E2 does not.
        let upper = (0u128..0x40).fold(1 << (0xC3 - 0x80), |mask, byte| mask | (1 << byte));
        for class in [ByteClass::new(lower, 0), ByteClass::new(lower, upper)] {
            for len in [0, 1, 15, 16, 17, 31, 47, 48, 49, 80, 200] {
                for stop in 0..=len {
                    for stopper in [b'-', b'A', 0xC3, 0x80, 0xE2, 0xFF] {
                        let mut text = vec![b'q'; len];
                        if stop < len {
                            text[stop] = stopper;
                        }
                        for from in [0, 1, 7, 20].into_iter().filter(|&from| from <= len) {
                            let want = (from..len)
                                .find(|&at| !class.contains(text[at]))
                                .unwrap_or(len);
                            assert_eq!(
                                class.run_end(&text, from, len),
                                want,
                                "{len} {stop} {from}"
                            );
                            let end = len.saturating_sub(3).max(from);
                            assert_eq!(
                                class.run_end(&text, from, end),
                                want.min(end),
                                "{len} {stop} {from} {end}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// Classes that take every lookup strategy: `memchr` for few members or
    /// few non-members, one pair of tables, and split tables for more than
    /// eight distinct rows.
    fn strategy_classes() -> [ByteClass; 6] {
        let diagonal = |offset: u128| {
            (0..128).fold(0, |mask, byte| {
                if (byte + offset) & 15 == (byte + offset) >> 4 {
                    mask | (1 << byte)
                } else {
                    mask
                }
            })
        };
        [
            ByteClass::new(1 << b'+', 0),
            ByteClass::new(1 << b'/' | 1 << b'\\', 0),
            ByteClass::new(!(1 << b'x' | 1 << b'\n'), !0),
            ByteClass::new(0x07FF_FFFE_07FF_FFFE << 64, 0),
            ByteClass::new(diagonal(0), diagonal(128)),
            ByteClass::new(0x03FF << 48, 1 << 0x43),
        ]
    }

    #[test]
    fn count_runs_and_scans_match_a_byte_oracle() {
        let alphabet = [
            b'a', b'z', b'+', b'/', b'\\', b'x', b'\n', b'5', 0x00, 0x11, 0xC3, 0x91, 0xFF,
        ];
        let mut seed = 0x9E37_79B9_7F4A_7C15_u64;
        for class in strategy_classes() {
            for len in [0_usize, 1, 16, 20, 31, 63, 64, 65, 127, 128, 129, 300] {
                for density in [1, 4, 13] {
                    let text: Vec<u8> = (0..len)
                        .map(|_| {
                            seed ^= seed << 13;
                            seed ^= seed >> 7;
                            seed ^= seed << 17;
                            let pick = (seed % 64) as usize;
                            if pick < density {
                                alphabet[pick % alphabet.len()]
                            } else {
                                b'a'
                            }
                        })
                        .collect();
                    for min in 1..=4 {
                        let mut want = 0;
                        let mut run = 0;
                        for &byte in &text {
                            if class.contains(byte) {
                                run += 1;
                            } else {
                                want += usize::from(run >= min);
                                run = 0;
                            }
                        }
                        want += usize::from(run >= min);
                        assert_eq!(class.count_runs(&text, min), want, "{len} {density} {min}");
                    }
                    for from in [0, 1, 17, 40, len.saturating_sub(5)]
                        .into_iter()
                        .filter(|&from| from <= len)
                    {
                        let want = (from..len)
                            .find(|&at| !class.contains(text[at]))
                            .unwrap_or(len);
                        assert_eq!(class.run_end(&text, from, len), want, "{len} {from}");
                        let want = (from..len)
                            .find(|&at| class.contains(text[at]))
                            .unwrap_or(len);
                        assert_eq!(class.scan::<true>(&text, from), want, "{len} {from}");
                        let want = (want < len).then_some(want);
                        assert_eq!(class.find(&text, from), want, "{len} {from}");
                        assert_eq!(class.find_far(&text, from), want, "{len} {from}");
                    }
                }
            }
        }
    }

    /// The first member from `from` that `accept` takes, where a rejected
    /// member skips `step` bytes.
    fn stepping_oracle(
        class: &ByteClass,
        text: &[u8],
        mut from: usize,
        step: usize,
        accept: impl Fn(usize) -> bool,
    ) -> Option<usize> {
        while from < text.len() {
            if !class.contains(text[from]) {
                from += 1;
            } else if accept(from) {
                return Some(from);
            } else {
                from += step;
            }
        }
        None
    }

    #[test]
    fn find_where_matches_a_stepping_oracle() {
        let mut seed = 0x2545_F491_4F6C_DD1D_u64;
        for class in strategy_classes() {
            for len in [0_usize, 1, 2, 31, 32, 33, 63, 64, 65, 200, 700] {
                let text: Vec<u8> = (0..len)
                    .map(|_| {
                        seed ^= seed << 13;
                        seed ^= seed >> 7;
                        seed ^= seed << 17;
                        (seed >> 24) as u8
                    })
                    .collect();
                // Rejections that come dense, and an acceptance only near the
                // end, cross vector and overlapping-tail boundaries.
                for keep in [len.saturating_sub(1), len.saturating_sub(33), len / 2, len] {
                    let accept = |at: usize| at >= keep && text[at] & 1 == 0;
                    for from in [0, 1, 30, 33, 64].into_iter().filter(|&from| from <= len) {
                        let one = stepping_oracle(&class, &text, from, 1, accept);
                        let two = stepping_oracle(&class, &text, from, 2, accept);
                        let tag = format!("{len} {keep} {from}");
                        assert_eq!(
                            class.find_where::<false, 1>(&text, from, accept),
                            one,
                            "{tag}"
                        );
                        assert_eq!(
                            class.find_where::<true, 1>(&text, from, accept),
                            one,
                            "{tag}"
                        );
                        assert_eq!(
                            class.find_where::<false, 2>(&text, from, accept),
                            two,
                            "{tag}"
                        );
                        assert_eq!(
                            class.find_where::<true, 2>(&text, from, accept),
                            two,
                            "{tag}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn adjacent_classes_match_a_naive_search() {
        let classes = strategy_classes();
        let mut seed = 0xD1B5_4A32_D192_ED03_u64;
        for first in &classes {
            for next in &classes {
                let first_byte = (0..=255)
                    .find(|&byte| first.contains(byte))
                    .expect("test fixture must compile or produce the expected match");
                let next_byte = (0..=255)
                    .find(|&byte| next.contains(byte))
                    .expect("test fixture must compile or produce the expected match");
                for len in [0_usize, 1, 2, 31, 32, 33, 34, 63, 64, 65, 66, 127, 200] {
                    let text: Vec<u8> = (0..len)
                        .map(|at| {
                            seed ^= seed << 13;
                            seed ^= seed >> 7;
                            seed ^= seed << 17;
                            match at % 5 {
                                0 => first_byte,
                                1 => next_byte,
                                2 => 0xff,
                                _ => (seed >> 24) as u8,
                            }
                        })
                        .collect();
                    for keep in [0, len / 2, len.saturating_sub(2), len] {
                        for from in [0, 1, 31, 32, 33, 63, len, len + 1, usize::MAX] {
                            let expected = (from..len.saturating_sub(1)).find(|&at| {
                                first.contains(text[at])
                                    && next.contains(text[at + 1])
                                    && at >= keep
                                    && at % 3 == 0
                            });
                            let mut visited = vec![false; len];
                            let actual = first.find_adjacent_where(next, &text, from, |at| {
                                assert!(!visited[at], "candidate {at} visited twice");
                                visited[at] = true;
                                assert!(first.contains(text[at]));
                                assert!(next.contains(text[at + 1]));
                                at >= keep && at % 3 == 0
                            });
                            assert_eq!(actual, expected, "{len} {keep} {from}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn find_pairs_where_matches_a_stepping_oracle() {
        let mut seed = 0xD1B5_4A32_D192_ED03_u64;
        for class in strategy_classes() {
            let member = (0..=255)
                .find(|&byte| class.contains(byte))
                .expect("a member");
            let other = (0..=255)
                .rev()
                .find(|&byte| class.contains(byte))
                .expect("a member");
            let outside = (0..=255)
                .find(|&byte| !class.contains(byte))
                .expect("a non-member");
            // Only `member` after a member may stop the scan, so a run of
            // `other` before a candidate hides it when the run is odd.
            let next = [member, 0x7F, 0x7F];
            let alphabet = [member, other, other, outside, 0xC3];
            for len in [0_usize, 1, 32, 64, 65, 66, 127, 128, 129, 130, 200, 600] {
                for density in [0, 1, 3, 5] {
                    let text: Vec<u8> = (0..len)
                        .map(|_| {
                            seed ^= seed << 13;
                            seed ^= seed >> 7;
                            seed ^= seed << 17;
                            let pick = (seed >> 32) as usize % 8;
                            if pick < density {
                                alphabet[pick]
                            } else {
                                alphabet[pick % 5]
                            }
                        })
                        .collect();
                    for keep in [len.saturating_sub(2), len.saturating_sub(40), len / 3, len] {
                        let after = |at: usize| text.get(at + 1).copied();
                        let low = |at: usize| {
                            at >= keep
                                && (at * 7).is_multiple_of(3)
                                && after(at).is_none_or(|byte| next.contains(&byte))
                        };
                        let high = |at: usize| {
                            at >= keep
                                && (at * 7).is_multiple_of(3)
                                && (text[at] >= 0x80
                                    || after(at)
                                        .is_none_or(|byte| byte >= 0x80 || next.contains(&byte)))
                        };
                        for from in [0, 1, 31, 63, 64, 65, 70].into_iter().filter(|&f| f <= len) {
                            let tag = format!("{len} {density} {keep} {from}");
                            let want = stepping_oracle(&class, &text, from, 2, low);
                            assert_eq!(
                                class.find_pairs_where::<false, false>(&text, from, next, low),
                                want,
                                "{tag}"
                            );
                            assert_eq!(
                                class.find_pairs_where::<true, false>(&text, from, next, low),
                                want,
                                "{tag}"
                            );
                            let want = stepping_oracle(&class, &text, from, 2, high);
                            assert_eq!(
                                class.find_pairs_where::<false, true>(&text, from, next, high),
                                want,
                                "{tag}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn find_streamed_matches_a_stepping_oracle_at_every_density() {
        let mut seed = 0x6C8E_9CF5_7093_2BD5_u64;
        for class in strategy_classes() {
            let member = (0..=255)
                .find(|&byte| class.contains(byte))
                .expect("a member");
            let outside = (0..=255)
                .find(|&byte| !class.contains(byte))
                .expect("a non-member");
            for len in [0_usize, 31, 32, 33, 64, 95, 128, 129, 600] {
                // Members out of 64: none, sparse runs over the 64-byte skip,
                // and dense members on every lane.
                for density in [0, 1, 6, 40, 64] {
                    let text: Vec<u8> = (0..len)
                        .map(|_| {
                            seed ^= seed << 13;
                            seed ^= seed >> 7;
                            seed ^= seed << 17;
                            if seed % 64 < density { member } else { outside }
                        })
                        .collect();
                    for keep in [len.saturating_sub(1), len.saturating_sub(40), len / 3, len] {
                        let accept = |at: usize| at >= keep && (at * 7).is_multiple_of(3);
                        for from in [0, 1, 31, 32, 63, 70].into_iter().filter(|&f| f <= len) {
                            let tag = format!("{len} {density} {keep} {from}");
                            assert_eq!(
                                class.find_streamed::<1>(&text, from, accept),
                                stepping_oracle(&class, &text, from, 1, accept),
                                "{tag}"
                            );
                            assert_eq!(
                                class.find_streamed::<2>(&text, from, accept),
                                stepping_oracle(&class, &text, from, 2, accept),
                                "{tag}"
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn every_strategy_classifies_every_byte() {
        let classes = strategy_classes();
        assert_eq!(classes[0].few_members.len, 1);
        assert_eq!(classes[2].few_outside.len, 2);
        assert!(!classes[3].split && classes[3].few_members.len == Few::MANY);
        assert!(classes[4].split);
        for class in classes {
            for byte in 0..=255u8 {
                let text = [byte; 100];
                let want = if class.contains(byte) { 100 } else { 0 };
                assert_eq!(class.run_end(&text, 0, 100), want, "{byte}");
                assert_eq!(
                    class.count_runs(&text, 1),
                    usize::from(class.contains(byte))
                );
            }
        }
    }

    #[test]
    fn membership_follows_both_masks() {
        let class = ByteClass::new(1 << b'x', 1 << 0x7F);
        for byte in 0..=255u8 {
            assert_eq!(class.contains(byte), byte == b'x' || byte == 0xFF, "{byte}");
            let text = [byte; 40];
            let want = if class.contains(byte) { 40 } else { 0 };
            assert_eq!(class.run_end(&text, 0, 40), want, "{byte}");
        }
    }
}
