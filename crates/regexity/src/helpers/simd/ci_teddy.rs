//! Case-insensitive multi-literal prefilter: [`CiTeddy`].

#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    clippy::cast_lossless,
    clippy::cast_ptr_alignment,
    clippy::ptr_as_ptr,
    reason = "SIMD intrinsics require byte<->signed and aligned-pointer casts; all uses are reviewed and property-tested against a scalar oracle"
)]

use core::array;

use alloc::boxed::Box;
use alloc::vec::Vec;

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use super::backend::chunk;
use super::backend::{Backend, select_backend};
#[cfg(target_arch = "aarch64")]
use super::backend::{load_neon, neon_mask_nibbles};
#[cfg(target_arch = "x86_64")]
use super::backend::{load128, load256};

use crate::helpers::literal::RareProbe;
use crate::helpers::search::advance_index;

/// A case-insensitive multi-literal searcher: a "ci-Teddy" SIMD prefilter over the
/// first three bytes of each literal, then a full case-insensitive verify.
///
/// Short AVX2 scans can test the fourth byte instead of the third.
///
/// Each distinct three-byte fingerprint (≤ [`CiTeddy::MAX_LITS`] of them) gets a
/// bucket bit. Multiple literals may share a fingerprint bucket. From the
/// lowercased first three bytes we build PSHUFB nibble-mask tables at byte offsets
/// 0, 1 and 2. Scanning a chunk, we look up the buckets whose three fingerprint
/// bytes match at positions *i*, *i+1*, *i+2* (read from loads at `base`, `base+1`,
/// `base+2`, which ties the bytes to the same bucket without any cross-lane vector
/// shift) and AND them. A surviving bucket bit means some literal's 3-byte
/// fingerprint is present — a candidate we then verify. The tables fold input bytes
/// as if by `| 0x20` (lowercasing ASCII letters) so both cases match; any over-folding of
/// non-letters only adds candidates the verify step rejects.
#[derive(Debug)]
pub struct CiTeddy {
    literals: Vec<Box<[u8]>>,
    /// Each literal's [`CiTeddy::key`], which `verify` compares a word at a time.
    keys: Vec<Key>,
    bucket_literals: [Vec<usize>; Self::MAX_LITS],
    unique_fingerprints: bool,
    /// Active fingerprint width: `Self::FP` (3) by default, or `2` for short
    /// case-insensitive prefilters.
    fp_len: usize,
    /// Match bytes exactly instead of ASCII case-insensitively.
    exact: bool,
    /// PSHUFB tables (low-nibble, high-nibble) for fingerprint bytes 0 through 3.
    ///
    /// The high-nibble tables already include the `| 0x20` fold (see
    /// [`CiTeddy::add_fingerprint_byte`]), so the scans look raw bytes up directly.
    lo: [[u8; 16]; 4],
    hi: [[u8; 16]; 4],
    #[cfg(target_arch = "x86_64")]
    short_fourth: bool,
    /// Two-byte exact AVX2 Teddy table at `offset` (0 for selective leads, 1
    /// when every literal begins with a high-frequency UTF-8 script lead byte).
    #[cfg(target_arch = "x86_64")]
    fast_2byte: Option<Fast2Byte>,
    /// A rare-byte probe that every literal must contain at one fixed offset.
    probe: Option<RareProbe>,
    /// An ASCII byte present in every literal, with at least one literal's
    /// first occurrence past the three-byte fingerprint. Used to skip dense
    /// fingerprint false positives.
    common_byte: Option<CommonByte>,
    backend: Backend,
}

#[cfg(target_arch = "x86_64")]
#[derive(Debug)]
struct Fast2Byte {
    lo: [[u8; 16]; 2],
    hi: [[u8; 16]; 2],
    offset: usize,
}

#[cfg(target_arch = "x86_64")]
impl Fast2Byte {
    fn new(patterns: &[&str], exact: bool) -> Option<Self> {
        if !exact || patterns.is_empty() || patterns.len() > CiTeddy::MAX_LITS {
            return None;
        }
        let is_common_utf8_lead =
            |b: u8| matches!(b, 0xCE..=0xCF | 0xD0..=0xD1 | 0xD8..=0xD9 | 0xE4..=0xE9);
        let is_selective_lead = |b: u8| {
            !matches!(b, b'a'..=b'z' | b' ' | b'\t' | b'\n' | b'\r') && !is_common_utf8_lead(b)
        };
        let offset = if patterns
            .iter()
            .all(|p| p.len() >= 3 && is_common_utf8_lead(p.as_bytes()[0]))
        {
            1
        } else if patterns
            .iter()
            .all(|p| p.len() >= 2 && is_selective_lead(p.as_bytes()[0]))
        {
            0
        } else {
            return None;
        };
        let mut lo = [[0u8; 16]; 2];
        let mut hi = [[0u8; 16]; 2];
        for (bucket, pattern) in patterns.iter().enumerate() {
            let bytes = pattern.as_bytes();
            let bit = 1u8 << bucket;
            for k in 0..2 {
                let f = bytes[offset + k];
                lo[k][(f & 0x0F) as usize] |= bit;
                hi[k][(f >> 4) as usize] |= bit;
            }
        }
        Some(Self { lo, hi, offset })
    }
}

#[derive(Debug, Clone, Copy)]
struct CommonByte {
    byte: u8,
    min_offset: usize,
    max_offset: usize,
}

impl CommonByte {
    fn new(literals: &[Box<[u8]>], exact: bool) -> Option<Self> {
        let first = literals.first()?;
        let mut best: Option<(u8, Self)> = None;
        let mut seen = [false; 128];
        for &raw in first {
            if !raw.is_ascii() {
                continue;
            }
            let byte = if !exact && raw.is_ascii_alphabetic() {
                raw.to_ascii_lowercase()
            } else {
                raw
            };
            if seen[usize::from(byte)] {
                continue;
            }
            seen[usize::from(byte)] = true;
            let mut min_offset = usize::MAX;
            let mut max_offset = 0usize;
            let mut all = true;
            for literal in literals {
                let pos = if !exact && byte.is_ascii_alphabetic() {
                    literal.iter().position(|&b| b.eq_ignore_ascii_case(&byte))
                } else {
                    literal.iter().position(|&b| b == byte)
                };
                let Some(pos) = pos else {
                    all = false;
                    break;
                };
                min_offset = min_offset.min(pos);
                max_offset = max_offset.max(pos);
            }
            if !all || max_offset < CiTeddy::FP {
                continue;
            }
            let weight = common_byte_weight(byte);
            let candidate = Self {
                byte,
                min_offset,
                max_offset,
            };
            if best.is_none_or(|(best_weight, _)| weight < best_weight) {
                best = Some((weight, candidate));
            }
        }
        best.map(|(_, candidate)| candidate)
    }
}

const fn common_byte_weight(byte: u8) -> u8 {
    match byte {
        b' ' | b'\n' | b'\r' | b'\t' => 100,
        b'e' | b't' | b'a' | b'o' | b'i' | b'n' | b's' | b'r' => 70,
        b'h' | b'l' | b'd' | b'c' | b'u' | b'm' => 55,
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' => 40,
        _ => 10,
    }
}

/// A literal prepared for [`CiTeddy::literal_at`].
#[derive(Debug)]
struct Key {
    /// `literal | mask` over the first eight literal bytes, zero past its end.
    head: u64,
    /// The case mask over the first eight literal bytes.
    head_mask: u64,
    /// All ones over the first eight literal bytes, zero past its end.
    head_care: u64,
    /// `literal | mask` followed by `mask`, over the whole literal.
    full: Box<[u8]>,
}

impl CiTeddy {
    /// The maximum number of distinct three-byte fingerprints.
    pub const MAX_LITS: usize = 8;
    /// The fingerprint length in bytes (literals must be at least this long).
    pub const FP: usize = 3;

    /// Build a ci-Teddy for the given literals, in priority order. Returns `None`
    /// if it does not apply (too many literals, or any shorter than `FP` bytes).
    #[must_use]
    pub fn new(patterns: &[&str]) -> Option<Self> {
        Self::build(patterns, false)
    }

    /// Build the same searcher for exact, case-sensitive literals.
    #[must_use]
    pub fn new_exact(patterns: &[&str]) -> Option<Self> {
        Self::build(patterns, true)
    }

