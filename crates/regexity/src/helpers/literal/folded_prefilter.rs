use alloc::vec::Vec;

use crate::helpers::simd::find_folded_byte_probes;

use super::Prefilter;
use super::prefilter::case_variants;
/// Candidate prefilter for one non-ASCII Unicode simple-fold literal.
#[doc(hidden)]
#[derive(Debug)]
pub struct FoldedPrefilter {
    matcher: FoldedPrefilterMatcher,
}

#[derive(Debug)]
enum FoldedPrefilterMatcher {
    Pair(FoldedBytePair),
    Aho(Prefilter),
}

#[derive(Debug)]
struct FoldedBytePair {
    first: [u8; 3],
    first_len: usize,
    first_offset: usize,
    second: [u8; 3],
    second_len: usize,
    second_offset: usize,
    third: Option<([u8; 3], usize, usize)>,
    span: usize,
}

impl FoldedBytePair {
    fn byte_weight(byte: u8) -> u32 {
        match byte.to_ascii_lowercase() {
            b' ' => 1_800,
            b'e' => 1_270,
            b't' => 910,
            b'a' => 820,
            b'o' => 750,
            b'i' => 700,
            b'n' => 670,
            b's' => 630,
            b'h' => 610,
            b'r' => 600,
            b'd' => 430,
            b'l' => 400,
            b'c' | b'u' => 280,
            b'm' | b'w' => 240,
            b'f' => 220,
            b'g' | b'y' => 200,
            b'p' => 190,
            b'b' => 150,
            b'v' => 98,
            b'k' => 77,
            b'j' | b'x' => 15,
            b'q' => 10,
            b'z' => 7,
            0xC0..=0xF7 => 2_000,
            _ => 20,
        }
    }

    fn new(pattern: &str) -> Option<Self> {
        let mut probes = Vec::<(usize, [u8; 3], usize, u32)>::new();
        let mut offset = 0usize;
        for character in pattern.chars() {
            let mut encodings = Vec::<Vec<u8>>::new();
            for variant in case_variants(character) {
                let mut encoded = [0u8; 4];
                encodings.push(variant.encode_utf8(&mut encoded).as_bytes().to_vec());
            }
            let width = encodings.first()?.len();
            if encodings.iter().any(|encoding| encoding.len() != width) {
                break;
            }
            for byte_offset in 0..width {
                let mut values = encodings
                    .iter()
                    .map(|encoding| encoding[byte_offset])
                    .collect::<Vec<_>>();
                values.sort_unstable();
                values.dedup();
                if values.len() > 3 {
                    continue;
                }
                let mut bytes = [0u8; 3];
                bytes[..values.len()].copy_from_slice(&values);
                let weight = values.iter().map(|&byte| Self::byte_weight(byte)).sum();
                probes.push((offset + byte_offset, bytes, values.len(), weight));
            }
            offset += width;
        }
        let first_index = probes
            .iter()
            .enumerate()
            .min_by_key(|(_, (offset, _, len, weight))| (*weight, *len, *offset))
            .map(|(index, _)| index)?;
        let first = &probes[first_index];
        let (second_index, second) = probes
            .iter()
            .enumerate()
            .filter(|(index, probe)| *index != first_index && probe.1 != first.1)
            .min_by_key(|(_, (offset, _, len, weight))| {
                (
                    *weight,
                    *len,
                    usize::MAX - offset.abs_diff(first.0),
                    *offset,
                )
            })?;
        let third = probes
            .iter()
            .enumerate()
            .filter(|(index, probe)| {
                *index != first_index
                    && *index != second_index
                    && probe.1 != first.1
                    && probe.1 != second.1
            })
            .min_by_key(|(_, (offset, _, len, weight))| {
                let dist = offset.abs_diff(first.0).min(offset.abs_diff(second.0));
                (*weight, *len, usize::MAX - dist, *offset)
            })
            .map(|(_, probe)| (probe.1, probe.2, probe.0));
        let span = first
            .0
            .max(second.0)
            .max(third.map_or(0, |(_, _, offset)| offset))
            + 1;
        Some(Self {
            first: first.1,
            first_len: first.2,
            first_offset: first.0,
            second: second.1,
            second_len: second.2,
            second_offset: second.0,
            third,
            span,
        })
    }

    fn contains(values: [u8; 3], len: usize, byte: u8) -> bool {
        values[..len].contains(&byte)
    }

    fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let starts = bytes.len().checked_sub(self.span)? + 1;
        find_folded_byte_probes(
            bytes,
            from,
            starts,
            (
                (self.first, self.first_len, self.first_offset),
                (self.second, self.second_len, self.second_offset),
                self.third,
            ),
            |candidate| starts_with_utf8_scalar(&bytes[candidate..]),
            || self.find_scalar(bytes, from),
        )
    }

    fn find_scalar(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let mut probe_from = from.checked_add(self.first_offset)?;
        loop {
            let haystack = bytes.get(probe_from..)?;
            let relative = match self.first_len {
                1 => crate::helpers::simd::memchr(self.first[0], haystack),
                2 => crate::helpers::simd::memchr2(self.first[0], self.first[1], haystack),
                _ => crate::helpers::simd::memchr3(
                    self.first[0],
                    self.first[1],
                    self.first[2],
                    haystack,
                ),
            }?;
            let probe = probe_from + relative;
            let start = probe - self.first_offset;
            if start
                .checked_add(self.second_offset)
                .and_then(|offset| bytes.get(offset))
                .is_some_and(|&byte| Self::contains(self.second, self.second_len, byte))
                && self.third.is_none_or(|(values, len, offset)| {
                    start
                        .checked_add(offset)
                        .and_then(|at| bytes.get(at))
                        .is_some_and(|&byte| Self::contains(values, len, byte))
                })
                && starts_with_utf8_scalar(&bytes[start..])
            {
                return Some(start);
            }

            probe_from = probe + 1;
        }
    }
}

