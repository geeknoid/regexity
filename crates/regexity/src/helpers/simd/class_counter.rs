//! Counting the characters of one class in UTF-8 text.

#[cfg(target_arch = "x86_64")]
use super::backend::{Backend, load128, load256, select_backend};
use super::byte_class::{ByteClass, Few};
use crate::helpers::decode_char;

/// The first lead byte of a well-formed character outside ASCII.
const FIRST_LEAD: u8 = 0xC2;

/// Verdicts for the characters outside ASCII, by their first two bytes.
///
/// Row `lead - 0xC2` holds two masks over the low six bits of the second
/// byte. The first marks the pairs whose every character is a member, and the
/// second marks the pairs that hold members and non-members alike, which only
/// a decode can tell apart. A pair in neither mask holds no member.
pub type LeadPairs = [[u64; 2]; 51];

/// Which characters outside ASCII a [`ClassCounter`] class holds.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NonAsciiMembers {
    /// None of them.
    None,
    /// Every one of them.
    All,
    /// The ones these verdicts accept. The slice holds, for each mixed pair
    /// of a three-byte lead in byte order, the members by the low six bits of
    /// their third byte, or is empty. The test passed to
    /// [`ClassCounter::count`] decides every other mixed pair.
    Some(&'static LeadPairs, &'static [u64]),
}

/// A compile-time classifier that counts the characters of one class.
///
/// ASCII membership comes from a 128-bit mask, which a vector backend tests
/// for 32 bytes at once with two nibble lookups. A character outside ASCII is
/// counted at its lead byte, so a block boundary inside one never counts it
/// twice, and only a class that holds some of them decodes it.
#[doc(hidden)]
#[derive(Debug)]
pub struct ClassCounter {
    ascii: ByteClass,
    /// For each low nibble of a lead byte, the bits of [`LEAD_NIBBLE_BITS`]
    /// whose leads need their second byte (low half) or start only members
    /// (high half). A lead with neither bit starts no member.
    leads: [u8; 16],
    /// For each three-byte lead, by its low nibble, the index of its first
    /// mixed pair in the third-byte masks.
    thirds: [u16; 16],
    /// The ASCII members and the leads that start any member, when they are
    /// at most three bytes.
    starts: Few,
    /// The low six bits of the second bytes, and then of the third bytes,
    /// that can follow a lead in a member, with every bit set where any byte
    /// can. A start whose next two bytes miss these starts no member.
    follows: [u64; 2],
    non_ascii: NonAsciiMembers,
}

/// For each high nibble of a lead byte, the two bits that
/// [`ClassCounter::leads`] uses for it. A byte below `0xC0` maps to none, so
/// it is never taken for a lead.
#[cfg(target_arch = "x86_64")]
const LEAD_NIBBLE_BITS: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x11, 0x22, 0x44, 0x88];

/// The second bytes that can follow `lead` in well-formed UTF-8, by their low
/// six bits.
const fn valid_seconds(lead: u8) -> u64 {
    match lead {
        0xE0 => !0 << 0x20,
        0xED => !(!0 << 0x20),
        0xF0 => !0 << 0x10,
        0xF4 => !(!0 << 0x10),
        _ => !0,
    }
}
impl ClassCounter {
    /// Build the classifier for the ASCII members in `ascii`, bit `b` for byte
    /// `b`, and the given treatment of every other character.
    #[must_use]
    pub const fn new(ascii: u128, non_ascii: NonAsciiMembers) -> Self {
        let mut leads = [0; 16];
        let mut thirds = [0; 16];
        let mut starts = [false; 256];
        let mut byte = 0;
        while byte < 256 {
            starts[byte] = if byte < 0x80 {
                (ascii >> byte) & 1 != 0
            } else {
                matches!(non_ascii, NonAsciiMembers::All) && byte >= FIRST_LEAD as usize
            };
            byte += 1;
        }
        if let NonAsciiMembers::Some(pairs, _) = non_ascii {
            let mut row = 0;
            let mut mixed_three_byte = 0;
            while row < pairs.len() {
                let lead = FIRST_LEAD + row as u8;
                let [member, mixed] = pairs[row];
                let bit = 1 << ((lead >> 4) - 0xC);
                if mixed == 0 && member == valid_seconds(lead) {
                    leads[(lead & 15) as usize] |= bit << 4;
                } else if member | mixed != 0 {
                    leads[(lead & 15) as usize] |= bit;
                }
                starts[lead as usize] = member | mixed != 0;
                if lead & 0xF0 == 0xE0 {
                    thirds[(lead & 15) as usize] = mixed_three_byte;
                    mixed_three_byte += mixed.count_ones() as u16;
                }
                row += 1;
            }
        }
        let starts = Few::new(&starts, true);
        Self {
            ascii: ByteClass::new(ascii, 0),
            leads,
            thirds,
            starts,
            follows: Self::follows(non_ascii, &thirds),
            non_ascii,
        }
    }

