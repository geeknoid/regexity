use core::mem;

use super::literal_set::{
    LiteralCursor, count_literal_streams, literal_probe_frequency, short_prefix_matches,
};
use alloc::vec::Vec;
/// A small exact literal set counted through monotonic per-literal probe streams.
#[doc(hidden)]
#[derive(Debug)]
pub struct MergedLiteralSet {
    finders: Vec<memchr::memmem::Finder<'static>>,
    min_len: usize,
    /// The distinct first bytes of the literals, repeated to fill three, when
    /// there are one to three.
    leads: Option<[u8; 3]>,
}

impl MergedLiteralSet {
    /// Build a preference-ordered exact literal set.
    #[must_use]
    pub fn new(patterns: &[&str]) -> Self {
        assert!(
            patterns.iter().all(|pattern| !pattern.is_empty()),
            "merged literal sets require non-empty patterns"
        );
        let mut leads = Vec::new();
        for pattern in patterns {
            let lead = pattern.as_bytes()[0];
            if !leads.contains(&lead) {
                leads.push(lead);
            }
        }
        let leads = (1..=3)
            .contains(&leads.len())
            .then(|| [0, 1, 2].map(|i| leads[i.min(leads.len() - 1)]));
        Self {
            leads,
            finders: patterns
                .iter()
                .map(|pattern| memchr::memmem::Finder::new(pattern.as_bytes()).into_owned())
                .collect(),
            min_len: patterns
                .iter()
                .map(|pattern| pattern.len())
                .min()
                .unwrap_or(usize::MAX),
        }
    }

    /// Count leftmost-first, non-overlapping matches.
    #[inline(never)]
    #[must_use]
    pub fn count(&self, bytes: &[u8]) -> usize {
        if bytes.len() < self.min_len {
            return 0;
        }
        let Some(leads) = self.leads else {
            return self.count_streams(bytes);
        };
        let (count, rest) = self.count_by_leads(leads, bytes);
        count + rest.map_or(0, |from| self.count_streams(&bytes[from..]))
    }

    /// Count by visiting the first bytes of the literals in one scan, and
    /// stop at the unmatched rest once failed candidates turn dense.
    fn count_by_leads(&self, [a, b, c]: [u8; 3], bytes: &[u8]) -> (usize, Option<usize>) {
        const MIN_MISSES: usize = 16;
        const MIN_BYTES_PER_MISS: usize = 64;
        let mut count = 0;
        let mut misses = 0;
        let mut from = 0;
        while let Some(found) = bytes
            .get(from..)
            .and_then(|rest| crate::helpers::simd::memchr3(a, b, c, rest))
        {
            let start = from + found;
            let rest = &bytes[start..];
            if let Some(finder) = self
                .finders
                .iter()
                .find(|finder| short_prefix_matches(rest, finder.needle()))
            {
                count += 1;
                from = start + finder.needle().len();
                continue;
            }
            misses += 1;
            from = start + 1;
            if misses >= MIN_MISSES && start < misses * MIN_BYTES_PER_MISS {
                return (count, Some(from));
            }
        }
        (count, None)
    }

    fn count_streams(&self, bytes: &[u8]) -> usize {
        if bytes.len() < self.min_len {
            return 0;
        }
        let sample = &bytes[..bytes.len().min(512)];
        let mut frequencies = [0u16; 256];
        for &byte in sample {
            frequencies[byte as usize] += 1;
        }
        let mut cursors = self
            .finders
            .iter()
            .map(|finder| {
                let probe = sampled_literal_probe(finder.needle(), &frequencies)
                    .filter(|(_, _, candidates)| *candidates < 5)
                    .map(|(byte, offset, _)| (byte, offset));
                let mut cursor = LiteralCursor::new(probe);
                cursor.next = cursor.find(finder, bytes, 0);
                cursor
            })
            .collect::<Vec<_>>();
        count_literal_streams(&self.finders, bytes, &mut cursors)
    }
}

fn sampled_literal_probe(needle: &[u8], frequencies: &[u16; 256]) -> Option<(u8, usize, usize)> {
    let mut seen = [false; 256];
    let mut best = None;
    for (offset, &byte) in needle.iter().enumerate() {
        if mem::replace(&mut seen[byte as usize], true) {
            continue;
        }
        let candidates = usize::from(frequencies[byte as usize].min(5));
        let key = (candidates, literal_probe_frequency(byte), offset);
        if best.is_none_or(|(_, best_offset, best_candidates)| {
            key < (
                best_candidates,
                literal_probe_frequency(needle[best_offset]),
                best_offset,
            )
        }) {
            best = Some((byte, offset, candidates));
        }
    }
    best
}
#[cfg(test)]
mod tests {
    use super::MergedLiteralSet;
    #[test]
    fn merged_literal_counts_preserve_priority_overlaps_and_invalid_bytes() {
        let set = MergedLiteralSet::new(&["аб", "абв", "бв", "猫", "猫咪"]);
        let mut bytes = vec![0xFF, 0x80];
        bytes.extend_from_slice("абв猫咪аб".as_bytes());
        assert_eq!(set.count(&bytes), 3);

        let prefixed = MergedLiteralSet::new(&["猫", "猫咪", "咪", "犬", "鸟"]);
        assert_eq!(prefixed.count("猫咪".as_bytes()), 2);

        let duplicate = MergedLiteralSet::new(&["猫", "猫", "猫咪", "咪", "犬猫"]);
        assert_eq!(duplicate.count("猫咪".as_bytes()), 2);
    }

    #[test]
    fn lead_scans_match_streams_through_dense_failed_candidates() {
        let patterns = ["ab", "abc", "c", "bca"];
        let set = MergedLiteralSet::new(&patterns);
        assert!(set.leads.is_some());
        let reference = aho_corasick::AhoCorasick::builder()
            .match_kind(aho_corasick::MatchKind::LeftmostFirst)
            .build(patterns)
            .expect("test fixture must compile or produce the expected match");
        let mut haystack = "a".repeat(40);
        haystack.push_str("abcabca-bcab-c");
        haystack.push_str(&"ax".repeat(200));
        haystack.push_str("abcbcabc");
        for start in 0..haystack.len() {
            let bytes = &haystack.as_bytes()[start..];
            assert_eq!(
                set.count(bytes),
                reference.find_iter(bytes).count(),
                "{start}"
            );
            assert_eq!(set.count_streams(bytes), reference.find_iter(bytes).count());
        }
    }
}