#[inline]
fn starts_with_utf8_scalar(bytes: &[u8]) -> bool {
    let Some((&first, rest)) = bytes.split_first() else {
        return false;
    };
    let continuation = |byte: u8| byte & 0xC0 == 0x80;

    match first {
        0x00..=0x7F => true,
        0xC2..=0xDF => rest.first().is_some_and(|&byte| continuation(byte)),
        0xE0 => {
            matches!(rest.first(), Some(0xA0..=0xBF))
                && rest.get(1).is_some_and(|&byte| continuation(byte))
        }
        0xE1..=0xEC | 0xEE..=0xEF => rest
            .get(..2)
            .is_some_and(|tail| tail.iter().all(|&byte| continuation(byte))),
        0xED => {
            matches!(rest.first(), Some(0x80..=0x9F))
                && rest.get(1).is_some_and(|&byte| continuation(byte))
        }
        0xF0 => {
            matches!(rest.first(), Some(0x90..=0xBF))
                && rest
                    .get(1..3)
                    .is_some_and(|tail| tail.iter().all(|&byte| continuation(byte)))
        }
        0xF1..=0xF3 => rest
            .get(..3)
            .is_some_and(|tail| tail.iter().all(|&byte| continuation(byte))),
        0xF4 => {
            matches!(rest.first(), Some(0x80..=0x8F))
                && rest
                    .get(1..3)
                    .is_some_and(|tail| tail.iter().all(|&byte| continuation(byte)))
        }
        _ => false,
    }
}

impl FoldedPrefilter {
    /// Build a fold-complete candidate stream for one literal.
    #[doc(hidden)]
    #[must_use]
    pub fn new(pattern: &str) -> Self {
        let matcher = FoldedBytePair::new(pattern).map_or_else(
            || FoldedPrefilterMatcher::Aho(Prefilter::new(&[pattern], true)),
            FoldedPrefilterMatcher::Pair,
        );
        Self { matcher }
    }

    /// Return the next possible folded-literal start.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        match &self.matcher {
            FoldedPrefilterMatcher::Pair(pair) => pair.find(bytes, from),
            FoldedPrefilterMatcher::Aho(prefilter) => prefilter.find(bytes, from),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::{FoldedPrefilter, FoldedPrefilterMatcher, Prefilter};
    use alloc::vec;
    #[test]
    fn prefilter_unicode_ci_find() {
        let single = FoldedPrefilter::new("Шерлок Холмс");
        let FoldedPrefilterMatcher::Pair(pair) = &single.matcher else {
            panic!("expected folded byte pair");
        };
        assert_eq!(pair.first_offset, 1);
        assert_eq!(&pair.first[..pair.first_len], &[0x88, 0xA8]);
        for needle in ["ШЕРлок", "шерЛОК", "Шерлок"] {
            let haystack = alloc::format!("--{needle} Холмс");
            assert_eq!(single.find(haystack.as_bytes(), 0), Some(2), "{needle}");
        }
        let mut false_candidate =
            vec![0x80; pair.first_offset.max(pair.second_offset).saturating_add(1)];
        false_candidate[pair.first_offset] = pair.first[0];
        false_candidate[pair.second_offset] = pair.second[0];
        false_candidate.extend_from_slice("--ШЕРЛОК ХОЛМС".as_bytes());
        assert_eq!(
            single.find(&false_candidate, 0),
            Some(false_candidate.len() - "ШЕРЛОК ХОЛМС".len())
        );
        let alternate = Prefilter::new(&["Шерлок", "Джон", "Ирен", "инспектор"], true);
        for needle in ["ШЕРлок", "джон", "ИРЕН", "Инспектор"] {
            let haystack = alloc::format!("--{needle}");
            assert_eq!(alternate.find(haystack.as_bytes(), 0), Some(2), "{needle}");
        }
    }

    #[test]
    fn unicode_ci_pair_declines_variable_width_suffix_probes() {
        let prefilter = FoldedPrefilter::new("αβсdef");
        let haystack = b"\xFF--\xCE\x91\xCE\x92\xE1\xB2\x83DEF";
        assert_eq!(prefilter.find(haystack, 0), Some(3));
        assert_eq!(prefilter.find(haystack, 4), None);
        let FoldedPrefilterMatcher::Pair(pair) = &prefilter.matcher else {
            panic!("expected fixed prefix pair");
        };
        assert!(pair.first_offset < 4);
        assert!(pair.second_offset < 4);
    }
}