    /// Build a case-insensitive prefilter supporting 2-byte literals and
    /// round-robin bucket sharing for medium literal sets (`<= 16` for 2-byte
    /// fingerprints, `<= 24` for 3-byte fingerprints).
    pub(crate) fn new_ci_prefilter(patterns: &[&str]) -> Option<Self> {
        if patterns.is_empty() || !patterns.iter().all(|p| p.is_ascii() && p.len() >= 2) {
            return None;
        }
        let fp_len = if patterns.iter().all(|p| p.len() >= Self::FP) {
            Self::FP
        } else {
            2
        };
        let max_patterns = if fp_len == 2 { 16 } else { 24 };
        if patterns.len() > max_patterns {
            return None;
        }
        let mut t = Self {
            literals: Vec::with_capacity(patterns.len()),
            keys: Vec::with_capacity(patterns.len()),
            bucket_literals: array::from_fn(|_| Vec::new()),
            unique_fingerprints: false,
            fp_len,
            exact: false,
            lo: [[0; 16]; 4],
            hi: [[0; 16]; 4],
            #[cfg(target_arch = "x86_64")]
            short_fourth: fp_len == Self::FP && patterns.iter().all(|pattern| pattern.len() >= 4),
            #[cfg(target_arch = "x86_64")]
            fast_2byte: None,
            probe: None,
            common_byte: None,
            backend: select_backend(),
        };
        let mut fingerprints = Vec::<([u8; Self::FP], usize)>::new();
        for (pattern_index, p) in patterns.iter().enumerate() {
            let b = p.as_bytes();
            let mut fingerprint = [0u8; Self::FP];
            for k in 0..fp_len {
                fingerprint[k] = b[k] | 0x20;
            }
            let bucket = if patterns.len() <= Self::MAX_LITS {
                pattern_index
            } else if let Some(&(_, existing_bucket)) =
                fingerprints.iter().find(|&&(fp, _)| fp == fingerprint)
            {
                existing_bucket
            } else {
                let bucket = fingerprints.len() % Self::MAX_LITS;
                fingerprints.push((fingerprint, bucket));
                bucket
            };
            let bit = 1u8 << bucket;
            for (k, &byte) in fingerprint.iter().enumerate().take(fp_len) {
                t.add_fingerprint_byte(k, byte, bit);
            }
            if fp_len == Self::FP
                && let Some(&fourth) = b.get(Self::FP)
            {
                t.add_fingerprint_byte(Self::FP, fourth, bit);
            }
            t.literals.push(b.to_vec().into_boxed_slice());
            t.keys.push(Self::key(b, false));
            t.bucket_literals[bucket].push(t.literals.len() - 1);
        }
        t.unique_fingerprints = patterns.len() <= Self::MAX_LITS;
        if fp_len == 2 {
            #[cfg(target_arch = "x86_64")]
            {
                t.fast_2byte = Some(Fast2Byte {
                    lo: [t.lo[0], t.lo[1]],
                    hi: [t.hi[0], t.hi[1]],
                    offset: 0,
                });
            }
        } else {
            t.probe = RareProbe::new(&t.literals, false);
            t.common_byte = CommonByte::new(&t.literals, false);
        }
        Some(t)
    }

    fn build(patterns: &[&str], exact: bool) -> Option<Self> {
        if patterns.is_empty() {
            return None;
        }
        let mut t = Self {
            literals: Vec::with_capacity(patterns.len()),
            keys: Vec::with_capacity(patterns.len()),
            bucket_literals: array::from_fn(|_| Vec::new()),
            unique_fingerprints: false,
            fp_len: Self::FP,
            exact,
            lo: [[0; 16]; 4],
            hi: [[0; 16]; 4],
            #[cfg(target_arch = "x86_64")]
            short_fourth: patterns.iter().all(|pattern| pattern.len() >= 4),
            #[cfg(target_arch = "x86_64")]
            fast_2byte: Fast2Byte::new(patterns, exact),
            probe: None,
            common_byte: None,
            backend: select_backend(),
        };
        let mut fingerprints = Vec::<[u8; Self::FP]>::new();
        for (pattern_index, p) in patterns.iter().enumerate() {
            let b = p.as_bytes();
            if b.len() < Self::FP {
                return None;
            }
            let fingerprint =
                array::from_fn(|index| if exact { b[index] } else { b[index] | 0x20 });
            let bucket = if patterns.len() <= Self::MAX_LITS {
                pattern_index
            } else if let Some(index) = fingerprints
                .iter()
                .position(|existing| *existing == fingerprint)
            {
                index
            } else {
                if fingerprints.len() == Self::MAX_LITS {
                    return None;
                }
                fingerprints.push(fingerprint);
                fingerprints.len() - 1
            };
            let bit = 1u8 << bucket;
            for (k, &f) in fingerprint.iter().enumerate() {
                t.add_fingerprint_byte(k, f, bit);
            }
            if let Some(&fourth) = b.get(Self::FP) {
                t.add_fingerprint_byte(Self::FP, fourth, bit);
            }
            t.literals.push(b.to_vec().into_boxed_slice());
            t.keys.push(Self::key(b, exact));
            t.bucket_literals[bucket].push(t.literals.len() - 1);
        }
        t.unique_fingerprints = patterns.len() <= Self::MAX_LITS;
        t.probe = RareProbe::new(&t.literals, exact);
        t.common_byte = CommonByte::new(&t.literals, exact);
        Some(t)
    }

    /// Whether the search crosses candidate-free text at byte-probe speed.
    pub(crate) const fn probes_rare_bytes(&self) -> bool {
        self.probe.is_some()
    }

    /// Admit the folded fingerprint byte `f` at position `k` into bucket `bit`.
    ///
    /// `f` is folded with `| 0x20`, not `to_ascii_lowercase()`, because that is what
    /// the scan matches -- including the in-register AVX2 and NEON lanes, where a
    /// letter-only fold is not expressible cheaply. The two must agree exactly or the
    /// table lookup misses a byte the haystack does contain.
    ///
    /// `to_ascii_lowercase()` sets bit 5 only for `A`-`Z`; `| 0x20` sets it
    /// unconditionally. They differ for `0x00`-`0x1F`, `@`, `[`-`_`, `0x80`-`0x9F` and
    /// `0xC0`-`0xDF`, and there the high nibble differs too, so the literal's bucket
    /// bit would be cleared and the position never even a candidate.
    ///
    /// Over-folding is the safe direction: it merges bytes that are not case pairs --
    /// `_` with DEL, `@` with a backquote -- which only ever admits *extra*
    /// candidates, and `verify`, which uses `eq_ignore_ascii_case` on the whole
    /// literal, rejects them.
    ///
    /// The fold itself lives in the table, not the scan. Bit 5 of a byte is bit 1 of
    /// its high nibble and does not touch the low nibble, so looking a raw byte's high
    /// nibble `h` up in a table that answers for both `h` and `h & !2` is the same as
    /// folding the byte first. That saves one vector `OR` per fingerprint position.
    ///
    /// An exact searcher admits only `f` itself.
    fn add_fingerprint_byte(&mut self, k: usize, f: u8, bit: u8) {
        if self.exact {
            self.lo[k][(f & 0x0F) as usize] |= bit;
            self.hi[k][(f >> 4) as usize] |= bit;
            return;
        }
        let f = f | 0x20;
        let high = f >> 4;
        self.lo[k][(f & 0x0F) as usize] |= bit;
        self.hi[k][high as usize] |= bit;
        self.hi[k][(high & !0x2) as usize] |= bit;
    }

