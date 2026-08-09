//! Byte probes paired with a class test: [`ClassProbeScanner`].

#[cfg(target_arch = "x86_64")]
use super::backend::{Backend, chunk, load128, load256, select_backend};

/// Finds the starts where two probe bytes sit at their offsets and a member of
/// a class sits at a third.
///
/// The class holds ASCII members and may also accept every byte at or above
/// `0x80`. An optional escape offset passes every start whose byte there is
/// at or above `0x80`: a field before the class that holds a multibyte
/// character moves the class byte, so such a start must stay a candidate.
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct ClassProbeScanner {
    probes: [(usize, u8); 2],
    class: usize,
    ascii: u128,
    high: bool,
    escape: Option<usize>,
    /// Nibble tables for `ascii`: byte `b` is a member when
    /// `lo[b & 15] & hi[b >> 4]` is not zero.
    lo: [u8; 16],
    hi: [u8; 16],
    span: usize,
}

impl ClassProbeScanner {
    /// Build a scanner for the `probes`, the class of `ascii` members (and of
    /// every byte at or above `0x80` when `high`) at offset `class`, and the
    /// `escape` offset.
    #[must_use]
    pub const fn new(
        probes: [(usize, u8); 2],
        class: usize,
        ascii: u128,
        high: bool,
        escape: Option<usize>,
    ) -> Self {
        let (mut lo, mut hi) = ([0u8; 16], [0u8; 16]);
        // Each of the eight ASCII rows takes its own bit.
        let mut members = ascii;
        while members != 0 {
            let byte = members.trailing_zeros() as usize;
            lo[byte & 15] |= 1 << (byte >> 4);
            hi[byte >> 4] |= 1 << (byte >> 4);
            members &= members - 1;
        }
        let mut span = class;
        if probes[0].0 > span {
            span = probes[0].0;
        }
        if probes[1].0 > span {
            span = probes[1].0;
        }
        if let Some(escape) = escape
            && escape > span
        {
            span = escape;
        }
        let span = span + 1;
        Self {
            probes,
            class,
            ascii,
            high,
            escape,
            lo,
            hi,
            span,
        }
    }

    /// The first start at or after `from` that passes the probes and either
    /// the class or the escape.
    #[inline]
    #[must_use]
    pub fn find(&self, haystack: &[u8], from: usize) -> Option<usize> {
        let last = haystack.len().checked_sub(self.span)?;
        if from > last {
            return None;
        }
        #[cfg(target_arch = "x86_64")]
        if last - from >= 32 && select_backend() == Backend::Avx2 {
            // SAFETY: the selected backend checks AVX2 support.
            return unsafe { self.find_avx2(haystack, from, last) };
        }
        self.find_scalar(haystack, from, last)
    }

    /// Requires `from <= last`.
    fn find_scalar(&self, haystack: &[u8], mut from: usize, last: usize) -> Option<usize> {
        let (lead, byte) = self.probes[0];
        // The first probe rules out most starts with one compare each.
        let leads = haystack.get(lead..=last + lead)?;
        while from <= last {
            from += leads.get(from..)?.iter().position(|&probe| probe == byte)?;
            if self.passes(haystack, from) {
                return Some(from);
            }
            from += 1;
        }
        None
    }

    #[inline]
    fn passes(&self, haystack: &[u8], start: usize) -> bool {
        let [(o0, b0), (o1, b1)] = self.probes;
        let class = haystack[start + self.class];
        let member = if class < 0x80 {
            (self.ascii >> class) & 1 != 0
        } else {
            self.high
        };
        haystack[start + o0] == b0
            && haystack[start + o1] == b1
            && (member
                || self
                    .escape
                    .is_some_and(|escape| haystack[start + escape] >= 0x80))
    }

    /// Requires `last - from >= 32`, so the final overlapping block starts
    /// after `from`.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_avx2(&self, haystack: &[u8], from: usize, last: usize) -> Option<usize> {
        use core::arch::x86_64::*;

