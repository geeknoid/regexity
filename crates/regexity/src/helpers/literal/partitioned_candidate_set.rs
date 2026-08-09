use crate::helpers::RangeScanner;
use alloc::boxed::Box;
use alloc::vec::Vec;
#[derive(Debug)]
struct FixedOffsetLiteral {
    needle: Box<[u8]>,
    offset: usize,
    probe: usize,
}

/// One candidate stream for one-byte leading literals and fixed-offset folded
/// inner literals.
#[doc(hidden)]
#[derive(Debug)]
pub struct PartitionedCandidateSet {
    scanner: RangeScanner,
    short_exact: Box<[u8]>,
    short_folded: Box<[u8]>,
    inner: Vec<FixedOffsetLiteral>,
    max_recovery: usize,
}

impl PartitionedCandidateSet {
    /// Build a recovered-start candidate stream.
    #[doc(hidden)]
    #[must_use]
    pub fn new(short_exact: &[u8], short_folded: &[u8], inner: &[(&str, usize, usize)]) -> Self {
        let inner = inner
            .iter()
            .map(|(needle, offset, probe)| {
                assert!(!needle.is_empty(), "partitioned candidate literal is empty");
                assert!(
                    *probe < needle.len(),
                    "partitioned candidate probe is outside its literal"
                );
                let _ = offset
                    .checked_add(*probe)
                    .expect("partitioned candidate recovery distance overflowed");
                FixedOffsetLiteral {
                    needle: needle.as_bytes().to_vec().into_boxed_slice(),
                    offset: *offset,
                    probe: *probe,
                }
            })
            .collect::<Vec<_>>();
        let mut probes = short_exact.to_vec();
        for &byte in short_folded {
            probes.push(byte.to_ascii_lowercase());
            probes.push(byte.to_ascii_uppercase());
        }
        for literal in &inner {
            let byte = literal.needle[literal.probe];
            probes.push(byte.to_ascii_lowercase());
            probes.push(byte.to_ascii_uppercase());
        }
        probes.sort_unstable();
        probes.dedup();
        let ranges = probes
            .into_iter()
            .map(|byte| (byte, byte))
            .collect::<Vec<_>>();
        let max_recovery = inner
            .iter()
            .map(|literal| {
                literal
                    .offset
                    .checked_add(literal.probe)
                    .expect("validated partitioned candidate recovery distance")
            })
            .max()
            .unwrap_or(0);
        Self {
            scanner: RangeScanner::new(&ranges, false),
            short_exact: short_exact.to_vec().into_boxed_slice(),
            short_folded: short_folded.to_vec().into_boxed_slice(),
            inner,
            max_recovery,
        }
    }

    /// Return the earliest possible match start at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let mut at = from;
        let mut best: Option<usize> = None;
        while let Some(probe_at) = self.scanner.find(bytes, at) {
            if best.is_some_and(|start| probe_at > start.saturating_add(self.max_recovery)) {
                break;
            }
            let byte = bytes[probe_at];
            let short_matches = match self.short_exact.as_ref() {
                [] => false,
                [candidate] => *candidate == byte,
                candidates => candidates.contains(&byte),
            } || match self.short_folded.as_ref() {
                [] => false,
                [candidate] => candidate.eq_ignore_ascii_case(&byte),
                candidates => candidates
                    .iter()
                    .any(|candidate| candidate.eq_ignore_ascii_case(&byte)),
            };
            if short_matches {
                best = Some(best.map_or(probe_at, |current| current.min(probe_at)));
            }
            let recover = |literal: &FixedOffsetLiteral| {
                if !literal.needle[literal.probe].eq_ignore_ascii_case(&byte) {
                    return None;
                }
                let literal_at = probe_at.checked_sub(literal.probe)?;
                let end = literal_at.checked_add(literal.needle.len())?;
                if end <= bytes.len()
                    && bytes[literal_at..end].eq_ignore_ascii_case(&literal.needle)
                    && let Some(start) = literal_at.checked_sub(literal.offset)
                    && start >= from
                {
                    Some(start)
                } else {
                    None
                }
            };
            match self.inner.as_slice() {
                [] => {}
                [literal] => {
                    if let Some(start) = recover(literal) {
                        best = Some(best.map_or(start, |current: usize| current.min(start)));
                    }
                }
                literals => {
                    for literal in literals {
                        if let Some(start) = recover(literal) {
                            best = Some(best.map_or(start, |current: usize| current.min(start)));
                        }
                    }
                }
            }
            if best == Some(from) {
                break;
            }
            at = probe_at + 1;
        }
        best
    }
}
#[cfg(test)]
mod tests {
    use super::PartitionedCandidateSet;
    #[test]
    fn partitioned_candidates_order_by_recovered_start() {
        let candidates = PartitionedCandidateSet::new(b"A", b"", &[("nral", 36, 3)]);
        let mut bytes = vec![b'x'; 48];
        bytes[20] = b'A';
        bytes[36..40].copy_from_slice(b"NRAL");

        assert_eq!(candidates.find(&bytes, 0), Some(0));
        assert_eq!(candidates.find(&bytes, 1), Some(20));
    }

    #[test]
    fn partitioned_candidates_preserve_folding_and_arbitrary_bytes() {
        let candidates = PartitionedCandidateSet::new(b"A", b"q", &[("nral", 4, 1)]);
        assert_eq!(candidates.find(b"\xffq", 0), Some(1));
        assert_eq!(candidates.find(b"\xffa", 0), None);
        assert_eq!(candidates.find(b"xxxxNRAL", 0), Some(0));
    }

    #[test]
    fn partitioned_candidates_keep_from_as_a_recovered_start_floor() {
        let candidates = PartitionedCandidateSet::new(b"A", b"", &[("token", 4, 4)]);
        assert_eq!(candidates.find(b"xxxxTOKEN", 0), Some(0));
        assert_eq!(candidates.find(b"xxxxTOKEN", 1), None);
    }
}
