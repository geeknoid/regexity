use core::ops::ControlFlow;

use super::literal_probe_frequency;

/// Up to three raw bytes, one of which every literal carries at `offset`.
///
/// Visiting the probe hits in order visits every possible match start in order,
/// so a literal-set search can hop between `memchr` hits instead of scanning.
#[derive(Debug, Clone, Copy)]
pub(crate) struct RareProbe {
    offset: usize,
    bytes: [u8; 3],
    len: u8,
    following: [[[u8; 3]; 2]; 3],
    following_lens: [[u8; 2]; 3],
}

impl RareProbe {
    /// The highest summed byte frequency worth probing before a SIMD scan.
    const MAX_FREQUENCY: u32 = 600;

    /// Pick the offset below the shortest literal whose byte set is smallest in
    /// summed frequency, provided it has at most three bytes. Unless `exact`,
    /// both ASCII cases of each byte join the set.
    pub(crate) fn new<L: AsRef<[u8]>>(literals: &[L], exact: bool) -> Option<Self> {
        let min_len = literals
            .iter()
            .map(|literal| literal.as_ref().len())
            .min()?;
        let mut best: Option<(u32, Self)> = None;
        for offset in 0..min_len {
            let mut bytes = [0u8; 3];
            let mut len = 0usize;
            let mut fits = true;
            'literals: for literal in literals {
                let byte = literal.as_ref()[offset];
                let pair = if exact {
                    [byte, byte]
                } else {
                    [byte.to_ascii_lowercase(), byte.to_ascii_uppercase()]
                };
                for candidate in pair {
                    if bytes[..len].contains(&candidate) {
                        continue;
                    }
                    if len == bytes.len() {
                        fits = false;
                        break 'literals;
                    }
                    bytes[len] = candidate;
                    len += 1;
                }
            }
            if !fits {
                continue;
            }
            let score = bytes[..len]
                .iter()
                .map(|&byte| u32::from(literal_probe_frequency(byte)))
                .sum::<u32>();
            if score <= Self::MAX_FREQUENCY && best.is_none_or(|(best_score, _)| score < best_score)
            {
                best = Some((
                    score,
                    Self {
                        offset,
                        bytes,
                        len: len as u8,
                        following: [[[0; 3]; 2]; 3],
                        following_lens: [[0; 2]; 3],
                    },
                ));
            }
        }
        let (_, mut probe) = best?;
        for index in 0..usize::from(probe.len) {
            for distance in 0..2 {
                let mut len = 0;
                let mut fits = true;
                'literals: for literal in literals {
                    let literal = literal.as_ref();
                    let byte = literal[probe.offset];
                    if if exact {
                        byte != probe.bytes[index]
                    } else {
                        !byte.eq_ignore_ascii_case(&probe.bytes[index])
                    } {
                        continue;
                    }
                    let Some(&next) = literal.get(probe.offset + distance + 1) else {
                        fits = false;
                        break;
                    };
                    let pair = if exact {
                        [next, next]
                    } else {
                        [next.to_ascii_lowercase(), next.to_ascii_uppercase()]
                    };
                    for next in pair {
                        if probe.following[index][distance][..len].contains(&next) {
                            continue;
                        }
                        if len == probe.following[index][distance].len() {
                            fits = false;
                            break 'literals;
                        }
                        probe.following[index][distance][len] = next;
                        len += 1;
                    }
                }
                if fits {
                    probe.following_lens[index][distance] = len as u8;
                }
            }
        }
        Some(probe)
    }

    pub(crate) fn filters_neighbors(&self) -> bool {
        self.following_lens.iter().flatten().any(|&len| len != 0)
    }

    /// The first probe hit, filtering its next bytes on short suffixes.
    #[inline]
    pub(crate) fn next(&self, hay: &[u8], from: usize) -> Option<usize> {
        if hay.len().saturating_sub(from) <= 256 && self.filters_neighbors() {
            self.next_filtered(hay, from)
        } else {
            self.next_unfiltered(hay, from)
        }
    }

    #[inline]
    pub(crate) fn next_unfiltered(&self, hay: &[u8], from: usize) -> Option<usize> {
        let search = from.checked_add(self.offset)?;
        let window = hay.get(search..)?;
        let hit = match self.len {
            1 => crate::helpers::simd::memchr(self.bytes[0], window),
            2 => crate::helpers::simd::memchr2(self.bytes[0], self.bytes[1], window),
            _ => crate::helpers::simd::memchr3(self.bytes[0], self.bytes[1], self.bytes[2], window),
        }?;
        Some(search + hit - self.offset)
    }

    /// Break with the first untested start after `max_rejects` neighbor misses.
    #[inline]
    pub(crate) fn next_bounded(
        &self,
        hay: &[u8],
        mut from: usize,
        max_rejects: usize,
    ) -> ControlFlow<usize, Option<usize>> {
        for _ in 0..max_rejects {
            let Some(start) = self.next_unfiltered(hay, from) else {
                return ControlFlow::Continue(None);
            };
            if self.neighbors_match(hay, start) {
                return ControlFlow::Continue(Some(start));
            }
            from = start + 1;
        }
        ControlFlow::Break(from)
    }

    #[inline(never)]
    fn next_filtered(&self, hay: &[u8], mut from: usize) -> Option<usize> {
        while let Some(start) = self.next_unfiltered(hay, from) {
            if self.neighbors_match(hay, start) {
                return Some(start);
            }
            from = start + 1;
        }
        None
    }

    #[inline]
    fn neighbors_match(&self, hay: &[u8], start: usize) -> bool {
        let at = start + self.offset;
        let index = if hay[at] == self.bytes[0] {
            0
        } else if hay[at] == self.bytes[1] {
            1
        } else {
            2
        };
        (0..2).all(|distance| {
            let allowed = self.following[index][distance];
            let len = self.following_lens[index][distance];
            len == 0
                || hay.get(at + distance + 1).is_some_and(|&next| {
                    next == allowed[0]
                        || (len >= 2 && next == allowed[1])
                        || (len == 3 && next == allowed[2])
                })
        })
    }

    /// The probe offset and its bytes.
    #[cfg(test)]
    pub(crate) fn parts(&self) -> (usize, &[u8]) {
        (self.offset, &self.bytes[..usize::from(self.len)])
    }
}