        let [(o0, b0), (o1, b1)] = self.probes;
        let escape = self.escape.unwrap_or(self.class);
        // Each view holds the byte at one offset for every start `0..=last`,
        // so one block index reads the same starts from all four.
        let starts = last + 1;
        let (h0, h1, hc, he) = (
            haystack.get(o0..)?.get(..starts)?,
            haystack.get(o1..)?.get(..starts)?,
            haystack.get(self.class..)?.get(..starts)?,
            haystack.get(escape..)?.get(..starts)?,
        );
        let (v0, v1) = (
            _mm256_set1_epi8((b0).cast_signed()),
            _mm256_set1_epi8((b1).cast_signed()),
        );
        let lo = _mm256_broadcastsi128_si256(load128(&self.lo));
        let hi = _mm256_broadcastsi128_si256(load128(&self.hi));
        let nibble = _mm256_set1_epi8(15);
        let zero = _mm256_setzero_si256();
        // The sign bits that pass a start: every high class byte when the
        // class accepts them, and every high escape byte when there is one.
        let class_high = _mm256_set1_epi8(if self.high { i8::MIN } else { 0 });
        let escape_high = _mm256_set1_epi8(if self.escape.is_some() { i8::MIN } else { 0 });
        let block = |at: usize| -> Option<u32> {
            let probed = _mm256_and_si256(
                _mm256_cmpeq_epi8(load256(chunk::<32>(h0, at)?), v0),
                _mm256_cmpeq_epi8(load256(chunk::<32>(h1, at)?), v1),
            );
            let probed = (_mm256_movemask_epi8(probed)).cast_unsigned();
            if probed == 0 {
                return Some(0);
            }
            let class = load256(chunk::<32>(hc, at)?);
            let found = _mm256_and_si256(
                _mm256_shuffle_epi8(lo, _mm256_and_si256(class, nibble)),
                _mm256_shuffle_epi8(hi, _mm256_and_si256(_mm256_srli_epi16(class, 4), nibble)),
            );
            let outside = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(found, zero))).cast_unsigned();
            let high = (_mm256_movemask_epi8(_mm256_or_si256(
                _mm256_and_si256(class, class_high),
                _mm256_and_si256(load256(chunk::<32>(he, at)?), escape_high),
            )))
            .cast_unsigned();
            Some(probed & (!outside | high))
        };
        let mut at = from;
        while at + 32 <= starts {
            let mask = block(at)?;
            if mask != 0 {
                return Some(at + mask.trailing_zeros() as usize);
            }
            at += 32;
        }
        if at >= starts {
            return None;
        }
        // One overlapping block covers the remaining starts; the shift drops
        // the starts already rejected.
        let tail = starts - 32;
        let mask = block(tail)? >> (at - tail);
        (mask != 0).then(|| at + mask.trailing_zeros() as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::ClassProbeScanner;
    use crate::helpers::simd::rng::Rng;
    use alloc::vec::Vec;

    fn reference(
        probes: [(usize, u8); 2],
        class: (usize, u128, bool),
        escape: Option<usize>,
        haystack: &[u8],
        from: usize,
    ) -> Option<usize> {
        let span = [probes[0].0, probes[1].0, class.0, escape.unwrap_or(0)]
            .into_iter()
            .max()
            .expect("test fixture must compile or produce the expected match")
            + 1;
        (from..=haystack.len().checked_sub(span)?).find(|&start| {
            let byte = haystack[start + class.0];
            let member = if byte < 0x80 {
                (class.1 >> byte) & 1 != 0
            } else {
                class.2
            };
            probes
                .iter()
                .all(|&(offset, probe)| haystack[start + offset] == probe)
                && (member || escape.is_some_and(|offset| haystack[start + offset] >= 0x80))
        })
    }

    fn mask(bytes: &[u8]) -> u128 {
        bytes.iter().fold(0, |mask, &byte| mask | (1u128 << byte))
    }

    #[test]
    fn finds_the_same_starts_as_a_naive_scan() {
        type Case = ([(usize, u8); 2], (usize, u128, bool), Option<usize>);
        let cases: [Case; 5] = [
            ([(0, b'p'), (7, b'l')], (9, mask(b"nusi"), false), Some(8)),
            ([(0, b'p'), (7, b'l')], (9, mask(b"nusi"), true), None),
            (
                [(0, b'a'), (0, b'a')],
                (1, mask(b"0123456789"), false),
                None,
            ),
            (
                [(2, b'b'), (0, b'a')],
                (3, mask(b"\x00\x7f"), true),
                Some(1),
            ),
            ([(0, b'x'), (1, b'y')], (2, 0, false), Some(0)),
        ];
        let mut haystacks: Vec<Vec<u8>> = Vec::from([
            Vec::new(),
            b"personal.s".to_vec(),
            b"personal".repeat(200),
            "personalé\u{1F600}npersonal\u{e9}n".repeat(20).into_bytes(),
            b"ab01_- ".repeat(40),
        ]);
        let mut rng = Rng(7);
        for len in [40, 100, 333] {
            let alphabet = b"palnusxy0\x7f\xc3\xa9b9";
            haystacks.push(
                (0..len)
                    .map(|_| alphabet[usize::from(rng.byte()) % alphabet.len()])
                    .collect(),
            );
        }
        for (probes, class, escape) in cases {
            let scanner = ClassProbeScanner::new(probes, class.0, class.1, class.2, escape);
            for haystack in &haystacks {
                for from in 0..=haystack.len() + 1 {
                    assert_eq!(
                        scanner.find(haystack, from),
                        reference(probes, class, escape, haystack, from),
                        "{probes:?} {class:?} {escape:?} from {from}"
                    );
                }
            }
        }
    }

    #[test]
    fn finds_every_position_in_long_haystacks() {
        let probes = [(0, b'q'), (3, b'z')];
        let class = (6, mask(b"kmw"), false);
        let scanner = ClassProbeScanner::new(probes, class.0, class.1, class.2, Some(5));
        for position in 0..400_usize - 6 {
            let mut haystack = [b'.'; 400];
            // Near misses pass the probes but fail the class.
            for decoy in (0..position.saturating_sub(7)).step_by(13) {
                haystack[decoy] = b'q';
                haystack[decoy + 3] = b'z';
            }
            haystack[position] = b'q';
            haystack[position + 3] = b'z';
            haystack[position + 6] = b'm';
            for from in [0, position.saturating_sub(1), position, position + 1] {
                assert_eq!(
                    scanner.find(&haystack, from),
                    reference(probes, class, Some(5), &haystack, from),
                    "position {position} from {from}"
                );
            }
        }
    }
}
