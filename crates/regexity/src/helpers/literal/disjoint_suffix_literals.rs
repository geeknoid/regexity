use super::substring::{pair_set_scanner_whole, substring_probe_frequency};
use crate::helpers::simd::{memchr, memchr2};

/// Prepared probes for two literal languages that cannot overlap each other.
#[doc(hidden)]
#[derive(Debug)]
pub struct DisjointSuffixLiterals<'a, const N: usize, const M: usize> {
    first: &'a [u8; N],
    second: &'a [u8; M],
    first_at: usize,
    second_at: usize,
}

impl<'a, const N: usize, const M: usize> DisjointSuffixLiterals<'a, N, M> {
    #[must_use]
    pub const fn new(first: &'a [u8; N], second: &'a [u8; M]) -> Self {
        let mut first_at = 0;
        let mut second_at = 0;
        let mut best = u16::MAX;
        let mut shared = false;
        let mut positions = [usize::MAX; 256];
        let mut other = 0;
        while other < M {
            positions[second[other] as usize] = other;
            other += 1;
        }
        let mut at = 0;
        while at < N {
            let byte = first[at];
            let other = positions[byte as usize];
            if other != usize::MAX {
                let frequency = substring_probe_frequency(byte);
                if frequency <= best {
                    first_at = at;
                    second_at = other;
                    best = frequency;
                    shared = true;
                }
            }
            at += 1;
        }
        if !shared {
            first_at = rarest(first);
            second_at = rarest(second);
        }
        Self {
            first,
            second,
            first_at,
            second_at,
        }
    }

    #[must_use]
    #[inline(never)]
    pub fn count(&self, bytes: &[u8]) -> usize {
        if N == M && N >= 8 {
            let byte = self.first[self.first_at];
            if byte == self.second[self.second_at]
                && self.first.last() != Some(&byte)
                && self.second.last() != Some(&byte)
            {
                return self.count_with_shared_suffix(bytes);
            }
        }
        let first = self.first;
        let second = self.second;
        if N == 0 || M == 0 {
            return count_literal(bytes, first) + count_literal(bytes, second);
        }
        let first_at = self.first_at;
        let second_at = self.second_at;
        let byte = first[first_at];
        if byte != second[second_at] {
            let lead = byte;
            let other = second[second_at];
            let lead_at = first_at;
            let other_at = second_at;
            let mut total = 0;
            let mut from = 0;
            let mut hits = 0usize;
            let mut window = (0, 0);
            while let Some(found) = memchr2(lead, other, &bytes[from..]) {
                let hit = from + found;
                total += if bytes[hit] == lead {
                    occurs(bytes, hit, lead_at, first)
                } else {
                    occurs(bytes, hit, other_at, second)
                };
                hits += 1;
                if hits.is_multiple_of(8) {
                    if hit - window.0 < 1024
                        && total - window.1 <= 2
                        && bytes.len() - hit >= 1024
                        && let Some(pairs) = pair_set_scanner_whole(&[first, second])
                    {
                        // The probe pass already counted starts whose probe
                        // is at or before `hit`.
                        let mut step = |start: usize| {
                            if bytes[start..].starts_with(first) {
                                total += usize::from(start + lead_at > hit);
                                start + N
                            } else if bytes[start..].starts_with(second) {
                                total += usize::from(start + other_at > hit);
                                start + M
                            } else {
                                start + 1
                            }
                        };
                        let mut at = (hit + 1).saturating_sub(lead_at.max(other_at));
                        while let Some(start) = pairs.find(bytes, at) {
                            at = step(start);
                        }
                        // Pair scans omit the tail shorter than the longer literal.
                        at = at.max(bytes.len().saturating_sub(N.max(M)));
                        while at < bytes.len() {
                            at = step(at);
                        }
                        return total;
                    }
                    window = (hit, total);
                }
                from = hit + 1;
            }
            return total;
        }
        let can_bail = first.last() != Some(&byte) && second.last() != Some(&byte);
        let mut total = 0;
        let mut from = 0;
        let mut hits = 0usize;
        let mut window = 0;
        while let Some(found) = memchr(byte, &bytes[from..]) {
            let hit = from + found;
            total += occurs(bytes, hit, first_at, first) + occurs(bytes, hit, second_at, second);
            hits += 1;
            if can_bail && hits.is_multiple_of(8) {
                if hit - window < 1024 && bytes.len() - hit >= 1024 {
                    return total
                        + count_literal(&bytes[(hit + 1).saturating_sub(first_at)..], first)
                        + count_literal(&bytes[(hit + 1).saturating_sub(second_at)..], second);
                }
                window = hit;
            }
            from = hit + 1;
        }
        total
    }