    /// The masks of [`Self::follows`].
    const fn follows(non_ascii: NonAsciiMembers, thirds: &[u16; 16]) -> [u64; 2] {
        let NonAsciiMembers::Some(pairs, masks) = non_ascii else {
            return [!0; 2];
        };
        let mut follows = [0; 2];
        let mut row = 0;
        while row < pairs.len() {
            let lead = FIRST_LEAD + row as u8;
            let [member, mixed] = pairs[row];
            follows[0] |= member | mixed;
            let first = thirds[(lead & 15) as usize] as usize;
            let last = first + mixed.count_ones() as usize;
            if member | mixed != 0 && (lead & 0xF0 != 0xE0 || member != 0 || last > masks.len()) {
                follows[1] = !0;
            } else {
                let mut index = first;
                while index < last {
                    follows[1] |= masks[index];
                    index += 1;
                }
            }
            row += 1;
        }
        follows
    }

    /// Count the characters of `bytes`, which must be UTF-8, that belong to
    /// the class. `test` decides the characters outside ASCII when the class
    /// holds only some of them, and is not called otherwise.
    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8], test: impl Fn(char) -> bool) -> usize {
        if !self.starts.is_many() {
            return self.count_sparse(bytes, &test);
        }
        self.count_dense(bytes, &test)
    }

    /// Hop between the bytes that start members, and count the rest densely
    /// once they come closer than [`Self::MIN_SPARSE_GAP`] bytes apart on
    /// average.
    fn count_sparse(&self, bytes: &[u8], test: &impl Fn(char) -> bool) -> usize {
        const WINDOW: usize = 16;
        #[cfg(target_arch = "x86_64")]
        if bytes.len() >= 32
            && let Some(starts) = self.starts.filled()
            && select_backend() == Backend::Avx2
        {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { self.count_sparse_avx2(starts, bytes, test) };
        }
        let mut count = 0;
        let mut at = 0;
        let mut window_start = 0;
        let mut hits = 0;
        loop {
            let found = self.starts.find(bytes, at);
            if found == bytes.len() {
                return count;
            }
            count += usize::from(self.starts_member(bytes, found, test));
            at = found + 1;
            hits += 1;
            if hits == WINDOW {
                if found - window_start < WINDOW * Self::MIN_SPARSE_GAP {
                    return count + self.count_dense(&bytes[at..], test);
                }
                window_start = found;
                hits = 0;
            }
        }
    }

    /// The mean gap between member starts below which a vector step per block
    /// beats a search per start.
    const MIN_SPARSE_GAP: usize = 32;

    #[expect(
        clippy::multiple_unsafe_ops_per_block,
        reason = "the vector operations share the block's documented CPU-feature and readable-window proof"
    )]
    fn count_dense(&self, bytes: &[u8], test: &impl Fn(char) -> bool) -> usize {
        #[cfg(target_arch = "x86_64")]
        if bytes.len() >= Self::MIN_VECTOR_LEN && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe {
                match self.non_ascii {
                    NonAsciiMembers::None => self.count_avx2::<false, false>(bytes, test),
                    NonAsciiMembers::All => self.count_avx2::<true, false>(bytes, test),
                    NonAsciiMembers::Some(..) => self.count_avx2::<false, true>(bytes, test),
                }
            };
        }
        self.count_scalar(bytes, 0, test)
    }

    /// The shortest input that a vector step, over a zero-padded copy when
    /// shorter than one block, counts faster than the scalar loop.
    const MIN_VECTOR_LEN: usize = 8;

    /// Whether the character whose lead byte is at `at` is a member.
    #[inline]
    fn wide_member(&self, bytes: &[u8], at: usize, test: &impl Fn(char) -> bool) -> bool {
        match self.non_ascii {
            NonAsciiMembers::None => false,
            NonAsciiMembers::All => true,
            NonAsciiMembers::Some(pairs, masks) => {
                let lead = bytes[at];
                if let Some([member, mixed]) = pairs.get(usize::from(lead.wrapping_sub(FIRST_LEAD)))
                    && let Some(&second) = bytes.get(at + 1)
                {
                    let bit = 1u64 << (second & 0x3F);
                    if member & bit != 0 {
                        return true;
                    }
                    if mixed & bit == 0 {
                        return false;
                    }
                    if lead & 0xF0 == 0xE0 {
                        let index = usize::from(self.thirds[usize::from(lead & 15)])
                            + (mixed & (bit - 1)).count_ones() as usize;
                        if let Some(mask) = masks.get(index)
                            && let Some(&third) = bytes.get(at + 2)
                        {
                            return mask & (1 << (third & 0x3F)) != 0;
                        }
                    }
                }
                test(decode_char(bytes, at).0)
            }
        }
    }

    /// Whether the start found at `at` begins a member, rejecting a lead
    /// whose next two bytes follow no member before any table walk.
    #[inline]
    fn starts_member(&self, bytes: &[u8], at: usize, test: &impl Fn(char) -> bool) -> bool {
        if let Some(&[lead, second, third]) = bytes.get(at..at + 3) {
            if lead.is_ascii() {
                return true;
            }
            if (self.follows[0] >> (second & 0x3F)) & (self.follows[1] >> (third & 0x3F)) & 1 == 0 {
                return false;
            }
        } else if bytes[at].is_ascii() {
            return true;
        }
        self.wide_member(bytes, at, test)
    }

    /// Count from `from`, skipping the continuation bytes of a character whose
    /// lead byte lies before it.
    fn count_scalar(&self, bytes: &[u8], from: usize, test: &impl Fn(char) -> bool) -> usize {
        let mut count = 0;
        for (at, &byte) in bytes.iter().enumerate().skip(from) {
            if byte.is_ascii() {
                count += usize::from(self.ascii.contains(byte));
            } else if byte >= 0xC0 {
                count += usize::from(self.wide_member(bytes, at, test));
            }
        }
        count
    }

    /// Compare each block against the bytes that start members, and decide
    /// each hit in place.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn count_sparse_avx2(
        &self,
        [a, b, c]: [u8; 3],
        bytes: &[u8],
        test: &impl Fn(char) -> bool,
    ) -> usize {
        use core::arch::x86_64::*;

        // Each group of four blocks earns this many hits of budget, and the
        // first group with hits past a window of groups settles the window:
        // the dense count takes over from it if the window overspent.
        const GROUP_BUDGET: usize = 4 * 32 / ClassCounter::MIN_SPARSE_GAP;
        const WINDOW_GROUPS: usize = 8;
        const SLACK: usize = 2 * GROUP_BUDGET;
        let starts = [a, b, c].map(|start| _mm256_set1_epi8((start).cast_signed()));
        let found = |block: &[u8; 32]| {
            let input = load256(block);
            _mm256_or_si256(
                _mm256_or_si256(
                    _mm256_cmpeq_epi8(input, starts[0]),
                    _mm256_cmpeq_epi8(input, starts[1]),
                ),
                _mm256_cmpeq_epi8(input, starts[2]),
            )
        };
        let mask = |found: __m256i| u64::from((_mm256_movemask_epi8(found)).cast_unsigned());
        let (blocks, _) = bytes.as_chunks::<32>();
        let (groups, rest) = blocks.as_chunks::<4>();
        let mut count = 0;
        let mut window_start = 0;
        let mut window_spent = 0;
        for (group_index, group) in groups.iter().enumerate() {
            let found = group.each_ref().map(found);
            let any = _mm256_or_si256(
                _mm256_or_si256(found[0], found[1]),
                _mm256_or_si256(found[2], found[3]),
            );
            if _mm256_movemask_epi8(any) == 0 {
                continue;
            }
            let halves = [
                mask(found[0]) | mask(found[1]) << 32,
                mask(found[2]) | mask(found[3]) << 32,
            ];
            window_spent += (halves[0].count_ones() + halves[1].count_ones()) as usize;
            if group_index >= window_start + WINDOW_GROUPS {
                if window_spent > (group_index + 1 - window_start) * GROUP_BUDGET + SLACK {
                    return count + self.count_dense(&bytes[group_index * 4 * 32..], test);
                }
                window_start = group_index + 1;
                window_spent = 0;
            }
            for (half, mut hits) in halves.into_iter().enumerate() {
                let base = (group_index * 2 + half) * 64;
                while hits != 0 {
                    let at = base + hits.trailing_zeros() as usize;
                    hits &= hits - 1;
                    count += usize::from(self.starts_member(bytes, at, test));
                }
            }
        }
        for (lane, block) in rest.iter().enumerate() {
            let mut hits = mask(found(block));
            let base = (groups.len() * 4 + lane) * 32;
            while hits != 0 {
                let at = base + hits.trailing_zeros() as usize;
                hits &= hits - 1;
                count += usize::from(self.starts_member(bytes, at, test));
            }
        }
        count + self.count_scalar(bytes, blocks.len() * 32, test)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn count_avx2<const ALL: bool, const SOME: bool>(
        &self,
        bytes: &[u8],
        test: &impl Fn(char) -> bool,
    ) -> usize {
        use core::arch::x86_64::*;

        let (lo, hi) = self.ascii.nibbles();
        let lo = _mm256_broadcastsi128_si256(load128(lo));
        let hi = _mm256_broadcastsi128_si256(load128(hi));
        let lead_lo = _mm256_broadcastsi128_si256(load128(&self.leads));
        let lead_hi = _mm256_broadcastsi128_si256(load128(&LEAD_NIBBLE_BITS));
        let check_bits = _mm256_set1_epi8(0x0F);
        let nibble = _mm256_set1_epi8(15);
        let zero = _mm256_setzero_si256();
        // Lead bytes are 0xC0..=0xFF, the only signed bytes above 0xBF that
        // also have their top bit set.
        let last_continuation = _mm256_set1_epi8((0xBF_u8).cast_signed());
        let one = _mm256_set1_epi8(1);
        // The high table is zero for a high nibble of 8 or more, so the low
        // lookup needs no mask, and a byte outside ASCII counts zero here.
        let ascii_members = |input: __m256i| {
            let high =
                _mm256_shuffle_epi8(hi, _mm256_and_si256(_mm256_srli_epi16(input, 4), nibble));
            _mm256_min_epu8(_mm256_and_si256(_mm256_shuffle_epi8(lo, input), high), one)
        };
        // Count the characters outside ASCII that start in the chunk at `index`.
        let wide_members = |index: usize, input: __m256i| {
            let wide = (_mm256_movemask_epi8(input)).cast_unsigned();
            if wide == 0 {
                return 0;
            }
            if ALL {
                let leads = (_mm256_movemask_epi8(_mm256_cmpgt_epi8(input, last_continuation)))
                    .cast_unsigned()
                    & wide;
                return leads.count_ones() as usize;
            }
            let low_nibbles = _mm256_and_si256(input, nibble);
            let high_nibbles = _mm256_and_si256(_mm256_srli_epi16(input, 4), nibble);
            let kinds = _mm256_and_si256(
                _mm256_shuffle_epi8(lead_lo, low_nibbles),
                _mm256_shuffle_epi8(lead_hi, high_nibbles),
            );
            let checked = _mm256_and_si256(kinds, check_bits);
            let members = _mm256_andnot_si256(check_bits, kinds);
            let mut count = (!_mm256_movemask_epi8(_mm256_cmpeq_epi8(members, zero)))
                .cast_unsigned()
                .count_ones() as usize;
            let mut leads =
                (!_mm256_movemask_epi8(_mm256_cmpeq_epi8(checked, zero))).cast_unsigned();
            while leads != 0 {
                let at = index * 32 + leads.trailing_zeros() as usize;
                leads &= leads - 1;
                count += usize::from(self.wide_member(bytes, at, test));
            }
            count
        };
        if bytes.len() < 32 {
            let mut block = [0; 32];
            block[..bytes.len()].copy_from_slice(bytes);
            let input = load256(&block);
            // The padding is ASCII, so only the ASCII members need the mask.
            let outside = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(ascii_members(input), zero)))
                .cast_unsigned();
            let mut count = (!outside & ((1 << bytes.len()) - 1)).count_ones() as usize;
            if ALL || SOME {
                count += wide_members(0, input);
            }
            return count;
        }
        let (blocks, _) = bytes.as_chunks::<32>();
        let (groups, rest) = blocks.as_chunks::<4>();
        let mut count = 0usize;
        let mut totals = zero;
        // Each byte lane gains at most one per chunk, so 63 groups of four
        // chunks fit in a byte before the lanes fold into the totals.
        for (run, groups) in groups.chunks(63).enumerate() {
            let mut byte_counts = zero;
            for (offset, group) in groups.iter().enumerate() {
                let inputs = group.each_ref().map(|block| load256(block));
                for input in inputs {
                    byte_counts = _mm256_add_epi8(byte_counts, ascii_members(input));
                }
                if ALL || SOME {
                    let any = _mm256_or_si256(
                        _mm256_or_si256(inputs[0], inputs[1]),
                        _mm256_or_si256(inputs[2], inputs[3]),
                    );
                    if _mm256_movemask_epi8(any) != 0 {
                        let first = (run * 63 + offset) * 4;
                        for (lane, input) in inputs.into_iter().enumerate() {
                            count += wide_members(first + lane, input);
                        }
                    }
                }
            }
            totals = _mm256_add_epi64(totals, _mm256_sad_epu8(byte_counts, zero));
        }
        let mut byte_counts = zero;
        for (lane, block) in rest.iter().enumerate() {
            let input = load256(block);
            byte_counts = _mm256_add_epi8(byte_counts, ascii_members(input));
            if ALL || SOME {
                count += wide_members(groups.len() * 4 + lane, input);
            }
        }
        totals = _mm256_add_epi64(totals, _mm256_sad_epu8(byte_counts, zero));
        let mut lanes = [0u64; 4];
        // SAFETY: `lanes` provides the 32 writable bytes required by the store.
        unsafe { _mm256_storeu_si256(lanes.as_mut_ptr().cast(), totals) };
        count += lanes.iter().sum::<u64>() as usize;
        count + self.count_scalar(bytes, blocks.len() * 32, test)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expected(text: &str, ascii: u128, predicate: impl Fn(char) -> bool) -> usize {
        text.chars()
            .filter(|&ch| {
                if ch.is_ascii() {
                    (ascii >> (ch as u32)) & 1 != 0
                } else {
                    predicate(ch)
                }
            })
            .count()
    }

    /// Every pair mixed, so every character outside ASCII reaches the test.
    static UNDECIDED: LeadPairs = [[0, u64::MAX]; 51];
    /// `é` (C3 A9) decided as a member, the E2 80 block that holds U+2028
    /// left to the test, and every other pair decided as a non-member.
    static DECIDED: LeadPairs = {
        let mut pairs = [[0; 2]; 51];
        pairs[0xC3 - 0xC2][0] = 1 << (0xA9 & 0x3F);
        pairs[0xE2 - 0xC2][1] = 1 << (0x80 & 0x3F);
        pairs
    };
    /// U+2028 (E2 80 A8) decided as the only member of the E2 80 block that
    /// [`DECIDED`] leaves mixed.
    static LINE_SEPARATOR: [u64; 1] = [1 << (0xA8 & 0x3F)];
    /// Every character led by C3 or F0 decided as a member, so the vector
    /// path counts them at their lead alone, and the E2 80 block left to the
    /// test.
    static WHOLE_ROWS: LeadPairs = {
        let mut pairs = [[0; 2]; 51];
        pairs[0xC3 - 0xC2][0] = valid_seconds(0xC3);
        pairs[0xF0 - 0xC2][0] = valid_seconds(0xF0);
        pairs[0xE2 - 0xC2][1] = 1 << (0x80 & 0x3F);
        pairs
    };

    #[test]
    fn counts_match_a_character_oracle_across_block_boundaries() {
        let ascii = (0u8..128)
            .filter(|byte| !byte.is_ascii_lowercase() && *byte != b' ')
            .fold(0u128, |mask, byte| mask | (1 << byte));
        let samples = [
            "a",
            "Z",
            " ",
            "\u{e9}",
            "\u{2028}",
            "\u{2029}",
            "\u{2014}",
            "\u{1f980}",
            "\n",
            "\u{7f}",
            "~",
        ];
        let mut state = 0x9e37_79b9_u32;
        for len in [0, 1, 8, 17, 31, 32, 33, 63, 64, 65, 200] {
            for _ in 0..40 {
                let mut text = String::new();
                while text.len() < len {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    text.push_str(samples[state as usize % samples.len()]);
                }
                let wide = |ch: char| ch == '\u{2028}' || ch == '\u{e9}';
                let rows = |ch: char| {
                    ch == '\u{2028}'
                        || ('\u{c0}'..='\u{ff}').contains(&ch)
                        || ('\u{10000}'..='\u{3ffff}').contains(&ch)
                };
                for (non_ascii, test) in [
                    (NonAsciiMembers::None, &(|_| false) as &dyn Fn(char) -> bool),
                    (NonAsciiMembers::All, &|_| true),
                    (NonAsciiMembers::Some(&UNDECIDED, &[]), &wide),
                    (NonAsciiMembers::Some(&DECIDED, &[]), &wide),
                    (NonAsciiMembers::Some(&WHOLE_ROWS, &[]), &rows),
                ] {
                    let counter = ClassCounter::new(ascii, non_ascii);
                    let want = expected(&text, ascii, test);
                    assert_eq!(counter.count(text.as_bytes(), test), want, "{text:?}");
                    assert_eq!(counter.count_scalar(text.as_bytes(), 0, &test), want);
                }
                // The third-byte mask settles the mixed block, so the test
                // is never asked.
                let counter =
                    ClassCounter::new(ascii, NonAsciiMembers::Some(&DECIDED, &LINE_SEPARATOR));
                let want = expected(&text, ascii, wide);
                assert_eq!(counter.count(text.as_bytes(), |_| false), want, "{text:?}");
                assert_eq!(counter.count_scalar(text.as_bytes(), 0, &|_| false), want);
            }
        }
    }

    #[test]
    fn sparse_starts_match_the_oracle_as_they_turn_dense() {
        let ascii = 1 << b'\'';
        let wide = |ch: char| ch == '\u{2028}' || ch == '\u{e9}';
        // The third-byte masks settle the E2 80 block in the first, and the
        // test settles it in the second.
        let counters = [
            ClassCounter::new(ascii, NonAsciiMembers::Some(&DECIDED, &LINE_SEPARATOR)),
            ClassCounter::new(ascii, NonAsciiMembers::Some(&DECIDED, &[])),
        ];
        assert!(counters.iter().all(|counter| !counter.starts.is_many()));
        let samples = [
            "'",
            "\u{e9}",
            "\u{2028}",
            "\u{2014}",
            "a",
            "\u{fc}",
            "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx",
        ];
        let mut state = 0x2545_f491_u32;
        for len in [0, 5, 40, 300, 1_500, 4_000] {
            for _ in 0..20 {
                let mut text = String::new();
                // A rate that shifts with the length gives sparse and dense
                // stretches in one text.
                while text.len() < len {
                    state ^= state << 13;
                    state ^= state >> 17;
                    state ^= state << 5;
                    let pick = state as usize % samples.len();
                    let pick = if text.len() * 2 < len { pick } else { pick % 4 };
                    text.push_str(samples[pick]);
                }
                let want = expected(&text, ascii, wide);
                assert_eq!(
                    counters[0].count(text.as_bytes(), |_| false),
                    want,
                    "{text:?}"
                );
                assert_eq!(counters[1].count(text.as_bytes(), wide), want, "{text:?}");
            }
        }
    }

    #[test]
    fn every_ascii_byte_is_classified_exactly() {
        for member in 0u8..128 {
            let counter = ClassCounter::new(1 << member, NonAsciiMembers::None);
            for byte in 0u8..128 {
                let text = vec![byte; 64];
                let want = if byte == member { 64 } else { 0 };
                assert_eq!(counter.count(&text, |_| false), want, "{member} {byte}");
            }
        }
    }
}
