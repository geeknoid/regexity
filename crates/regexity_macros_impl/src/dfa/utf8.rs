//! Turning a range of characters into the byte sequences that encode it.
//!
//! A byte-level automaton reads UTF-8 one byte at a time, so a class like
//! `[\u{0}-\u{10FFFF}]` cannot be a single transition. It has to become an
//! alternation of byte-range sequences: one-byte `[\x00-\x7F]`, two-byte
//! `[\xC2-\xDF][\x80-\xBF]`, and so on.
//!
//! The decomposition has to be *exact* in both directions. Every character in
//! the range must be accepted, or the automaton loses matches; and no byte
//! sequence outside the range may be accepted, or it gains them. The second
//! half is the easier one to get wrong, because the obvious decomposition
//! (`[\xC2-\xDF][\x80-\xBF]` for a range that does not span whole lead bytes)
//! admits characters nobody asked for.
//!
//! This is the algorithm from Russ Cox's RE2 notes, also published as the
//! `utf8-ranges` crate. It is reproduced rather than depended on because the
//! whole compiler is dependency-free by design, and because the caller needs
//! it to allocate into its own NFA rather than hand back an intermediate.

use std::ops::Deref;
/// The largest code point encodable in one, two, three and four UTF-8 bytes.
const MAX_BY_LEN: [u32; 4] = [0x7F, 0x7FF, 0xFFFF, 0x0010_FFFF];

/// The surrogate range, which is not encodable and must be stepped over.
const SURROGATE: (u32, u32) = (0xD800, 0xDFFF);

/// One alternative in the decomposition: a sequence of byte ranges, each of
/// which the automaton consumes in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ByteSeq {
    ranges: [(u8, u8); 4],
    len: u8,
}

impl ByteSeq {
    pub(super) fn byte_range(lo: u8, hi: u8) -> Self {
        let mut seq = Self::new();
        seq.push((lo, hi));
        seq
    }

    fn new() -> Self {
        Self {
            ranges: [(0, 0); 4],
            len: 0,
        }
    }

    fn push(&mut self, range: (u8, u8)) {
        self.ranges[usize::from(self.len)] = range;
        self.len += 1;
    }
}

impl Deref for ByteSeq {
    type Target = [(u8, u8)];

    fn deref(&self) -> &Self::Target {
        &self.ranges[..usize::from(self.len)]
    }
}

/// Decompose the inclusive character range `lo..=hi` into byte sequences.
///
/// Every returned sequence has between one and four elements, and a byte string
/// matches the range exactly when it matches one of them.
pub(crate) fn char_range_to_byte_seqs(lo: char, hi: char) -> Vec<ByteSeq> {
    let mut out = Vec::new();
    let (lo, hi) = (lo as u32, hi as u32);
    // The surrogates have no encoding, so a range spanning them is really two
    // ranges. Skipping them here keeps every later step working on code points
    // that `char::from_u32` would accept.
    if lo < SURROGATE.0 && hi > SURROGATE.1 {
        split_by_length(lo, SURROGATE.0 - 1, &mut out);
        split_by_length(SURROGATE.1 + 1, hi, &mut out);
    } else if lo <= SURROGATE.1 && hi >= SURROGATE.0 {
        // Wholly inside the surrogates, or clipped to one side of them.
        if lo < SURROGATE.0 {
            split_by_length(lo, SURROGATE.0 - 1, &mut out);
        }
        if hi > SURROGATE.1 {
            split_by_length(SURROGATE.1 + 1, hi, &mut out);
        }
    } else {
        split_by_length(lo, hi, &mut out);
    }
    out
}

/// Split a range at the points where the UTF-8 encoding gets a byte longer.
///
/// Sequences of different lengths cannot share a decomposition, so this is the
/// first cut every other step assumes has already happened.
fn split_by_length(lo: u32, hi: u32, out: &mut Vec<ByteSeq>) {
    if lo > hi {
        return;
    }
    for max in MAX_BY_LEN {
        if lo > max {
            continue;
        }
        if hi > max {
            split_by_length(lo, max, out);
            split_by_length(max + 1, hi, out);
        } else {
            let (lb, ll) = encode(lo);
            let (hb, hl) = encode(hi);
            debug_assert_eq!(ll, hl, "the split above equalized the lengths");
            byte_ranges(&lb[..ll], &hb[..hl], out);
        }
        return;
    }
}

/// Encode a code point, returning the buffer and how much of it is used.
fn encode(c: u32) -> ([u8; 4], usize) {
    let mut buf = [0u8; 4];
    let s = char::from_u32(c)
        .expect("surrogates are removed before encoding")
        .encode_utf8(&mut buf);
    let n = s.len();
    (buf, n)
}

