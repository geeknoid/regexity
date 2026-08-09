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
    /// Contiguous ASCII range `(lo, hi)` when `ascii` is a single non-empty
    /// range with width `< 128` and `escape` is `None`.
    range: Option<(u8, u8)>,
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
        let range = if ascii != 0 && escape.is_none() {
            let rlo = ascii.trailing_zeros() as u8;
            let width = ascii.count_ones() as u8;
            if width < 128 && (((1u128 << width) - 1) << rlo) == ascii {
                Some((rlo, rlo + width - 1))
            } else {
                None
            }
        } else {
            None
        };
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
            range,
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
    #[expect(
        clippy::too_many_lines,
        reason = "AVX2 probe scanner keeps the specialized single-range and general nibble loops together"
    )]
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
        let single_probe = o0 == o1 && b0 == b1;
        if single_probe && let Some((rlo, rhi)) = self.range {
            let vbias = _mm256_set1_epi8((128u8.wrapping_sub(rlo)).cast_signed());
            let vlimit = _mm256_set1_epi8((128u8.wrapping_add(rhi - rlo + 1)).cast_signed());
            macro_rules! run_range_scan {
                ($allow_high:literal) => {{
                    let pair_vec = |a: &[u8; 32], b: &[u8; 32]| {
                        let p = _mm256_cmpeq_epi8(load256(a), v0);
                        let c = load256(b);
                        let r = _mm256_cmpgt_epi8(vlimit, _mm256_add_epi8(c, vbias));
                        let class_ok = if $allow_high {
                            // Non-ASCII bytes already carry a set sign bit, which is
                            // the only bit `movemask` inspects.
                            _mm256_or_si256(r, c)
                        } else {
                            r
                        };
                        _mm256_and_si256(p, class_ok)
                    };
                    let mut at = from;
                    let (h0_wins, _) = h0[from..].as_chunks::<128>();
                    let (hc_wins, _) = hc[from..].as_chunks::<128>();
                    for (w0, wc) in h0_wins.iter().zip(hc_wins.iter()) {
                        let (b0, _) = w0.as_chunks::<32>();
                        let (bc, _) = wc.as_chunks::<32>();
                        let m0 = pair_vec(&b0[0], &bc[0]);
                        let m1 = pair_vec(&b0[1], &bc[1]);
                        let m2 = pair_vec(&b0[2], &bc[2]);
                        let m3 = pair_vec(&b0[3], &bc[3]);
                        let any = _mm256_or_si256(_mm256_or_si256(m0, m1), _mm256_or_si256(m2, m3));
                        if _mm256_movemask_epi8(any) != 0 {
                            for (delta, m) in [(0, m0), (32, m1), (64, m2), (96, m3)] {
                                let mask = (_mm256_movemask_epi8(m)).cast_unsigned();
                                if mask != 0 {
                                    return Some(at + delta + mask.trailing_zeros() as usize);
                                }
                            }
                        }
                        at += 128;
                    }
                    while at + 32 <= starts {
                        let m = pair_vec(chunk::<32>(h0, at)?, chunk::<32>(hc, at)?);
                        let mask = (_mm256_movemask_epi8(m)).cast_unsigned();
                        if mask != 0 {
                            return Some(at + mask.trailing_zeros() as usize);
                        }
                        at += 32;
                    }
                    if at >= starts {
                        return None;
                    }
                    let tail = starts - 32;
                    let m = pair_vec(chunk::<32>(h0, tail)?, chunk::<32>(hc, tail)?);
                    let mask = (_mm256_movemask_epi8(m)).cast_unsigned() >> (at - tail);
                    return (mask != 0).then(|| at + mask.trailing_zeros() as usize);
                }};
            }
            if self.high {
                run_range_scan!(true);
            }
            run_range_scan!(false);
        }
        let has_escape = self.escape.is_some();
        let allow_high = self.high;
        let probe_vec = |at: usize| -> Option<__m256i> {
            if single_probe {
                Some(_mm256_cmpeq_epi8(load256(chunk::<32>(h0, at)?), v0))
            } else {
                Some(_mm256_and_si256(
                    _mm256_cmpeq_epi8(load256(chunk::<32>(h0, at)?), v0),
                    _mm256_cmpeq_epi8(load256(chunk::<32>(h1, at)?), v1),
                ))
            }
        };
        let verify = |at: usize, probed: u32| -> Option<u32> {
            if probed == 0 {
                return Some(0);
            }
            if probed.is_power_of_two() {
                let tz = probed.trailing_zeros() as usize;
                let idx = at + tz;
                let c = hc[idx];
                let ok = if c < 128 {
                    (self.lo[usize::from(c & 15)] & self.hi[usize::from(c >> 4)]) != 0
                } else {
                    allow_high
                };
                if ok || (has_escape && he[idx] >= 128) {
                    return Some(probed);
                }
                return Some(0);
            }
            let class = load256(chunk::<32>(hc, at)?);
            let found = _mm256_and_si256(
                _mm256_shuffle_epi8(lo, _mm256_and_si256(class, nibble)),
                _mm256_shuffle_epi8(hi, _mm256_and_si256(_mm256_srli_epi16(class, 4), nibble)),
            );
            let outside = (_mm256_movemask_epi8(_mm256_cmpeq_epi8(found, zero))).cast_unsigned();
            let mask = if !allow_high && !has_escape {
                probed & !outside
            } else if !has_escape {
                let high = (_mm256_movemask_epi8(class)).cast_unsigned();
                probed & (!outside | high)
            } else {
                let high = (_mm256_movemask_epi8(_mm256_or_si256(
                    _mm256_and_si256(class, class_high),
                    _mm256_and_si256(load256(chunk::<32>(he, at)?), escape_high),
                )))
                .cast_unsigned();
                probed & (!outside | high)
            };
            Some(mask)
        };
        let block = |at: usize| -> Option<u32> {
            let probed = (_mm256_movemask_epi8(probe_vec(at)?)).cast_unsigned();
            verify(at, probed)
        };
        let mut at = from;
        while at + 128 <= starts {
            let p0 = probe_vec(at)?;
            let p1 = probe_vec(at + 32)?;
            let p2 = probe_vec(at + 64)?;
            let p3 = probe_vec(at + 96)?;
            let any = _mm256_or_si256(_mm256_or_si256(p0, p1), _mm256_or_si256(p2, p3));
            if _mm256_movemask_epi8(any) != 0 {
                for (delta, p) in [(0, p0), (32, p1), (64, p2), (96, p3)] {
                    let probed = (_mm256_movemask_epi8(p)).cast_unsigned();
                    let mask = verify(at + delta, probed)?;
                    if mask != 0 {
                        return Some(at + delta + mask.trailing_zeros() as usize);
                    }
                }
            }
            at += 128;
        }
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