    /// The [`Key`] of a literal. Its `mask` is `0x20` at each ASCII letter of a
    /// case-insensitive literal and zero elsewhere.
    ///
    /// A window byte `b` matches a lowercase letter `l` exactly when
    /// `b | 0x20 == l`, because only `l` and its uppercase form fold to it. Any
    /// other literal byte must be equal, and its mask is zero. So one OR and one
    /// compare decide eight bytes, where `eq_ignore_ascii_case` folds both sides
    /// one byte at a time.
    fn key(literal: &[u8], exact: bool) -> Key {
        let mask = |byte: u8| {
            if !exact && byte.is_ascii_alphabetic() {
                0x20
            } else {
                0
            }
        };
        let full: Box<[u8]> = literal
            .iter()
            .map(|&byte| byte | mask(byte))
            .chain(literal.iter().map(|&byte| mask(byte)))
            .collect();
        let head = literal.len().min(8);
        let word = |bytes: &[u8]| {
            let mut padded = [0u8; 8];
            padded[..head].copy_from_slice(&bytes[..head]);
            u64::from_le_bytes(padded)
        };
        Key {
            head: word(&full),
            head_mask: word(&full[literal.len()..]),
            head_care: u64::MAX >> (64 - 8 * head),
            full,
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The end of literal `pattern` if it matches at `s`.
    ///
    /// With eight haystack bytes left at `s`, one word decides the first eight
    /// literal bytes, which is the whole literal when it is that short.
    #[inline(always)]
    fn literal_at(&self, hay: &[u8], s: usize, pattern: usize) -> Option<usize> {
        let key = &self.keys[pattern];
        if let Some(word) = hay.get(s..).and_then(<[u8]>::first_chunk::<8>) {
            if (u64::from_le_bytes(*word) | key.head_mask) & key.head_care != key.head {
                return None;
            }
            let len = key.full.len() / 2;
            if len <= 8 {
                return Some(s + len);
            }
        }
        Self::literal_tail_at(key, hay, s)
    }

    /// [`CiTeddy::literal_at`] for a literal longer than eight bytes, or within
    /// eight bytes of the haystack's end.
    #[inline(never)]
    fn literal_tail_at(key: &Key, hay: &[u8], s: usize) -> Option<usize> {
        let len = key.full.len() / 2;
        let window = hay.get(s..s + len)?;
        let (folded, mask) = key.full.split_at(len);
        let matches = if len >= 8 {
            let fits = |at: usize| {
                let word = |bytes: &[u8]| {
                    u64::from_le_bytes(*bytes[at..].first_chunk().expect("in bounds"))
                };
                word(window) | word(mask) == word(folded)
            };
            // The last word overlaps the one before it rather than leave a tail.
            (0..len - 8).step_by(8).all(fits) && fits(len - 8)
        } else {
            window
                .iter()
                .zip(folded.iter().zip(mask))
                .all(|(&byte, (&folded, &mask))| byte | mask == folded)
        };
        matches.then_some(s + len)
    }

    /// Verify the literals named by `bucket` at candidate position
    /// `s`, returning the leftmost-first matching literal's end.
    ///
    /// `bucket` is a set of fingerprint bits. Literals are visited in priority order
    /// and only verified when their fingerprint bucket survived.
    ///
    /// Skipping the rest is sound. If a literal matches at `s` case-insensitively
    /// then `hay[s + k]` and `lit[k]` are `eq_ignore_ascii_case` for every `k`, which
    /// forces `hay[s + k] | 0x20 == lit[k] | 0x20`: a letter pair folds together, and
    /// any other pair is already equal byte for byte. Both nibbles therefore agree at
    /// each tested fingerprint position, so all three tested tables carry its bit and
    /// their AND keeps it. A literal outside the bucket cannot match.
    ///
    /// It stays out of line: inlined into a scan loop, it spills the scan's
    /// tables.
    #[inline(never)]
    fn verify(&self, hay: &[u8], s: usize, bucket: u8) -> Option<(usize, usize)> {
        self.verify_inline(hay, s, bucket)
    }

    /// [`CiTeddy::verify`] for each set lane of `mask`, in order, where lane `i`
    /// is the candidate at `at + i` with buckets `buckets[i]`.
    ///
    /// One call per block, rather than one per candidate, keeps a dense block
    /// cheap without putting the verify in the scan loop.
    #[inline(never)]
    fn verify_lanes(
        &self,
        hay: &[u8],
        at: usize,
        buckets: &[u8],
        mut mask: u32,
    ) -> Option<(usize, usize, usize)> {
        while mask != 0 {
            let i = mask.trailing_zeros() as usize;
            // `at` is two below a block start, so it wraps for the first block
            // at zero. Its first two lanes are never set.
            let s = at.wrapping_add(i);
            if let Some((end, pattern)) = self.verify_inline(hay, s, buckets[i]) {
                return Some((s, end, pattern));
            }
            mask &= mask - 1;
        }
        None
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn verify_inline(&self, hay: &[u8], s: usize, bucket: u8) -> Option<(usize, usize)> {
        if !self.unique_fingerprints {
            return self.verify_shared(hay, s, bucket);
        }
        let mut bits = bucket;
        while bits != 0 {
            let pattern = bits.trailing_zeros() as usize;
            if let Some(end) = self.literal_at(hay, s, pattern) {
                return Some((end, pattern));
            }
            bits &= bits - 1;
        }
        None
    }

    /// [`CiTeddy::verify`] when several literals share a fingerprint bucket.
    #[inline(never)]
    fn verify_shared(&self, hay: &[u8], s: usize, bucket: u8) -> Option<(usize, usize)> {
        let mut bits = bucket;
        let mut matched = None;
        while bits != 0 {
            let fingerprint = bits.trailing_zeros() as usize;
            for &pattern in &self.bucket_literals[fingerprint] {
                if matched.is_some_and(|(_, best_pattern)| pattern >= best_pattern) {
                    break;
                }
                if let Some(end) = self.literal_at(hay, s, pattern) {
                    matched = Some((end, pattern));
                    break;
                }
            }
            bits &= bits - 1;
        }
        matched
    }

    /// Scalar fingerprint test: the set of buckets whose `fp_len`-byte fingerprint matches
    /// at `s` (mirrors the SIMD lane computation, used as the oracle and fallback).
    #[inline]
    fn fingerprint(&self, hay: &[u8], s: usize) -> u8 {
        if s + self.fp_len > hay.len() {
            return 0;
        }
        let mut acc = 0xFFu8;
        for k in 0..self.fp_len {
            let b = hay[s + k];
            acc &= self.lo[k][(b & 0x0F) as usize] & self.hi[k][(b >> 4) as usize];
        }
        acc
    }

    /// The end and index of the leftmost-first literal that starts exactly at
    /// `at`, if any.
    #[inline]
    pub(crate) fn match_at(&self, hay: &[u8], at: usize) -> Option<(usize, usize)> {
        match self.fingerprint(hay, at) {
            0 => None,
            bucket => self.verify(hay, at, bucket),
        }
    }

    /// The bounds `(start, end)` of the next leftmost-first match at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, hay: &[u8], from: usize) -> Option<(usize, usize)> {
        self.find_pattern(hay, from)
            .map(|(start, end, _)| (start, end))
    }

    /// The next match bounds and literal index.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn find_pattern(&self, hay: &[u8], from: usize) -> Option<(usize, usize, usize)> {
        match &self.probe {
            Some(_)
                if (18..34).contains(&hay.len())
                    && match self.backend {
                        #[cfg(target_arch = "x86_64")]
                        Backend::Avx2 => true,
                        #[cfg(target_arch = "aarch64")]
                        Backend::Neon => true,
                        _ => false,
                    } =>
            {
                self.find_pattern_impl::<false>(hay, from, &mut false)
            }
            Some(probe) => self.find_probed(probe, hay, from),
            None => self.find_pattern_impl::<false>(hay, from, &mut false),
        }
    }

    /// Hop between rare-byte probe hits, and fall back to the SIMD scan once the
    /// probe has produced enough false candidates in this call.
    ///
    /// Every literal carries a probe byte at `probe.offset`, which is below the
    /// shortest literal's length, so a match starting at `s` puts a probe byte at
    /// `s + probe.offset`. Visiting probe hits in order therefore visits every
    /// possible match start in order, and the first verified one is leftmost.
    fn find_probed(
        &self,
        probe: &RareProbe,
        hay: &[u8],
        from: usize,
    ) -> Option<(usize, usize, usize)> {
        const MAX_MISSES: usize = 4;
        let mut at = from;
        for miss in 0..MAX_MISSES {
            let s = if miss == 0 {
                probe.next_unfiltered(hay, at)?
            } else {
                probe.next(hay, at)?
            };
            let bucket = self.fingerprint(hay, s);
            if bucket != 0
                && let Some((end, pattern)) = self.verify(hay, s, bucket)
            {
                return Some((s, end, pattern));
            }
            at = advance_index(s);
        }
        self.find_pattern_impl::<false>(hay, at, &mut false)
    }

    /// Find a match while reporting whether the scanned prefix contained UTF-8.
    #[doc(hidden)]
    #[must_use]
    pub fn find_pattern_with_unicode_hint(
        &self,
        hay: &[u8],
        from: usize,
    ) -> (Option<(usize, usize, usize)>, bool) {
        let mut saw_non_ascii = false;
        let found = self.find_pattern_impl::<true>(hay, from, &mut saw_non_ascii);
        (found, saw_non_ascii)
    }

    fn find_pattern_impl<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        if from > hay.len() {
            return None;
        }
        match self.backend {
            #[cfg(target_arch = "x86_64")]
            // SAFETY: `Backend::Avx2` is only ever reachable when AVX2 was confirmed
            // present -- by `select_backend` in production, and by `test_backends`
            // (which filters through that same detection) in tests.
            Backend::Avx2 => unsafe { self.find_avx2::<TRACK_UNICODE>(hay, from, saw_non_ascii) },
            #[cfg(target_arch = "aarch64")]
            // SAFETY: NEON is part of the AArch64 baseline.
            Backend::Neon if self.fp_len == Self::FP => unsafe {
                self.find_neon::<TRACK_UNICODE>(hay, from, saw_non_ascii)
            },
            _ => self.find_scalar::<TRACK_UNICODE>(hay, from, saw_non_ascii),
        }
    }

    /// Count all non-overlapping leftmost-first matches.
    #[inline]
    #[must_use]
    pub fn count(&self, hay: &[u8]) -> usize {
        let mut at = 0usize;
        let mut n = 0usize;
        while let Some((_, end)) = self.find(hay, at) {
            n += 1;
            at = end;
        }
        n
    }

