//! Allocation-free counting for fixed sets of two ASCII bytes.

#[cfg(target_arch = "x86_64")]
use super::backend::{Backend, load128, load256, select_backend};

/// A compile-time table for an exact alternation of two-byte ASCII literals.
#[doc(hidden)]
#[derive(Debug)]
pub struct AsciiPairSet {
    seconds: [u128; 128],
    first_lo: [u8; 16],
}

impl AsciiPairSet {
    /// Build the first-byte classifier and exact second-byte lookup.
    #[must_use]
    pub const fn new(pairs: &[[u8; 2]]) -> Self {
        let mut seconds = [0; 128];
        let mut first_lo = [0; 16];
        let mut index = 0;
        while index < pairs.len() {
            let [first, second] = pairs[index];
            assert!(first < 128 && second < 128);
            seconds[first as usize] |= 1u128 << second;
            first_lo[(first & 15) as usize] |= 1 << (first >> 4);
            index += 1;
        }
        Self { seconds, first_lo }
    }

    /// Count non-overlapping matches without constructing a search automaton.
    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        #[cfg(target_arch = "x86_64")]
        if bytes.len() >= 32 && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { self.count_avx2(bytes) };
        }
        self.count_scalar(bytes, 0)
    }

    #[inline]
    fn matches(&self, first: u8, second: u8) -> bool {
        first < 128 && second < 128 && self.seconds[first as usize] & (1u128 << second) != 0
    }

    fn count_scalar(&self, bytes: &[u8], mut from: usize) -> usize {
        let mut count = 0;
        while from + 1 < bytes.len() {
            if self.matches(bytes[from], bytes[from + 1]) {
                count += 1;
                from += 2;
            } else {
                from += 1;
            }
        }
        count
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn count_avx2(&self, bytes: &[u8]) -> usize {
        use core::arch::x86_64::*;

        let lo = _mm256_broadcastsi128_si256(load128(&self.first_lo));
        let hi = _mm256_broadcastsi128_si256(load128(&[
            1, 2, 4, 8, 16, 32, 64, 128, 0, 0, 0, 0, 0, 0, 0, 0,
        ]));
        let nibble = _mm256_set1_epi8(15);
        let zero = _mm256_setzero_si256();
        let mut at = 0;
        let mut from = 0;
        let mut count = 0;
        while let Some(block) = bytes[at..].first_chunk::<32>() {
            let input = load256(block);
            let low = _mm256_shuffle_epi8(lo, _mm256_and_si256(input, nibble));
            let high =
                _mm256_shuffle_epi8(hi, _mm256_and_si256(_mm256_srli_epi16(input, 4), nibble));
            let mut mask =
                (!_mm256_movemask_epi8(_mm256_cmpeq_epi8(_mm256_and_si256(low, high), zero)))
                    .cast_unsigned();
            while mask != 0 {
                let start = at + mask.trailing_zeros() as usize;
                mask &= mask - 1;
                if start >= from
                    && let Some(&second) = bytes.get(start + 1)
                    && self.matches(bytes[start], second)
                {
                    count += 1;
                    from = start + 2;
                }
            }
            at += 32;
        }
        count + self.count_scalar(bytes, from.max(at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_preserve_overlap_and_vector_boundary_semantics() {
        const PAIRS: &[[u8; 2]] = &[*b"ab", *b"bc", *b"aa", *b"\0a", *b"a\0", *b"\x7f!"];
        const SET: AsciiPairSet = AsciiPairSet::new(PAIRS);
        for len in [0, 1, 2, 15, 16, 31, 32, 33, 63, 64, 65, 127, 128, 129, 1024] {
            for prefix in 0..64 {
                let bytes = b"abcaab\0aa\x7f!\xffabc"
                    .iter()
                    .cycle()
                    .skip(prefix)
                    .take(len)
                    .copied()
                    .collect::<Vec<_>>();
                let mut expected = 0;
                let mut from = 0;
                while from + 1 < bytes.len() {
                    if PAIRS.iter().any(|pair| bytes[from..].starts_with(pair)) {
                        expected += 1;
                        from += 2;
                    } else {
                        from += 1;
                    }
                }
                assert_eq!(SET.count(&bytes), expected, "len={len}, prefix={prefix}");
                assert_eq!(SET.count_scalar(&bytes, 0), expected);
            }
        }
    }

    #[test]
    fn first_byte_classifier_rejects_all_nonmembers() {
        const SET: AsciiPairSet = AsciiPairSet::new(&[*b"az", *b"0!", *b"\x7f\0"]);
        for byte in 0..=255 {
            let bytes = vec![byte; 128];
            assert_eq!(SET.count(&bytes), 0, "byte={byte}");
            for at in [0, 15, 31, 32, 63, 64, 95, 126] {
                let mut bytes = bytes.clone();
                bytes[at..at + 2].copy_from_slice(b"az");
                assert_eq!(SET.count(&bytes), 1, "byte={byte}, at={at}");
            }
        }
    }
}