#[cfg(test)]
mod tests {
    use core::ops::ControlFlow::{Break, Continue};

    use super::RareProbe;

    #[test]
    fn neighbor_filters_preserve_case_offsets_and_terminal_probes() {
        let probe = RareProbe::new(&["!q", "?w"], true)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.next(b"!x?x!q?w", 0), Some(4));
        assert_eq!(probe.next(b"!x?x!q?w", 5), Some(6));
        assert_eq!(probe.next(b"!x?x!q?w", 7), None);
        assert_eq!(probe.next(b"!? !x?x", 0), None);

        let probe = RareProbe::new(&["!Q", "?W"], false)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.next(b"!x?x!q?W", 0), Some(4));
        assert_eq!(probe.next(b"!x?x!q?W", 5), Some(6));

        let probe = RareProbe::new(&["!", "?w"], true)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.next(b"!x", 0), Some(0));
        assert_eq!(probe.next(b"?x!x", 0), Some(2));
    }

    #[test]
    fn bounded_neighbor_rejections_preserve_the_first_untested_start() {
        let probe = RareProbe::new(&["a!q", "b!w"], true).expect("a shared punctuation probe");
        assert_eq!(probe.parts(), (1, &b"!"[..]));
        assert_eq!(probe.next_bounded(b"a!x b!w", 0, 1), Break(1));
        assert_eq!(probe.next_bounded(b"a!x b!w", 1, 1), Continue(Some(4)));
        assert_eq!(probe.next_bounded(b"a!x b!w", 0, 2), Continue(Some(4)));
        assert_eq!(probe.next_bounded(b"nothing", 0, 1), Continue(None));
        assert_eq!(probe.next_bounded(b"a!", 0, 1), Break(1));
        assert_eq!(probe.next_bounded(b"b!w", 0, 0), Break(0));

        let folded = RareProbe::new(&["!Q", "?W"], false).expect("folded neighbor probes");
        assert_eq!(folded.next_bounded(b"!x?W", 0, 1), Break(1));
        assert_eq!(folded.next_bounded(b"!x?W", 1, 1), Continue(Some(2)));

        let terminal = RareProbe::new(&["!", "?w"], true).expect("a terminal probe");
        assert_eq!(terminal.next_bounded(b"!", 0, 1), Continue(Some(0)));
    }

    #[test]
    fn wide_neighbor_sets_keep_the_unfiltered_probe() {
        let probe = RareProbe::new(&["!a", "!b", "!c", "!d"], true)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.next(b"!x", 0), Some(0));
        let probe = RareProbe::new(&["!a", "!b"], false)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.next(b"!x", 0), Some(0));
    }

    #[test]
    fn deeper_neighbors_keep_short_branches_and_long_input_adaptation() {
        let probe = RareProbe::new(&["%7B{", "%7b{", "%7|{", "{{"], true)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.next(b"%7[ xx %7b{", 0), Some(7));
        assert_eq!(probe.next(b"%7[ xx {x", 0), None);
        assert_eq!(probe.next(b"{{", 0), Some(0));
        let probe = RareProbe::new(&["!qa", "!qb", "!qc", "!qd"], true)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.next(b"!qx", 0), Some(0));
        assert_eq!(probe.next(b"!zx", 0), None);
        let probe = RareProbe::new(&["!q", "!qz"], true)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.next(b"!q", 0), Some(0));
        let probe = RareProbe::new(&["!a", "!e"], true)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(probe.parts(), (0, &b"!"[..]));
        assert_eq!(probe.next(&b"!x".repeat(256), 0), Some(0));
        assert_eq!(probe.next(&b"!x".repeat(256), 256), None);
    }
}