    #[expect(
        clippy::option_option,
        reason = "the outer option reports applicability and the inner option reports a match or retained node"
    )]
    /// Scan via a byte required by every literal once the three-byte
    /// fingerprint hits dense false candidates.
    ///
    /// Returns `Some(result)` when the scan resolved the search (either a match
    /// or proven absence through the end of `hay`), or `None` when the common
    /// byte itself is dense so the caller should resume Teddy.
    #[inline(never)]
    fn find_via_common_byte<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        common: CommonByte,
        saw_non_ascii: &mut bool,
    ) -> Option<Option<(usize, usize, usize)>> {
        const MAX_COMMON_MISSES: usize = 16;
        let Some(mut next) = from.checked_add(common.min_offset) else {
            if TRACK_UNICODE {
                *saw_non_ascii |= !hay[from..].is_ascii();
            }
            return Some(None);
        };
        let mut searched_to = from;
        let mut misses = 0usize;
        let scan_start = next;
        while next < hay.len() {
            let rest = &hay[next..];
            let rel = if !self.exact && common.byte.is_ascii_alphabetic() {
                super::memchr2(common.byte | 0x20, common.byte & !0x20, rest)
            } else {
                super::memchr(common.byte, rest)
            };
            let Some(rel) = rel else {
                if TRACK_UNICODE {
                    *saw_non_ascii |= !hay[from..].is_ascii();
                }
                return Some(None);
            };
            let hit = next + rel;
            let start_lo = hit.saturating_sub(common.max_offset).max(searched_to);
            let start_hi = hit.saturating_sub(common.min_offset);
            for s in start_lo..=start_hi {
                if s + Self::FP > hay.len() {
                    break;
                }
                let bucket = self.fingerprint(hay, s);
                if bucket != 0
                    && let Some((end, pattern)) = self.verify(hay, s, bucket)
                {
                    if TRACK_UNICODE {
                        *saw_non_ascii |= !hay[from..s].is_ascii();
                    }
                    return Some(Some((s, end, pattern)));
                }
            }
            searched_to = searched_to.max(start_hi + 1);
            next = hit + 1;
            misses += 1;
            if misses >= MAX_COMMON_MISSES && misses * 64 > next - scan_start {
                return None;
            }
        }
        if TRACK_UNICODE {
            *saw_non_ascii |= !hay[from..].is_ascii();
        }
        Some(None)
    }

    fn find_scalar<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        let mut s = from;
        while s + self.fp_len <= hay.len() {
            if TRACK_UNICODE {
                *saw_non_ascii |= !hay[s].is_ascii();
            }
            let bucket = self.fingerprint(hay, s);
            if bucket != 0
                && let Some((end, pattern)) = self.verify(hay, s, bucket)
            {
                return Some((s, end, pattern));
            }
            s = advance_index(s);
        }
        if TRACK_UNICODE {
            *saw_non_ascii |= hay[s..].iter().any(|byte| !byte.is_ascii());
        }
        None
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_short_avx2<const TRACK_UNICODE: bool, const THIRD: usize>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        use core::arch::x86_64::*;

        let lo0 = load128(&self.lo[0]);
        let hi0 = load128(&self.hi[0]);
        let lo1 = load128(&self.lo[1]);
        let hi1 = load128(&self.hi[1]);
        let lo_last = load128(&self.lo[THIRD]);
        let hi_last = load128(&self.hi[THIRD]);
        let low_mask = _mm_set1_epi8(0x0F);
        let lookup = |input, lo, hi| {
            let low = _mm_and_si128(input, low_mask);
            let high = _mm_and_si128(_mm_srli_epi16(input, 4), low_mask);
            _mm_and_si128(_mm_shuffle_epi8(lo, low), _mm_shuffle_epi8(hi, high))
        };
        let mut decided = from;
        for at in [from, hay.len() - (16 + THIRD)] {
            let window = &hay[at..at + 16 + THIRD];
            if TRACK_UNICODE {
                *saw_non_ascii |= !window.is_ascii();
            }
            let first = lookup(load128(window.first_chunk().expect("16 bytes")), lo0, hi0);
            let second = lookup(
                load128(window[1..].first_chunk().expect("16 bytes")),
                lo1,
                hi1,
            );
            let third = lookup(
                load128(window.last_chunk().expect("16 bytes")),
                lo_last,
                hi_last,
            );
            let tied = _mm_and_si128(_mm_and_si128(first, second), third);
            // The final window can overlap starts that the first window rejected.
            let mask = !(_mm_movemask_epi8(_mm_cmpeq_epi8(tied, _mm_setzero_si128())) as u32)
                & 0xFFFF
                & (u32::MAX << (decided - at));
            if mask != 0 {
                let mut buckets = [0u8; 16];
                // SAFETY: the unaligned store writes exactly these 16 bytes.
                unsafe { _mm_storeu_si128(buckets.as_mut_ptr().cast(), tied) };
                if let Some(found) = self.verify_lanes(hay, at, &buckets, mask) {
                    return Some(found);
                }
            }
            decided = at + 16;
            if decided + THIRD + 1 > hay.len() {
                break;
            }
        }
        None
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_avx2<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        if self.fp_len == 2 {
            if let Some(fast) = &self.fast_2byte
                && hay.len().saturating_sub(from) >= 32 + fast.offset
            {
                return self.find_avx2_2byte::<TRACK_UNICODE>(hay, from, fast, saw_non_ascii);
            }
            return self.find_scalar::<TRACK_UNICODE>(hay, from, saw_non_ascii);
        }
        if let Some(fast) = &self.fast_2byte
            && hay.len().saturating_sub(from) >= 4 * 32 + fast.offset
        {
            return self.find_avx2_2byte::<TRACK_UNICODE>(hay, from, fast, saw_non_ascii);
        }
        self.find_avx2_3byte::<TRACK_UNICODE>(hay, from, saw_non_ascii)
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_avx2_2byte<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        fast: &Fast2Byte,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        use core::arch::x86_64::*;
        const LANES: usize = 32;
        let mut base = from + fast.offset;
        if TRACK_UNICODE && fast.offset > 0 {
            *saw_non_ascii |= !hay[from..base].is_ascii();
        }
        let lo0 = bcast(&fast.lo[0]);
        let hi0 = bcast(&fast.hi[0]);
        let lo1 = bcast(&fast.lo[1]);
        let hi1 = bcast(&fast.hi[1]);
        let low_mask = _mm256_set1_epi8(0x0F);
        let mut prev0 = _mm256_setzero_si256();
        macro_rules! ending_block2 {
            ($block:expr) => {{
                let block: &[u8; LANES] = $block;
                let raw = load256(block);
                if TRACK_UNICODE {
                    *saw_non_ascii |= _mm256_movemask_epi8(raw) != 0;
                }
                let lo_nib = _mm256_and_si256(raw, low_mask);
                let hi_nib = _mm256_and_si256(_mm256_srli_epi16(raw, 4), low_mask);
                let m0 = _mm256_and_si256(
                    _mm256_shuffle_epi8(lo0, lo_nib),
                    _mm256_shuffle_epi8(hi0, hi_nib),
                );
                let one =
                    _mm256_alignr_epi8::<15>(m0, _mm256_permute2x128_si256::<0x21>(prev0, m0));
                prev0 = m0;
                let m1 = _mm256_and_si256(
                    _mm256_shuffle_epi8(lo1, lo_nib),
                    _mm256_shuffle_epi8(hi1, hi_nib),
                );
                _mm256_and_si256(m1, one)
            }};
        }
        let mut noisy_windows = 0usize;
        let (windows, _) = hay[base..].as_chunks::<{ 4 * LANES }>();
        for (window_index, window) in windows.iter().enumerate() {
            let (blocks, _) = window.as_chunks::<LANES>();
            let e0 = ending_block2!(&blocks[0]);
            let e1 = ending_block2!(&blocks[1]);
            let e2 = ending_block2!(&blocks[2]);
            let e3 = ending_block2!(&blocks[3]);
            let any = _mm256_or_si256(_mm256_or_si256(e0, e1), _mm256_or_si256(e2, e3));
            if _mm256_testz_si256(any, any) == 0 {
                for (sub, ending) in [e0, e1, e2, e3].into_iter().enumerate() {
                    if _mm256_testz_si256(ending, ending) == 0 {
                        let at = (base + sub * LANES).wrapping_sub(1 + fast.offset);
                        let is_zero = _mm256_cmpeq_epi8(ending, _mm256_setzero_si256());
                        let mask = (!_mm256_movemask_epi8(is_zero)) as u32;
                        if mask != 0 {
                            let buckets = lane_bytes(ending);
                            if let Some(found) = self.verify_lanes(hay, at, &buckets, mask) {
                                return Some(found);
                            }
                        }
                    }
                }
                noisy_windows += 1;
                if self.fp_len == Self::FP && noisy_windows >= 8 && noisy_windows * 3 > window_index
                {
                    let resume = base + 4 * LANES - 1 - fast.offset;
                    return self.find_avx2_3byte::<TRACK_UNICODE>(hay, resume, saw_non_ascii);
                }
            }
            base += 4 * LANES;
        }
        while let Some(block) = chunk::<LANES>(hay, base) {
            let ending = ending_block2!(block);
            if _mm256_testz_si256(ending, ending) == 0 {
                let at = base.wrapping_sub(1 + fast.offset);
                let is_zero = _mm256_cmpeq_epi8(ending, _mm256_setzero_si256());
                let mask = (!_mm256_movemask_epi8(is_zero)) as u32;
                if mask != 0 {
                    let buckets = lane_bytes(ending);
                    if let Some(found) = self.verify_lanes(hay, at, &buckets, mask) {
                        return Some(found);
                    }
                }
            }
            base += LANES;
        }
        let resume = base - 1 - fast.offset;
        self.find_scalar::<TRACK_UNICODE>(hay, resume, saw_non_ascii)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_avx2_3byte<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        use core::arch::x86_64::*;
        if hay.len() < 32 {
            if self.short_fourth && chunk::<19>(hay, from).is_some() {
                return self.find_short_avx2::<TRACK_UNICODE, 3>(hay, from, saw_non_ascii);
            }
            if chunk::<18>(hay, from).is_some() {
                return self.find_short_avx2::<TRACK_UNICODE, 2>(hay, from, saw_non_ascii);
            }
        }
        const LANES: usize = 32;
        let mut base = from;
        let lo0 = bcast(&self.lo[0]);
        let hi0 = bcast(&self.hi[0]);
        let lo1 = bcast(&self.lo[1]);
        let hi1 = bcast(&self.hi[1]);
        let lo2 = bcast(&self.lo[2]);
        let hi2 = bcast(&self.hi[2]);
        let low_mask = _mm256_set1_epi8(0x0F);
        // The buckets whose fingerprint starts at each lane of `window`.
        macro_rules! tied_block {
            ($window:expr) => {{
                let window: &[u8; LANES + 2] = $window;
                let c0 = window.first_chunk::<LANES>().expect("window fits");
                let c1 = window[1..].first_chunk::<LANES>().expect("window fits");
                let c2 = window.last_chunk::<LANES>().expect("window fits");
                let c0 = teddy_match(load256(c0), lo0, hi0, low_mask);
                let c1 = teddy_match(load256(c1), lo1, hi1, low_mask);
                let c2 = teddy_match(load256(c2), lo2, hi2, low_mask);
                _mm256_and_si256(_mm256_and_si256(c0, c1), c2)
            }};
        }
        macro_rules! verify_block {
            ($at:expr, $tied:expr) => {
                verify_block!($at, $tied, u32::MAX)
            };
            ($at:expr, $tied:expr, $lanes:expr) => {{
                let at = $at;
                let tied = $tied;
                // Lanes with any bucket bit set are candidates.
                let is_zero = _mm256_cmpeq_epi8(tied, _mm256_setzero_si256());
                let mask = (!_mm256_movemask_epi8(is_zero)) as u32 & $lanes;
                if mask != 0 {
                    // One store keeps the per-lane bucket bytes the vector has already
                    // computed. The alternative is three scalar table loads and three ANDs
                    // per candidate to re-derive a byte we are holding in a register, and a
                    // verify that then walks every literal instead of the one or two the
                    // fingerprint actually named.
                    let buckets = lane_bytes(tied);
                    if let Some(found) = self.verify_lanes(hay, at, &buckets, mask) {
                        return Some(found);
                    }
                }
            }};
        }
        // `tied_block` needs three loads and three nibble splits per 32 bytes, and
        // this form needs one of each. It aligns every lane to the *last*
        // fingerprint byte: it takes byte 2's matches from this block and shifts
        // byte 1's by one lane and byte 0's by two, carrying the lanes that cross
        // from the previous block. Lane `i` of the block at `at` is therefore the
        // candidate that starts at `at + i - 2`. The carries start at zero, so no
        // candidate starts before `from`.
        let mut prev0 = _mm256_setzero_si256();
        let mut prev1 = _mm256_setzero_si256();
        macro_rules! ending_block {
            ($block:expr) => {{
                let block: &[u8; LANES] = $block;
                let raw = load256(block);
                if TRACK_UNICODE {
                    *saw_non_ascii |= _mm256_movemask_epi8(raw) != 0;
                }
                let lo_nib = _mm256_and_si256(raw, low_mask);
                let hi_nib = _mm256_and_si256(_mm256_srli_epi16(raw, 4), low_mask);
                let byte_match = |lo, hi| {
                    _mm256_and_si256(
                        _mm256_shuffle_epi8(lo, lo_nib),
                        _mm256_shuffle_epi8(hi, hi_nib),
                    )
                };
                let m0 = byte_match(lo0, hi0);
                // `[prev.hi, cur.lo]`, so that a per-lane `alignr` shifts the
                // whole 256-bit register: lane `i` gets `(prev ++ cur)[32 + i - n]`.
                let two =
                    _mm256_alignr_epi8::<14>(m0, _mm256_permute2x128_si256::<0x21>(prev0, m0));
                prev0 = m0;
                let m1 = byte_match(lo1, hi1);
                let one =
                    _mm256_alignr_epi8::<15>(m1, _mm256_permute2x128_si256::<0x21>(prev1, m1));
                prev1 = m1;
                let m01 = _mm256_and_si256(one, two);
                let m2 = byte_match(lo2, hi2);
                _mm256_and_si256(m2, m01)
            }};
        }
        // Four blocks per test: OR-reduce all four into one register so the
        // table registers never spill, and only re-evaluate the window on a hit.
        let mut scanned = false;
        let mut misses = 0u32;
        let mut noisy_windows = 0usize;
        let mut allow_common = self.common_byte.is_some();
        let (windows, _) = hay[base..].as_chunks::<{ 4 * LANES }>();
        for (window_index, window) in windows.iter().enumerate() {
            let (blocks, _) = window.as_chunks::<LANES>();
            let saved_prev0 = prev0;
            let saved_prev1 = prev1;
            let mut any = ending_block!(&blocks[0]);
            any = _mm256_or_si256(any, ending_block!(&blocks[1]));
            any = _mm256_or_si256(any, ending_block!(&blocks[2]));
            any = _mm256_or_si256(any, ending_block!(&blocks[3]));
            if _mm256_testz_si256(any, any) == 0 {
                prev0 = saved_prev0;
                prev1 = saved_prev1;
                for (sub, block) in blocks.iter().enumerate() {
                    let ending = ending_block!(block);
                    if _mm256_testz_si256(ending, ending) == 0 {
                        let at = (base + sub * LANES).wrapping_sub(2);
                        let is_zero = _mm256_cmpeq_epi8(ending, _mm256_setzero_si256());
                        let mask = (!_mm256_movemask_epi8(is_zero)) as u32;
                        if mask != 0 {
                            let buckets = lane_bytes(ending);
                            if let Some(found) = self.verify_lanes(hay, at, &buckets, mask) {
                                return Some(found);
                            }
                            if allow_common {
                                misses = misses.saturating_add(mask.count_ones());
                                if misses >= 16
                                    && let Some(common) = self.common_byte
                                {
                                    let next_start = at.wrapping_add(LANES);
                                    if next_start < hay.len() {
                                        if let Some(found) = self
                                            .find_via_common_byte::<TRACK_UNICODE>(
                                                hay,
                                                next_start,
                                                common,
                                                saw_non_ascii,
                                            )
                                        {
                                            return found;
                                        }
                                        allow_common = false;
                                    }
                                }
                            }
                        }
                    }
                }
                noisy_windows += 1;
                if self.short_fourth && noisy_windows >= 4 && noisy_windows * 32 > window_index {
                    let resume = base + 4 * LANES - 2;
                    return self.find_avx2_4byte::<TRACK_UNICODE>(hay, resume, saw_non_ascii);
                }
            }
            base += 4 * LANES;
            scanned = true;
        }
        while let Some(block) = chunk::<LANES>(hay, base) {
            let ending = ending_block!(block);
            verify_block!(base.wrapping_sub(2), ending);
            base += LANES;
            scanned = true;
        }
        // Every start before `resume` is decided.
        let resume = if scanned { base - 2 } else { from };
        // Finish with one block that ends at the haystack's end. It overlaps
        // positions already scanned, so their lanes are masked off. No literal
        // starts in the last `FP - 1` positions, which the block does not cover.
        let Some(start) = hay.len().checked_sub(LANES + 2) else {
            return self.find_scalar::<TRACK_UNICODE>(hay, resume, saw_non_ascii);
        };
        if TRACK_UNICODE {
            *saw_non_ascii |= !hay[base..].is_ascii();
        }
        if resume + Self::FP > hay.len() {
            return None;
        }
        let window = hay[start..]
            .first_chunk::<{ LANES + 2 }>()
            .expect("window fits");
        let tied = tied_block!(window);
        // `resume > start`, because the loops above stopped, and
        // `resume + FP <= len`, so the shift is below 32.
        verify_block!(start, tied, u32::MAX << (resume - start));
        None
    }

    /// Four-byte 128-byte-window AVX2 Teddy scan used when the three-byte
    /// fingerprint hits frequent false candidates and every literal is at least
    /// four bytes long.
    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_avx2_4byte<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        use core::arch::x86_64::*;

        const LANES: usize = 32;
        let mut base = from;
        let lo0 = bcast(&self.lo[0]);
        let hi0 = bcast(&self.hi[0]);
        let lo1 = bcast(&self.lo[1]);
        let hi1 = bcast(&self.hi[1]);
        let lo2 = bcast(&self.lo[2]);
        let hi2 = bcast(&self.hi[2]);
        let lo3 = bcast(&self.lo[3]);
        let hi3 = bcast(&self.hi[3]);
        let low_mask = _mm256_set1_epi8(0x0F);
        let mut prev0 = _mm256_setzero_si256();
        let mut prev1 = _mm256_setzero_si256();
        let mut prev2 = _mm256_setzero_si256();
        macro_rules! ending_block4 {
            ($block:expr) => {{
                let block: &[u8; LANES] = $block;
                let raw = load256(block);
                if TRACK_UNICODE {
                    *saw_non_ascii |= _mm256_movemask_epi8(raw) != 0;
                }
                let lo_nib = _mm256_and_si256(raw, low_mask);
                let hi_nib = _mm256_and_si256(_mm256_srli_epi16(raw, 4), low_mask);
                let byte_match = |lo, hi| {
                    _mm256_and_si256(
                        _mm256_shuffle_epi8(lo, lo_nib),
                        _mm256_shuffle_epi8(hi, hi_nib),
                    )
                };
                let m0 = byte_match(lo0, hi0);
                let three =
                    _mm256_alignr_epi8::<13>(m0, _mm256_permute2x128_si256::<0x21>(prev0, m0));
                prev0 = m0;
                let m1 = byte_match(lo1, hi1);
                let two =
                    _mm256_alignr_epi8::<14>(m1, _mm256_permute2x128_si256::<0x21>(prev1, m1));
                prev1 = m1;
                let m2 = byte_match(lo2, hi2);
                let one =
                    _mm256_alignr_epi8::<15>(m2, _mm256_permute2x128_si256::<0x21>(prev2, m2));
                prev2 = m2;
                let m3 = byte_match(lo3, hi3);
                _mm256_and_si256(_mm256_and_si256(three, two), _mm256_and_si256(one, m3))
            }};
        }
        let mut scanned = false;
        let (windows, _) = hay[base..].as_chunks::<{ 4 * LANES }>();
        for window in windows {
            let (blocks, _) = window.as_chunks::<LANES>();
            let saved_prev0 = prev0;
            let saved_prev1 = prev1;
            let saved_prev2 = prev2;
            let mut any = ending_block4!(&blocks[0]);
            any = _mm256_or_si256(any, ending_block4!(&blocks[1]));
            any = _mm256_or_si256(any, ending_block4!(&blocks[2]));
            any = _mm256_or_si256(any, ending_block4!(&blocks[3]));
            if _mm256_testz_si256(any, any) == 0 {
                prev0 = saved_prev0;
                prev1 = saved_prev1;
                prev2 = saved_prev2;
                for (sub, block) in blocks.iter().enumerate() {
                    let ending = ending_block4!(block);
                    if _mm256_testz_si256(ending, ending) == 0 {
                        let at = (base + sub * LANES).wrapping_sub(3);
                        let is_zero = _mm256_cmpeq_epi8(ending, _mm256_setzero_si256());
                        let mask = (!_mm256_movemask_epi8(is_zero)) as u32;
                        if mask != 0 {
                            let buckets = lane_bytes(ending);
                            if let Some(found) = self.verify_lanes(hay, at, &buckets, mask) {
                                return Some(found);
                            }
                        }
                    }
                }
            }
            base += 4 * LANES;
            scanned = true;
        }
        while let Some(block) = chunk::<LANES>(hay, base) {
            let ending = ending_block4!(block);
            let is_zero = _mm256_cmpeq_epi8(ending, _mm256_setzero_si256());
            let mask = (!_mm256_movemask_epi8(is_zero)) as u32;
            if mask != 0 {
                let buckets = lane_bytes(ending);
                if let Some(found) = self.verify_lanes(hay, base.wrapping_sub(3), &buckets, mask) {
                    return Some(found);
                }
            }
            base += LANES;
            scanned = true;
        }
        let resume = if scanned { base - 3 } else { from };
        self.find_scalar::<TRACK_UNICODE>(hay, resume, saw_non_ascii)
    }

    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    fn find_neon<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        use core::arch::aarch64::*;
        const LANES: usize = 16;
        let n = hay.len();
        let mut base = from;
        let lo0 = load_neon(&self.lo[0]);
        let hi0 = load_neon(&self.hi[0]);
        let lo1 = load_neon(&self.lo[1]);
        let hi1 = load_neon(&self.hi[1]);
        let lo2 = load_neon(&self.lo[2]);
        let hi2 = load_neon(&self.hi[2]);
        let low_mask = vdupq_n_u8(0x0F);
        while base + LANES + 2 <= n
            && let (Some(b0), Some(b1), Some(b2)) = (
                chunk::<LANES>(hay, base),
                chunk::<LANES>(hay, base + 1),
                chunk::<LANES>(hay, base + 2),
            )
        {
            if TRACK_UNICODE {
                *saw_non_ascii |= b0.iter().any(|byte| !byte.is_ascii());
            }
            let v0 = load_neon(b0);
            let v1 = load_neon(b1);
            let v2 = load_neon(b2);
            let c0 = teddy_match_neon(v0, lo0, hi0, low_mask);
            let c1 = teddy_match_neon(v1, lo1, hi1, low_mask);
            let c2 = teddy_match_neon(v2, lo2, hi2, low_mask);
            let tied = vandq_u8(vandq_u8(c0, c1), c2);
            // Lanes with any bucket bit set are candidates (0xFF where nonzero).
            let mut mask = neon_mask_nibbles(vtstq_u8(tied, tied));
            if mask != 0 {
                // See `find_avx2`: keep the bucket bytes rather than re-deriving them.
                let buckets = lane_bytes_neon(tied);
                while mask != 0 {
                    let i = mask.trailing_zeros() as usize >> 2;
                    let s = base + i;
                    if let Some((end, pattern)) = self.verify(hay, s, buckets[i]) {
                        return Some((s, end, pattern));
                    }
                    mask &= !(0xFu64 << (i << 2));
                }
            }
            base += LANES;
        }
        self.find_scalar::<TRACK_UNICODE>(hay, base, saw_non_ascii)
    }
}

