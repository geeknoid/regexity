//! Counting for small ASCII byte sets.

#[cfg(all(feature = "std", target_arch = "x86_64"))]
use super::backend::load256;

/// A fixed small-byte-set scanner with no input-adaptive behavior.
#[doc(hidden)]
#[derive(Debug)]
pub struct FixedByteSetScanner<const N: usize> {
    needles: [u8; N],
    required_seconds: [u8; N],
    find: unsafe fn(&[u8], &[u8; N]) -> Option<usize>,
    mask: unsafe fn(&[u8; 128], &[u8; N], &[u8; N]) -> u128,
}

/// Candidate positions produced from cached fixed-byte-set masks.
#[doc(hidden)]
#[derive(Debug)]
pub struct FixedByteSetMatches<'a, const N: usize> {
    scanner: &'a FixedByteSetScanner<N>,
    bytes: &'a [u8],
    from: usize,
    next_block: usize,
    mask_base: usize,
    mask: u128,
}

impl<const N: usize> FixedByteSetScanner<N> {
    /// Build a scanner whose backend remains fixed for its lifetime.
    #[must_use]
    pub fn new(needles: [u8; N]) -> Self {
        Self::new_with_required_seconds(needles, [0; N])
    }

    /// Build a scanner with optional single-byte constraints after each opener.
    #[must_use]
    pub fn new_with_required_seconds(needles: [u8; N], required_seconds: [u8; N]) -> Self {
        #[cfg(all(feature = "std", target_arch = "x86_64"))]
        let (find, mask) = if std::is_x86_feature_detected!("avx2") {
            (
                find_byte_set_avx2::<N> as unsafe fn(&[u8], &[u8; N]) -> Option<usize>,
                mask_byte_set_avx2::<N> as unsafe fn(&[u8; 128], &[u8; N], &[u8; N]) -> u128,
            )
        } else {
            (
                find_byte_set_scalar::<N> as unsafe fn(&[u8], &[u8; N]) -> Option<usize>,
                mask_byte_set_scalar::<N> as unsafe fn(&[u8; 128], &[u8; N], &[u8; N]) -> u128,
            )
        };
        #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
        let (find, mask) = (
            find_byte_set_scalar::<N> as unsafe fn(&[u8], &[u8; N]) -> Option<usize>,
            mask_byte_set_scalar::<N> as unsafe fn(&[u8; 128], &[u8; N], &[u8; N]) -> u128,
        );
        Self {
            needles,
            required_seconds,
            find,
            mask,
        }
    }

    /// Find the first byte at or after `from` belonging to the fixed set.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let from = from.min(bytes.len());
        // SAFETY: `new` selects target-feature backends only after detecting support.
        unsafe { (self.find)(&bytes[from..], &self.needles) }.map(|offset| from + offset)
    }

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
        }
    }

    /// Return the fixed bytes in stream order.
    #[inline(always)]
    #[must_use]
    pub fn needles(&self) -> &[u8; N] {
        &self.needles
    }
}

impl<const N: usize> FixedByteSetMatches<'_, N> {
    /// Discard candidates before `from`.
    #[inline(always)]
    pub fn advance_to(&mut self, from: usize) {
        self.from = self.from.max(from);
        if self.mask != 0 && self.from < self.mask_base + 128 {
            let skipped = self.from.saturating_sub(self.mask_base).min(128);
            self.mask &= u128::MAX.checked_shl(skipped as u32).unwrap_or(0);
        } else if self.from >= self.next_block {
            self.mask = 0;
            self.next_block = self.from & !127;
        }
    }
}

impl<const N: usize> Iterator for FixedByteSetMatches<'_, N> {
    type Item = usize;

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.mask != 0 {
                let bit = self.mask.trailing_zeros() as usize;
                self.mask &= self.mask - 1;
                let candidate = self.mask_base + bit;
                if candidate >= self.from {
                    if candidate & 31 == 31 {
                        let byte = self.bytes[candidate];
                        let index = self
                            .scanner
                            .needles
                            .iter()
                            .position(|&needle| needle == byte)
                            .expect("candidate byte belongs to the scanner");
                        let second = self.scanner.required_seconds[index];
                        if second != 0 && self.bytes.get(candidate + 1) != Some(&second) {
                            continue;
                        }
                    }
                    self.from = candidate + 1;
                    return Some(candidate);
                }
                continue;
            }
            if self.next_block + 128 <= self.bytes.len() {
                self.mask_base = self.next_block;
                let block: &[u8; 128] = self.bytes[self.next_block..self.next_block + 128]
                    .try_into()
                    .expect("fixed-width block");
                self.next_block += 128;
                // SAFETY: construction selected a backend valid for this process.
                self.mask = unsafe {
                    (self.scanner.mask)(
                        block,
                        &self.scanner.needles,
                        &self.scanner.required_seconds,
                    )
                };
                let skipped = self.from.saturating_sub(self.mask_base).min(128);
                self.mask &= u128::MAX.checked_shl(skipped as u32).unwrap_or(0);
                continue;
            }
            let from = self.from.max(self.next_block);
            let offset = find_byte_set_scalar(&self.bytes[from..], &self.scanner.needles)?;
            let candidate = from + offset;
            self.from = candidate + 1;
            return Some(candidate);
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
    let found = match N {
        1 => memchr::memchr(needles[0], haystack),
        2 => memchr::memchr2(needles[0], needles[1], haystack),
        3 => memchr::memchr3(needles[0], needles[1], needles[2], haystack),
        _ => haystack.iter().position(|byte| needles.contains(byte)),
    };
    found.map(|at| from + at)
}