/// The heart of the decomposition: byte ranges for two encodings of equal
/// length.
///
/// The invariant that makes this correct is that a continuation byte may only
/// be given its full `\x80-\xBF` range when *every* code point with that prefix
/// is in the range. Whenever that does not hold, the range is cut into a part
/// where it does and a remainder, and each is decomposed separately. Widening a
/// continuation byte without that check is exactly how a decomposition starts
/// accepting characters outside the class.
fn byte_ranges(lo: &[u8], hi: &[u8], out: &mut Vec<ByteSeq>) {
    debug_assert_eq!(lo.len(), hi.len());
    let n = lo.len();

    if n == 1 {
        let mut seq = ByteSeq::new();
        seq.push((lo[0], hi[0]));
        out.push(seq);
        return;
    }

    // A shared lead byte factors out: the range is entirely within it.
    if lo[0] == hi[0] {
        prefixed(lo[0], &lo[1..], &hi[1..], out);
        return;
    }

    // The whole span of lead bytes is covered, and the tails run the full
    // continuation range, so one sequence describes all of it.
    if lo[1..].iter().all(|&b| b == 0x80) && hi[1..].iter().all(|&b| b == 0xBF) {
        let mut seq = ByteSeq::new();
        seq.push((lo[0], hi[0]));
        for _ in 1..n {
            seq.push((0x80, 0xBF));
        }
        out.push(seq);
        return;
    }

    // The low end starts partway into its lead byte. Finish that lead byte on
    // its own, then continue from the next one.
    if lo[1..].iter().any(|&b| b != 0x80) {
        let max = [0xBFu8; 4];
        prefixed(lo[0], &lo[1..], &max[..n - 1], out);
        let mut next = [0x80u8; 4];
        next[0] = lo[0] + 1;
        byte_ranges(&next[..n], hi, out);
        return;
    }

    // Symmetrically, the high end stops partway into its lead byte. Cover
    // everything below it, then that lead byte on its own.
    if hi[1..].iter().any(|&b| b != 0xBF) {
        let mut prev = [0xBFu8; 4];
        prev[0] = hi[0] - 1;
        byte_ranges(lo, &prev[..n], out);
        let min = [0x80u8; 4];
        prefixed(hi[0], &min[..n - 1], &hi[1..], out);
        return;
    }

    unreachable!("the full-span case above covers the remaining shape");
}

/// Decompose `lo..=hi` and put `b` in front of every sequence it produces.
fn prefixed(b: u8, lo: &[u8], hi: &[u8], out: &mut Vec<ByteSeq>) {
    let mut sub = Vec::new();
    byte_ranges(lo, hi, &mut sub);
    for s in sub {
        let mut seq = ByteSeq::new();
        seq.push((b, b));
        for &range in s.iter() {
            seq.push(range);
        }
        out.push(seq);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Does `seqs` accept exactly the UTF-8 encoding of `c`?
    fn accepts(seqs: &[ByteSeq], c: char) -> bool {
        let mut buf = [0u8; 4];
        let bytes = c.encode_utf8(&mut buf).as_bytes();
        seqs.iter().any(|s| {
            s.len() == bytes.len()
                && s.iter()
                    .zip(bytes)
                    .all(|(&(lo, hi), &b)| lo <= b && b <= hi)
        })
    }

    /// The decomposition accepts every character in the range and none outside
    /// it.
    ///
    /// Both halves matter and they fail differently: under-accepting loses
    /// matches, and over-accepting invents them. The second is the one a
    /// hand-written decomposition gets wrong, by giving a continuation byte its
    /// full `\x80-\xBF` range when only part of it belongs to the class.
    fn check(lo: char, hi: char) {
        let seqs = char_range_to_byte_seqs(lo, hi);
        // Sweep the range itself, plus a margin either side, so that a
        // decomposition one character too wide is caught.
        let from = (lo as u32).saturating_sub(2);
        let to = (hi as u32 + 2).min(0x0010_FFFF);
        for cp in from..=to {
            let Some(c) = char::from_u32(cp) else {
                continue;
            };
            let want = cp >= lo as u32 && cp <= hi as u32;
            assert_eq!(
                accepts(&seqs, c),
                want,
                "U+{cp:04X} in [{lo:?}-{hi:?}]: expected {want}"
            );
        }
    }

    #[test]
    fn ascii_ranges_are_one_byte() {
        check('a', 'z');
        check('\0', '\u{7f}');
        assert_eq!(
            char_range_to_byte_seqs('a', 'z'),
            vec![ByteSeq::byte_range(b'a', b'z')]
        );
    }

    #[test]
    fn ranges_that_cross_an_encoding_length_split() {
        check('\u{7e}', '\u{81}');
        check('\u{7ff}', '\u{801}');
        check('\u{ffff}', '\u{10001}');
    }

    #[test]
    fn ranges_that_start_or_end_partway_into_a_lead_byte() {
        check('\u{85}', '\u{200}');
        check('\u{100}', '\u{17f}');
        check('\u{2000}', '\u{2fff}');
        check('\u{1234}', '\u{5678}');
    }

    #[test]
    fn the_surrogates_are_stepped_over() {
        let seqs = char_range_to_byte_seqs('\u{d000}', '\u{e000}');
        // No sequence may accept a surrogate encoding, which is what a naive
        // range over the lead bytes \xED would admit.
        for cp in 0xD800u32..=0xDFFF {
            let bytes = [
                0xE0 | (cp >> 12) as u8,
                0x80 | ((cp >> 6) & 0x3F) as u8,
                0x80 | (cp & 0x3F) as u8,
            ];
            let matched = seqs.iter().any(|s| {
                s.len() == 3
                    && s.iter()
                        .zip(&bytes)
                        .all(|(&(lo, hi), &b)| lo <= b && b <= hi)
            });
            assert!(!matched, "surrogate U+{cp:04X} was accepted");
        }
    }

    #[test]
    fn the_whole_character_space_round_trips() {
        check('\u{10000}', '\u{10ffff}');
        let seqs = char_range_to_byte_seqs('\0', '\u{10ffff}');
        for cp in (0u32..=0x0010_FFFF).step_by(97) {
            if let Some(c) = char::from_u32(cp) {
                assert!(accepts(&seqs, c), "U+{cp:04X} was not accepted");
            }
        }
    }
}