/// Broadcast a 16-byte PSHUFB table into both 128-bit lanes of a `__m256i`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn bcast(table: &[u8; 16]) -> core::arch::x86_64::__m256i {
    use core::arch::x86_64::*;
    let half = load128(table);
    _mm256_set_m128i(half, half)
}

/// The 32 per-lane bucket bytes of a vector, as an array.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn lane_bytes(v: core::arch::x86_64::__m256i) -> [u8; 32] {
    use core::arch::x86_64::*;
    let mut out = [0u8; 32];
    // SAFETY: `out` is exactly the 32 bytes the store writes, and the unaligned form
    // imposes no alignment requirement on the destination.
    unsafe { _mm256_storeu_si256(out.as_mut_ptr().cast(), v) };
    out
}

/// The 16 per-lane bucket bytes of a vector, as an array. Mirrors [`lane_bytes`].
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
fn lane_bytes_neon(v: core::arch::aarch64::uint8x16_t) -> [u8; 16] {
    use core::arch::aarch64::*;
    let mut out = [0u8; 16];
    // SAFETY: `out` is exactly the 16 bytes the store writes.
    unsafe { vst1q_u8(out.as_mut_ptr(), v) };
    out
}

/// Per-lane: the bucket bits whose byte matches, via low/high nibble PSHUFB lookups.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn teddy_match(
    v: core::arch::x86_64::__m256i,
    lo: core::arch::x86_64::__m256i,
    hi: core::arch::x86_64::__m256i,
    low_mask: core::arch::x86_64::__m256i,
) -> core::arch::x86_64::__m256i {
    use core::arch::x86_64::*;
    // Pure register operations, so no memory access and hence no `unsafe`.
    let lo_nib = _mm256_and_si256(v, low_mask);
    let hi_nib = _mm256_and_si256(_mm256_srli_epi16(v, 4), low_mask);
    _mm256_and_si256(
        _mm256_shuffle_epi8(lo, lo_nib),
        _mm256_shuffle_epi8(hi, hi_nib),
    )
}