#[inline(never)]
fn find_byte_set_scalar<const N: usize>(bytes: &[u8], needles: &[u8; N]) -> Option<usize> {
    bytes.iter().position(|byte| needles.contains(byte))
}

fn mask_byte_set_scalar<const N: usize>(
    bytes: &[u8; 128],
    needles: &[u8; N],
    required_seconds: &[u8; N],
) -> u128 {
    let mut mask = 0;
    for (index, byte) in bytes.iter().enumerate() {
        for (&needle, &second) in needles.iter().zip(required_seconds) {
            if *byte == needle && (second == 0 || index == 127 || bytes[index + 1] == second) {
                mask |= 1 << index;
                break;
            }
        }
    }
    mask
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
                _mm256_cmpeq_epi8(input, _mm256_set1_epi8(needle as i8)),
            );
        }

        let mask = _mm256_movemask_epi8(matched) as u32;
        if mask != 0 {
            return Some(index * 32 + mask.trailing_zeros() as usize);
        }
    }
    let scanned = bytes.len() - chunks.remainder().len();
    find_byte_set_scalar(chunks.remainder(), needles).map(|offset| scanned + offset)
}

#[cfg(all(feature = "std", target_arch = "x86_64"))]
#[target_feature(enable = "avx2")]
fn mask_byte_set_avx2<const N: usize>(
    bytes: &[u8; 128],
    needles: &[u8; N],
    required_seconds: &[u8; N],
) -> u128 {
    use core::arch::x86_64::*;

    let mut mask = 0u128;
    for offset in [0, 32, 64, 96] {
        let block: &[u8; 32] = bytes[offset..offset + 32]
            .try_into()
            .expect("fixed-width block");
        let input = load256(block);
        let mut block_mask = 0u32;
        for (&needle, &second) in needles.iter().zip(required_seconds) {
            let opener_mask =
                _mm256_movemask_epi8(_mm256_cmpeq_epi8(input, _mm256_set1_epi8(needle as i8)))
                    as u32;
            if second == 0 {
                block_mask |= opener_mask;
            } else {
                let second_mask =
                    _mm256_movemask_epi8(_mm256_cmpeq_epi8(input, _mm256_set1_epi8(second as i8)))
                        as u32;
                block_mask |= opener_mask & ((second_mask >> 1) | (1 << 31));
            }
        }
        mask |= (block_mask as u128) << offset;
    }
    mask
}

/// Count bytes belonging to `needles`.
#[inline]
#[must_use]
pub fn count_byte_set<const N: usize>(bytes: &[u8], needles: &[u8; N]) -> usize {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") {
        // SAFETY: AVX2 was detected immediately above.
        if N == 1 {
            return unsafe { count_one_avx2(bytes, needles[0]) };
        }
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
    while let Some(relative) = memchr::memchr(needle, &bytes[from..]) {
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
    while let Some(relative) = memchr::memchr(needle, &bytes[from..]) {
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

    let broadcast = _mm256_set1_epi8(needle as i8);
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

    let mut chunks = bytes.chunks_exact(32);
    let mut count = 0;
    for chunk in chunks.by_ref() {
        let chunk: &[u8; 32] = chunk.try_into().expect("chunks_exact guarantees width");
        let input = load256(chunk);
        let mut matched = _mm256_setzero_si256();
        for &needle in needles {
            let broadcast = _mm256_set1_epi8(needle as i8);
            matched = _mm256_or_si256(matched, _mm256_cmpeq_epi8(input, broadcast));
        }
        count += _mm256_movemask_epi8(matched).count_ones() as usize;
    }
    count + count_byte_set_scalar(chunks.remainder(), needles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_set_count_matches_scalar_across_chunk_boundaries() {
        let bytes = (0u8..=255).cycle().take(1_037).collect::<Vec<_>>();
        let needles = [b'[', b']', b'{', b'}', b',', b':'];
        assert_eq!(
            count_byte_set(&bytes, &needles),
            count_byte_set_scalar(&bytes, &needles)
        );
    }

    #[test]
    fn single_byte_count_handles_dense_accumulator_boundaries() {
        for len in [0, 31, 32, 127, 128, 8_063, 8_064, 8_065, 65_537] {
            let bytes = vec![b','; len];
            assert_eq!(count_byte(&bytes, b','), len);
            assert_eq!(count_byte(&bytes, b':'), 0);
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