    #[inline]
    fn count_with_shared_suffix(&self, bytes: &[u8]) -> usize {
        let first = self.first;
        let second = self.second;
        let first_at = self.first_at;
        let second_at = self.second_at;
        let byte = first[first_at];
        let mut total = 0;
        let mut from = 0;
        let mut hits = 0usize;
        let mut window = 0;
        while let Some(found) = memchr(byte, &bytes[from..]) {
            let hit = from + found;
            total += occurs(bytes, hit, first_at, first) + occurs(bytes, hit, second_at, second);
            hits += 1;
            if hits.is_multiple_of(8) {
                if hit - window < 1024 && bytes.len() - hit >= 1024 {
                    if total <= 2
                        && let Some(remaining) =
                            count_shared_suffix(bytes, first, second, hit, first_at, second_at)
                    {
                        return total + remaining;
                    }
                    return total
                        + count_literal(&bytes[(hit + 1).saturating_sub(first_at)..], first)
                        + count_literal(&bytes[(hit + 1).saturating_sub(second_at)..], second);
                }
                window = hit;
            }
            from = hit + 1;
        }
        total
    }
}

#[inline(never)]
fn count_shared_suffix(
    bytes: &[u8],
    first: &[u8],
    second: &[u8],
    hit: usize,
    first_at: usize,
    second_at: usize,
) -> Option<usize> {
    if first.len() != second.len() {
        return None;
    }
    let shared = first
        .iter()
        .rev()
        .zip(second.iter().rev())
        .take_while(|(a, b)| a == b)
        .count();
    if shared < 4 {
        return None;
    }
    let before = first.len() - shared;
    let suffix = &first[before..];
    let finder = memchr::memmem::Finder::new(suffix);
    let mut from = (hit + 1)
        .saturating_sub(first_at.max(second_at))
        .checked_add(before)?;
    let mut count = 0usize;
    while let Some(relative) = bytes
        .get(from..)
        .and_then(|remaining| finder.find(remaining))
    {
        let found = from + relative;
        let start = found - before;
        let candidate = &bytes[start..];
        let matched = (candidate.starts_with(first) && start + first_at > hit)
            || (candidate.starts_with(second) && start + second_at > hit);
        if matched {
            count += 1;
            from = found + shared;
        } else {
            from = found + 1;
        }
    }
    Some(count)
}

const fn rarest(literal: &[u8]) -> usize {
    let mut best = u16::MAX;
    let mut offset = 0;
    let mut at = 0;
    while at < literal.len() {
        let frequency = substring_probe_frequency(literal[at]);
        if frequency <= best {
            best = frequency;
            offset = at;
        }
        at += 1;
    }
    offset
}

fn count_literal(bytes: &[u8], literal: &[u8]) -> usize {
    let Some((&suffix, prefix)) = literal.split_last() else {
        return 0;
    };
    memchr::memchr_iter(suffix, bytes)
        .filter(|&end| end >= prefix.len() && bytes[end - prefix.len()..end] == *prefix)
        .count()
}

fn occurs(bytes: &[u8], hit: usize, offset: usize, literal: &[u8]) -> usize {
    usize::from(
        hit >= offset && bytes.get(hit - offset..hit - offset + literal.len()) == Some(literal),
    )
}