/// Per-lane: the bucket bits whose byte matches, via low/high nibble table lookups
/// (`vqtbl1q_u8` is the NEON analogue of x86 `PSHUFB`, looking each nibble up in the
/// full 16-byte table). Mirrors [`teddy_match`].
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
fn teddy_match_neon(
    v: core::arch::aarch64::uint8x16_t,
    lo: core::arch::aarch64::uint8x16_t,
    hi: core::arch::aarch64::uint8x16_t,
    low_mask: core::arch::aarch64::uint8x16_t,
) -> core::arch::aarch64::uint8x16_t {
    use core::arch::aarch64::*;
    // Pure register operations; NEON is part of the AArch64 baseline.
    let lo_nib = vandq_u8(v, low_mask);
    // `vshrq_n_u8` shifts each byte independently (unlike x86's 16-bit shift), so the
    // high nibble is already isolated; the mask keeps parity with `teddy_match`.
    let hi_nib = vandq_u8(vshrq_n_u8(v, 4), low_mask);
    vandq_u8(vqtbl1q_u8(lo, lo_nib), vqtbl1q_u8(hi, hi_nib))
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::field_reassign_with_default,
        clippy::unwrap_used,
        clippy::unreadable_literal,
        clippy::manual_let_else,
        clippy::needless_pass_by_value,
        clippy::needless_for_each,
        reason = "test"
    )]
    use alloc::vec::Vec;

    use super::super::test_alphabet::{HAYSTACK_BYTES, PATTERN_BYTES, folds_disagree};
    use super::*;
    use alloc::string::String;

    #[test]
    fn fingerprint_of_a_truncated_tail_matches_nothing() {
        let t = CiTeddy::new(&["abc", "def"]).unwrap();
        // Fewer than `FP` bytes remain, so no bucket can be confirmed.
        let hay = b"ab";
        assert_eq!(t.fingerprint(hay, 1), 0);
        assert_eq!(t.fingerprint(hay, hay.len()), 0);
    }

    use super::super::rng::Rng;

    #[test]
    fn citeddy_basic() {
        let t = CiTeddy::new(&["Sherlock", "Holmes", "Watson"]).unwrap();
        let hay = b"... holmes met WATSON and sherlock ...";
        assert_eq!(t.find(hay, 0), Some((4, 10))); // holmes
        assert_eq!(t.find(hay, 10), Some((15, 21))); // WATSON
        assert_eq!(t.find(hay, 21), Some((26, 34))); // sherlock
        assert_eq!(t.find(hay, 34), None);
    }

    #[test]
    fn citeddy_priority_and_count() {
        // First-listed wins at the same position.
        let t = CiTeddy::new(&["abc", "abcd"]).unwrap();
        assert_eq!(t.find(b"zzABCDzz", 0), Some((2, 5)));
        let t2 = CiTeddy::new(&["foo", "bar"]).unwrap();
        assert_eq!(t2.count(b"foo FOO bar BAR FoO"), 5);
    }

    #[test]
    fn rare_probe_falls_back_to_the_scan_after_false_hits() {
        let t = CiTeddy::new(&["Qxa", "qyb"]).unwrap();
        let probe = t.probe.expect("q is rare enough to probe");
        assert_eq!(probe.parts(), (0, &b"qQ"[..]));
        // Many `q` hits that fail the fingerprint, then matches both before and after
        // the scan takes over.
        let mut hay = b"qz Qz qq QQ qzz QX ".repeat(6);
        hay.extend_from_slice(b"..QYB..qxa");
        let want = semantic_find(&t, &hay, 0);
        assert_eq!(want, Some((hay.len() - 10 + 2, hay.len() - 10 + 5)));
        assert_eq!(t.find(&hay, 0), want);
        assert_eq!(
            t.find(&hay, want.unwrap().1),
            Some((hay.len() - 3, hay.len()))
        );
        assert_eq!(t.count(&hay), 2);
        assert!(CiTeddy::new(&["the", "she"]).unwrap().probe.is_none());
        let exact = CiTeddy::new_exact(&["CUI", "CIF"]).unwrap();
        let probe = exact
            .probe
            .expect("an exact capital is a single probe byte");
        assert_eq!(probe.parts(), (0, &b"C"[..]));
        assert_eq!(exact.find(b"cui cif CIf CIF", 0), Some((12, 15)));
    }

    #[test]
    fn citeddy_rejects_unbuildable() {
        assert!(CiTeddy::new(&["a"]).is_none()); // shorter than `FP` bytes
        assert!(CiTeddy::new(&["aa"]).is_none()); // still shorter, at `FP - 1`
        assert!(CiTeddy::new(&["aa", "bb", "cc", "dd", "ee", "ff", "gg", "hh", "ii"]).is_none()); // > 8
    }

    #[test]
    fn citeddy_groups_more_than_eight_literals_by_fingerprint() {
        let patterns = [
            "aac", "aac-lc", "aac.lc", "aac2.0", "aac.2.0", "ac3", "ac3.5.1", "dd51", "dd5.1",
        ];
        let teddy = CiTeddy::new(&patterns).unwrap();
        assert_eq!(teddy.find(b"xx AAC.2.0 yy", 0), Some((3, 6)));
        assert_eq!(teddy.count(b"AAC AAC-LC AC3.5.1 DD51"), 4);
    }

    /// The leftmost-first answer, derived from the literals alone.
    ///
    /// This is the oracle `find_scalar` cannot be. `find_scalar` reaches its
    /// answer through `fingerprint`, which reads `self.lo`/`self.hi` — the very
    /// tables the vector paths read — so comparing the two can only ever find a
    /// *disagreement*, never an error they share. The `CiTeddy` fold defect was
    /// exactly such a shared error: the tables were built with one fold and
    /// consulted with another, every path agreed, and every path was wrong.
    ///
    /// Here there is no fingerprint at all: try every position in order, and at
    /// each try the literals in priority order. Slow, and that is the point — it
    /// restates *what a match is* rather than how the scan finds one.
    fn semantic_find(t: &CiTeddy, hay: &[u8], from: usize) -> Option<(usize, usize)> {
        (from..=hay.len()).find_map(|s| {
            t.literals.iter().find_map(|lit| {
                let end = s + lit.len();
                let window = hay.get(s..end)?;
                let found = if t.exact {
                    window == &**lit
                } else {
                    window.eq_ignore_ascii_case(lit)
                };
                found.then_some((s, end))
            })
        })
    }

    /// Every backend, against an oracle that shares nothing with any of them.
    #[test]
    fn every_backend_agrees_with_the_semantic_oracle() {
        let mut rng = Rng(0x13198A2E03707344);
        for _ in 0..300 {
            let np = 1 + (rng.next() % 8) as usize;
            let pats: Vec<String> = (0..np)
                .map(|_| {
                    let l = 3 + (rng.next() % 15) as usize;
                    (0..l)
                        .map(|_| PATTERN_BYTES[(rng.next() as usize) % PATTERN_BYTES.len()] as char)
                        .collect()
                })
                .collect();
            let refs: Vec<&str> = pats.iter().map(String::as_str).collect();
            let exact = rng.next().is_multiple_of(2);
            let built = if exact {
                CiTeddy::new_exact(&refs)
            } else {
                CiTeddy::new(&refs)
            };
            let Some(mut t) = built else {
                continue;
            };
            // Long enough that every vector path runs its chunk loop and its tail.
            let len = (rng.next() % 250) as usize;
            let hay: Vec<u8> = (0..len)
                .map(|_| HAYSTACK_BYTES[(rng.next() as usize) % HAYSTACK_BYTES.len()])
                .collect();
            for &from in &[0usize, 1, 9, 33] {
                if from > hay.len() {
                    continue;
                }
                let want = semantic_find(&t, &hay, from);
                let probe = t.probe;
                for &backend in &super::super::backend::test_backends() {
                    t.backend = backend;
                    for probe in [probe, None] {
                        t.probe = probe;
                        assert_eq!(
                            t.find(&hay, from),
                            want,
                            "backend {backend:?} exact {exact} probe {probe:?} pats={pats:?} from={from} hay={:?}",
                            String::from_utf8_lossy(&hay)
                        );
                    }
                }
            }
        }
    }

    /// The fold disagreement, driven through the whole matcher on every backend.
    ///
    /// `every_backend_agrees_with_the_semantic_oracle` covers this in the
    /// aggregate; this pins it directly, byte by byte, so a regression names the
    /// offending byte rather than a random needle that happens to contain one.
    #[test]
    fn a_literal_whose_folds_disagree_is_still_found_by_every_backend() {
        for byte in (0u16..256).map(|b| b as u8).filter(|&b| folds_disagree(b)) {
            // Built by hand: a literal carrying an arbitrary byte is not a `&str`.
            let lit = alloc::vec![b'x', byte, b'y', b'z'];
            let mut t = CiTeddy::new(&["zzzz"]).unwrap();
            t.literals = alloc::vec![lit.clone().into_boxed_slice()];
            t.keys = alloc::vec![CiTeddy::key(&lit, false)];
            t.lo = [[0; 16]; 4];
            t.hi = [[0; 16]; 4];
            t.probe = None;
            for (k, &b) in lit.iter().take(4).enumerate() {
                t.add_fingerprint_byte(k, b, 1);
            }
            // Padded past a 32-byte lane so the AVX2 chunk loop, not the tail,
            // is what has to find it.
            let mut hay = alloc::vec![b'.'; 40];
            hay.extend_from_slice(&lit);
            hay.extend_from_slice(&[b'.'; 8]);
            let want = semantic_find(&t, &hay, 0);
            assert_eq!(want, Some((40, 44)), "the oracle must see byte {byte:#04x}");
            for &backend in &super::super::backend::test_backends() {
                t.backend = backend;
                assert_eq!(
                    t.find(&hay, 0),
                    want,
                    "backend {backend:?} byte {byte:#04x}"
                );
            }
        }
    }

    /// A literal at every offset across several block boundaries, so the lanes the
    /// vector scans carry between blocks are each exercised, along with `from`
    /// one past the literal's start, which the carry must not report.
    #[test]
    fn a_literal_straddling_each_block_boundary_is_found_once() {
        let mut t = CiTeddy::new(&["abcd", "xyz"]).unwrap();
        t.probe = None;
        for at in 0..200 {
            let mut hay = alloc::vec![b'.'; 210];
            hay[at..at + 4].copy_from_slice(b"aBcD");
            for &backend in &super::super::backend::test_backends() {
                t.backend = backend;
                for from in [0, at.saturating_sub(1), at] {
                    assert_eq!(
                        t.find(&hay, from),
                        Some((at, at + 4)),
                        "{backend:?} {at} {from}"
                    );
                }
                assert_eq!(t.find(&hay, at + 1), None, "{backend:?} {at}");
            }
        }
    }

    #[test]
    fn short_vector_windows_preserve_priority_tail_candidates_and_unicode_hints() {
        for patterns in [
            &["ace.rim", "dot.rim"][..],
            &["abc-long", "abc", "xy_z"][..],
            &["abcd-long", "abcd", "abXd", "xy_z"][..],
            &["abcd", "abcd-long", "abXd", "xy_z"][..],
            &["abc_", "abcd"][..],
            &[
                "abcd-a", "abce-a", "abcf-a", "abcg-a", "abch-a", "abci-a", "abcj-a", "abck-a",
                "abcl-a", "abcm-a",
            ][..],
        ] {
            for exact in [false, true] {
                let mut teddy = if exact {
                    CiTeddy::new_exact(patterns)
                } else {
                    CiTeddy::new(patterns)
                }
                .expect("short literal set");
                for &backend in &super::super::backend::test_backends() {
                    teddy.backend = backend;
                    for len in 17..=35 {
                        for item in [
                            "ACE.RIM",
                            "dot.rim",
                            "abc-long",
                            "abc!long",
                            "xy_z",
                            "ABCD-LONG",
                            "abch-a",
                            "abxh-a",
                            "abqd",
                            "ABC_",
                            "abc\x7F",
                        ] {
                            for at in 0..=len - item.len() {
                                let mut hay = alloc::vec![b'!'; len];
                                hay[at..at + item.len()].copy_from_slice(item.as_bytes());
                                if at > 0 {
                                    hay[at - 1] = 0xFF;
                                }
                                for from in [0, 1, at, at + 1, len, len + 1, usize::MAX] {
                                    let expected = semantic_find(&teddy, &hay, from);
                                    assert_eq!(
                                        teddy
                                            .find_pattern(&hay, from)
                                            .map(|(start, end, _)| (start, end)),
                                        expected,
                                        "{backend:?} {exact} {len} {at} {from}"
                                    );
                                    let (actual, saw_non_ascii) =
                                        teddy.find_pattern_with_unicode_hint(&hay, from);
                                    assert_eq!(
                                        actual.map(|(start, end, _)| (start, end)),
                                        expected
                                    );
                                    if !saw_non_ascii && from <= len {
                                        let end = expected.map_or(len, |(start, _)| start);
                                        assert!(hay[from..end].is_ascii());
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn citeddy_random_against_scalar() {
        let mut rng = Rng(0x243F6A8885A308D3);
        for _ in 0..300 {
            let np = 1 + (rng.next() % 8) as usize;
            let pats: Vec<String> = (0..np)
                .map(|_| {
                    let l = 3 + (rng.next() % 5) as usize;
                    (0..l)
                        .map(|_| PATTERN_BYTES[(rng.next() as usize) % PATTERN_BYTES.len()] as char)
                        .collect()
                })
                .collect();
            let refs: Vec<&str> = pats.iter().map(String::as_str).collect();
            let t = match CiTeddy::new(&refs) {
                Some(t) => t,
                None => continue,
            };
            let len = (rng.next() % 250) as usize;
            let hay: Vec<u8> = (0..len)
                .map(|_| HAYSTACK_BYTES[(rng.next() as usize) % HAYSTACK_BYTES.len()])
                .collect();
            for &from in &[0usize, 1, 9, 33] {
                if from > hay.len() {
                    continue;
                }
                assert_eq!(
                    t.find_scalar::<false>(&hay, from, &mut false),
                    t.find_pattern(&hay, from),
                    "pats={pats:?} from={from} hay={:?}",
                    String::from_utf8_lossy(&hay)
                );
            }
        }
    }

    /// The bucket restriction is the whole of P14: `verify` no longer walks every
    /// literal, only the ones the fingerprint named. That is only sound if a literal
    /// which matches at `s` *always* has its bucket bit set. Pin it by comparing
    /// against a verify that ignores the bucket entirely.
    #[test]
    fn restricting_the_verify_to_the_bucket_never_loses_a_match() {
        let t = CiTeddy::new(&["a_b", "abc", "ABCD", "x\x7fy", "a@b", "hello", "HeLLoX"]).unwrap();
        let verify_every_literal = |hay: &[u8], s: usize| -> Option<(usize, usize)> {
            t.literals.iter().enumerate().find_map(|(pattern, lit)| {
                let end = s + lit.len();
                (end <= hay.len() && hay[s..end].eq_ignore_ascii_case(lit))
                    .then_some((end, pattern))
            })
        };
        // Every byte at every fingerprint position, so the case pairs, the over-folded
        // pairs (`_`/DEL, `@`/backquote) and the plain mismatches are all covered.
        let mut hay = alloc::vec![b'.'; 12];
        for b0 in 0u8..=0xFF {
            for b1 in [b'_', b'b', b'B', b'@', b'`', 0x7F, b'e', 0x00] {
                for b2 in [b'b', b'B', b'c', b'C', b'y', b'l', 0xFF] {
                    hay[3] = b0;
                    hay[4] = b1;
                    hay[5] = b2;
                    for s in 0..hay.len() {
                        assert_eq!(
                            t.verify(&hay, s, t.fingerprint(&hay, s)),
                            verify_every_literal(&hay, s),
                            "bucket restriction changed the answer at {s} for \
                             {b0:#04x} {b1:#04x} {b2:#04x}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn citeddy_fingerprint_exact() {
        // The scalar `fingerprint` is the bucket prefilter that drives `find_scalar`
        // (the SIMD `find` oracle). Because `find_scalar` re-verifies every candidate,
        // the property tests cannot distinguish a fingerprint that is merely *too
        // permissive* (always non-zero) from the real one. Pin its exact value at a
        // matching and a non-matching position so that mutating it to a constant, or
        // turning an `AND` of the lo/hi nibble masks into an `OR`, is caught: each such
        // mutation makes the non-matching position report a non-zero bucket set.
        let t = CiTeddy::new(&["abc", "xyz"]).unwrap();
        assert_eq!(t.fingerprint(b"abc.", 0), 0b01); // only bucket 0 (`abc`)
        assert_eq!(t.fingerprint(b"xyz.", 0), 0b10); // only bucket 1 (`xyz`)
        assert_eq!(t.fingerprint(b"Abc.", 0), 0b01); // case-folded
        // `abd` shares the first two fingerprint bytes with `abc` but not the third:
        // the real AND-of-nibbles yields no bucket; an OR (or a constant) would not.
        assert_eq!(t.fingerprint(b"abd.", 0), 0);
        assert_eq!(t.fingerprint(b"qqq.", 0), 0);
    }

    #[test]
    fn every_backend_agrees_with_the_scalar_oracle() {
        // `new` picks whichever backend this CPU supports, so the other dispatch
        // arms are only reached by overriding the choice.
        let hay = b"xxAbCdxxabcdxxABCDxxefgxxEFGxxabcdefxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxABCDefg";
        for pats in [&["abcd", "efg"][..], &["a"][..], &["zz", "yy"][..]] {
            let Some(mut t) = CiTeddy::new(pats) else {
                continue;
            };
            let oracle: Vec<Option<(usize, usize)>> = (0..=hay.len())
                .map(|from| {
                    t.backend = Backend::Scalar;
                    t.find(hay, from)
                })
                .collect();
            t.backend = Backend::Scalar;
            let oracle_count = t.count(hay);
            for &backend in &super::super::backend::test_backends() {
                t.backend = backend;
                for (from, expected) in oracle.iter().enumerate() {
                    assert_eq!(
                        t.find(hay, from),
                        *expected,
                        "backend {backend:?} disagrees on {pats:?} at {from}"
                    );
                }
                assert_eq!(t.count(hay), oracle_count, "backend {backend:?} count");
            }
        }
    }

    /// The tables and the scan have to fold by the *same* rule.
    ///
    /// Construction used `to_ascii_lowercase()`, which sets bit 5 only for `A`-`Z`,
    /// while the scan uses `| 0x20`, which sets it unconditionally. Every byte with
    /// bit 5 clear that is not an uppercase letter therefore landed in a different
    /// high-nibble bucket than the one the scan looks in, the literal's bit was
    /// cleared, and the position was never even a candidate.
    ///
    /// `CiTeddy` is selected as the whole matcher for a `LiteralSet`, not as a
    /// prefilter, so a dropped candidate is a dropped match.
    #[test]
    fn tables_and_scan_agree_on_every_byte_with_bit_5_clear() {
        // The reported case. `_` is 0x5F: the table set `hi[k][0x5]`, while the scan
        // looks up `hi[k][(0x5F | 0x20) >> 4] = hi[k][0x7]`.
        let t = CiTeddy::new(&["a_b", "c_d", "e_f", "g_h", "i_j"]).unwrap();
        assert_eq!(t.find(b"xxA_Bxx", 0), Some((2, 5)));
        assert_eq!(t.find(b"xxa_bxx", 0), Some((2, 5)));
        assert_eq!(t.find(b"xxI_Jxx", 0), Some((2, 5)));
        assert!(t.find(b"xxAxBxx", 0).is_none());

        // Exhaustive over the offending byte set -- every byte with bit 5 clear --
        // at each of the `FP` fingerprint positions, since the tables are per-position.
        let offenders: Vec<u8> = (0u8..=0xFF).filter(|b| b & 0x20 == 0).collect();
        assert!(offenders.contains(&b'_') && offenders.contains(&b'@'));
        for &byte in &offenders {
            for pos in 0..CiTeddy::FP {
                let mut lit = alloc::vec![b'x'; 4];
                lit[pos] = byte;
                // Built by hand from raw bytes, because a literal carrying arbitrary
                // bytes is not a `&str`. The table build here is the one under test.
                let mut t = CiTeddy::new(&["zzzz"]).unwrap();
                t.literals = alloc::vec![lit.clone().into_boxed_slice()];
                t.keys = alloc::vec![CiTeddy::key(&lit, false)];
                t.lo = [[0; 16]; 4];
                t.hi = [[0; 16]; 4];
                t.probe = None;
                for (k, &b) in lit.iter().take(4).enumerate() {
                    t.add_fingerprint_byte(k, b, 1);
                }
                let mut hay = alloc::vec![b'.'; 2];
                hay.extend_from_slice(&lit);
                hay.push(b'.');
                let want = Some((2, 2 + lit.len()));
                for &backend in &super::super::backend::test_backends() {
                    t.backend = backend;
                    assert_eq!(
                        t.find(&hay, 0),
                        want,
                        "backend {backend:?}: byte {byte:#04x} at fingerprint position {pos}"
                    );
                }
            }
        }
    }

    /// Folding with `| 0x20` merges bytes that are not case pairs -- `_` (0x5F) with
    /// DEL (0x7F), `@` with a backquote -- so the fingerprint admits candidates the
    /// literal does not match. That is the safe direction only because `verify`
    /// rejects them, so pin that it does rather than assuming it.
    #[test]
    fn over_folding_admits_extra_candidates_but_never_extra_matches() {
        let t = CiTeddy::new(&["a_b", "c_d", "e_f", "g_h", "i_j"]).unwrap();
        // DEL folds to the same 0x7F as `_`, so the fingerprint hits even though no
        // literal contains a DEL.
        assert_ne!(
            t.fingerprint(b"a\x7fb", 0),
            0,
            "the fingerprint must be fooled"
        );
        // ...and `verify` must be what rejects it, even when handed the very bucket
        // the fooled fingerprint produced.
        assert_eq!(t.verify(b"a\x7fb", 0, t.fingerprint(b"a\x7fb", 0)), None);
        assert_eq!(t.find(b"a\x7fb", 0), None);
        // `@` (0x40) folds to a backquote (0x60), likewise.
        let t2 = CiTeddy::new(&["a@b", "c@d", "e@f", "g@h", "i@j"]).unwrap();
        assert_ne!(t2.fingerprint(b"a`b", 0), 0);
        assert_eq!(t2.find(b"a`b", 0), None);
        assert_eq!(t2.find(b"xxA@Bxx", 0), Some((2, 5)));
    }

    #[test]
    fn exact_2byte_teddy_matches_scalar_for_ascii_cjk_and_noisy_escalation() {
        let count_scalar = |pats: &[&str], hay: &[u8]| -> usize {
            let mut at = 0;
            let mut n = 0;
            while at < hay.len() {
                let mut best: Option<(usize, usize)> = None;
                for p in pats {
                    let pb = p.as_bytes();
                    if hay[at..].starts_with(pb) {
                        let cand = (at, at + pb.len());
                        if best.is_none_or(|b| cand.1 > b.1) {
                            best = Some(cand);
                        }
                    }
                }
                if let Some((_, end)) = best {
                    n += 1;
                    at = end;
                } else {
                    at += 1;
                }
            }
            n
        };

        // UTF-8 CJK literals sharing 0xE5..0xE9 lead bytes exercise non-zero 2-byte offset.
        let cjk = ["夏洛克", "福尔摩斯", "华生", "贝克街"];
        let t_cjk = CiTeddy::new_exact(&cjk).unwrap();
        let mut hay_cjk = alloc::vec::Vec::new();
        for i in 0..80 {
            hay_cjk
                .extend_from_slice("这是一段普通的中文测试文本，用于覆盖跨窗口边界。".as_bytes());
            if i % 17 == 3 {
                hay_cjk.extend_from_slice(cjk[i % cjk.len()].as_bytes());
            }
        }
        assert_eq!(t_cjk.count(&hay_cjk), count_scalar(&cjk, &hay_cjk));

        // Noisy haystack triggers >33% 128B-window escalation from 2-byte to 3-byte Teddy.
        let ascii = [
            "Sherlock",
            "Holmes",
            "Watson",
            "Irene",
            "Adler",
            "Inspector",
            "Lestrade",
        ];
        let t_ascii = CiTeddy::new_exact(&ascii).unwrap();
        let mut hay_noisy = alloc::vec::Vec::new();
        for i in 0..64 {
            // Two-byte prefix false positives in every 128-byte window force escalation.
            hay_noisy.extend_from_slice(b"Shxx Hoxx Waxx Irxx Adxx Inxx Lexx ");
            hay_noisy.extend_from_slice(&[b'.'; 96]);
            if i == 0 || i == 12 || i == 40 || i == 63 {
                hay_noisy.extend_from_slice(ascii[i % ascii.len()].as_bytes());
            }
        }
        assert_eq!(t_ascii.count(&hay_noisy), count_scalar(&ascii, &hay_noisy));
    }
}
