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

use alloc::boxed::Box;
use alloc::vec::Vec;

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use super::backend::chunk;
use super::backend::{Backend, select_backend};
#[cfg(target_arch = "aarch64")]
use super::backend::{load_neon, neon_mask_nibbles};
#[cfg(target_arch = "x86_64")]
use super::backend::{load128, load256};

use crate::helpers::search::advance_index;

/// A case-insensitive multi-literal searcher: a "ci-Teddy" SIMD prefilter over the
/// first three bytes of each literal, then a full case-insensitive verify.
///
/// Each distinct three-byte fingerprint (≤ [`CiTeddy::MAX_LITS`] of them) gets a
/// bucket bit. Multiple literals may share a fingerprint bucket. From the
/// lowercased first three bytes we build PSHUFB nibble-mask tables at byte offsets
/// 0, 1 and 2. Scanning a chunk, we look up the buckets whose three fingerprint
/// bytes match at positions *i*, *i+1*, *i+2* (read from loads at `base`, `base+1`,
/// `base+2`, which ties the bytes to the same bucket without any cross-lane vector
/// shift) and AND them. A surviving bucket bit means some literal's 3-byte
/// fingerprint is present — a candidate we then verify. Input bytes are folded with
/// `| 0x20` (lowercasing ASCII letters) so both cases match; any over-folding of
/// non-letters only adds candidates the verify step rejects.
#[derive(Debug)]
pub struct CiTeddy {
    literals: Vec<Box<[u8]>>,
    bucket_literals: [Vec<usize>; Self::MAX_LITS],
    unique_fingerprints: bool,
    /// PSHUFB tables (low-nibble, high-nibble) for fingerprint bytes 0, 1 and 2.
    lo: [[u8; 16]; 3],
    hi: [[u8; 16]; 3],
    backend: Backend,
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
        if patterns.is_empty() {
            return None;
        }
        let mut t = Self {
            literals: Vec::with_capacity(patterns.len()),
            bucket_literals: core::array::from_fn(|_| Vec::new()),
            unique_fingerprints: false,
            lo: [[0; 16]; 3],
            hi: [[0; 16]; 3],
            backend: select_backend(),
        };
        let mut fingerprints = Vec::<[u8; Self::FP]>::new();
        for (pattern_index, p) in patterns.iter().enumerate() {
            let b = p.as_bytes();
            if b.len() < Self::FP {
                return None;
            }
            let fingerprint = core::array::from_fn(|index| b[index] | 0x20);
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
                // Fold with `| 0x20`, not `to_ascii_lowercase()`, because that is what
                // the scan does -- including the in-register AVX2 and NEON lanes, where
                // a letter-only fold is not expressible cheaply. The two must agree
                // exactly or the table lookup misses a byte the haystack does contain.
                //
                // `to_ascii_lowercase()` sets bit 5 only for `A`-`Z`; `| 0x20` sets it
                // unconditionally. They differ for `0x00`-`0x1F`, `@`, `[`-`_`,
                // `0x80`-`0x9F` and `0xC0`-`0xDF`, and there the high nibble differs
                // too, so the literal's bucket bit is cleared and the position is never
                // even a candidate.
                //
                // Over-folding is the safe direction: it merges bytes that are not case
                // pairs -- `_` with DEL, `@` with a backquote -- which only ever admits
                // *extra* candidates, and `verify`, which uses `eq_ignore_ascii_case` on
                // the whole literal, rejects them.
                t.lo[k][(f & 0x0F) as usize] |= bit;
                t.hi[k][(f >> 4) as usize] |= bit;
            }
            t.literals.push(b.to_vec().into_boxed_slice());
            t.bucket_literals[bucket].push(t.literals.len() - 1);
        }
        t.unique_fingerprints = patterns.len() <= Self::MAX_LITS;
        Some(t)
    }

    /// Verify the literals named by `bucket` case-insensitively at candidate position
    /// `s`, returning the leftmost-first matching literal's end.
    ///
    /// `bucket` is a set of fingerprint bits. Literals are visited in priority order
    /// and only verified when their fingerprint bucket survived.
    ///
    /// Skipping the rest is sound. If a literal matches at `s` case-insensitively
    /// then `hay[s + k]` and `lit[k]` are `eq_ignore_ascii_case` for every `k`, which
    /// forces `hay[s + k] | 0x20 == lit[k] | 0x20`: a letter pair folds together, and
    /// any other pair is already equal byte for byte. Both nibbles therefore agree at
    /// each of the `FP` fingerprint positions, so all three tables carry its bit and
    /// their AND keeps it. A literal outside the bucket cannot match.
    #[inline]
    fn verify(&self, hay: &[u8], s: usize, bucket: u8) -> Option<(usize, usize)> {
        if self.unique_fingerprints {
            let mut bits = bucket;
            while bits != 0 {
                let pattern = bits.trailing_zeros() as usize;
                let lit = &self.literals[pattern];
                let end = s + lit.len();
                if end <= hay.len() && hay[s..end].eq_ignore_ascii_case(lit) {
                    return Some((end, pattern));
                }
                bits &= bits - 1;
            }
            return None;
        }
        let mut bits = bucket;
        let mut matched = None;
        while bits != 0 {
            let fingerprint = bits.trailing_zeros() as usize;
            for &pattern in &self.bucket_literals[fingerprint] {
                if matched.is_some_and(|(_, best_pattern)| pattern >= best_pattern) {
                    break;
                }
                let lit = &self.literals[pattern];
                let end = s + lit.len();
                if end <= hay.len() && hay[s..end].eq_ignore_ascii_case(lit) {
                    matched = Some((end, pattern));
                    break;
                }
            }
            bits &= bits - 1;
        }
        matched
    }

    /// Scalar fingerprint test: the set of buckets whose `FP`-byte fingerprint matches
    /// at `s` (mirrors the SIMD lane computation, used as the oracle and fallback).
    #[inline]
    fn fingerprint(&self, hay: &[u8], s: usize) -> u8 {
        if s + Self::FP > hay.len() {
            return 0;
        }
        let mut acc = 0xFFu8;
        for k in 0..Self::FP {
            let b = hay[s + k] | 0x20;
            acc &= self.lo[k][(b & 0x0F) as usize] & self.hi[k][(b >> 4) as usize];
        }
        acc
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
        self.find_pattern_impl::<false>(hay, from, &mut false)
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
            Backend::Neon => unsafe { self.find_neon::<TRACK_UNICODE>(hay, from, saw_non_ascii) },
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

    fn find_scalar<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        let mut s = from;
        while s + Self::FP <= hay.len() {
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
    fn find_avx2<const TRACK_UNICODE: bool>(
        &self,
        hay: &[u8],
        from: usize,
        saw_non_ascii: &mut bool,
    ) -> Option<(usize, usize, usize)> {
        use core::arch::x86_64::*;
        const LANES: usize = 32;
        let n = hay.len();
        let mut base = from;
        let lo0 = bcast(&self.lo[0]);
        let hi0 = bcast(&self.hi[0]);
        let lo1 = bcast(&self.lo[1]);
        let hi1 = bcast(&self.hi[1]);
        let lo2 = bcast(&self.lo[2]);
        let hi2 = bcast(&self.hi[2]);
        let fold = _mm256_set1_epi8(0x20);
        let low_mask = _mm256_set1_epi8(0x0F);
        let zero = _mm256_setzero_si256();
        macro_rules! scan_block {
            ($at:expr) => {{
                let at = $at;
                let c0 = chunk::<LANES>(hay, at).expect("checked SIMD block");
                let c1 = chunk::<LANES>(hay, at + 1).expect("checked SIMD block");
                let c2 = chunk::<LANES>(hay, at + 2).expect("checked SIMD block");
                let raw0 = load256(c0);
                if TRACK_UNICODE {
                    *saw_non_ascii |= _mm256_movemask_epi8(raw0) != 0;
                }
                let v0 = _mm256_or_si256(raw0, fold);
                let v1 = _mm256_or_si256(load256(c1), fold);
                let v2 = _mm256_or_si256(load256(c2), fold);
                let c0 = teddy_match(v0, lo0, hi0, low_mask);
                let c1 = teddy_match(v1, lo1, hi1, low_mask);
                let c2 = teddy_match(v2, lo2, hi2, low_mask);
                let tied = _mm256_and_si256(_mm256_and_si256(c0, c1), c2);
                // Lanes with any bucket bit set are candidates.
                let is_zero = _mm256_cmpeq_epi8(tied, zero);
                let mut mask = (!_mm256_movemask_epi8(is_zero)) as u32;
                if mask != 0 {
                    // One store keeps the per-lane bucket bytes the vector has already
                    // computed. The alternative is three scalar table loads and three ANDs
                    // per candidate to re-derive a byte we are holding in a register, and a
                    // verify that then walks every literal instead of the one or two the
                    // fingerprint actually named.
                    let buckets = lane_bytes(tied);
                    while mask != 0 {
                        let i = mask.trailing_zeros() as usize;
                        let s = at + i;
                        if let Some((end, pattern)) = self.verify(hay, s, buckets[i]) {
                            return Some((s, end, pattern));
                        }
                        mask &= mask - 1;
                    }
                }
            }};
        }
        while base + 2 * LANES + 2 <= n {
            scan_block!(base);
            scan_block!(base + LANES);
            base += 2 * LANES;
        }
        while base + LANES + 2 <= n {
            scan_block!(base);
            base += LANES;
        }
        self.find_scalar::<TRACK_UNICODE>(hay, base, saw_non_ascii)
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
        let fold = vdupq_n_u8(0x20);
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
            let v0 = vorrq_u8(load_neon(b0), fold);
            let v1 = vorrq_u8(load_neon(b1), fold);
            let v2 = vorrq_u8(load_neon(b2), fold);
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

    use super::super::test_rng::Rng;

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
                (end <= hay.len() && hay[s..end].eq_ignore_ascii_case(lit)).then_some((s, end))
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
                    let l = 3 + (rng.next() % 5) as usize;
                    (0..l)
                        .map(|_| PATTERN_BYTES[(rng.next() as usize) % PATTERN_BYTES.len()] as char)
                        .collect()
                })
                .collect();
            let refs: Vec<&str> = pats.iter().map(String::as_str).collect();
            let Some(mut t) = CiTeddy::new(&refs) else {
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
                for &backend in &super::super::backend::test_backends() {
                    t.backend = backend;
                    assert_eq!(
                        t.find(&hay, from),
                        want,
                        "backend {backend:?} pats={pats:?} from={from} hay={:?}",
                        String::from_utf8_lossy(&hay)
                    );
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
            t.lo = [[0; 16]; 3];
            t.hi = [[0; 16]; 3];
            for (k, &b) in lit.iter().take(CiTeddy::FP).enumerate() {
                let f = b | 0x20;
                t.lo[k][(f & 0x0F) as usize] |= 1;
                t.hi[k][(f >> 4) as usize] |= 1;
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
        let offenders: alloc::vec::Vec<u8> = (0u8..=0xFF).filter(|b| b & 0x20 == 0).collect();
        assert!(offenders.contains(&b'_') && offenders.contains(&b'@'));
        for &byte in &offenders {
            for pos in 0..CiTeddy::FP {
                let mut lit = alloc::vec![b'x'; 4];
                lit[pos] = byte;
                // Built by hand from raw bytes, because a literal carrying arbitrary
                // bytes is not a `&str`. The table build here is the one under test.
                let mut t = CiTeddy::new(&["zzzz"]).unwrap();
                t.literals = alloc::vec![lit.clone().into_boxed_slice()];
                t.lo = [[0; 16]; 3];
                t.hi = [[0; 16]; 3];
                for (k, &b) in lit.iter().take(CiTeddy::FP).enumerate() {
                    let f = b | 0x20;
                    t.lo[k][(f & 0x0F) as usize] |= 1;
                    t.hi[k][(f >> 4) as usize] |= 1;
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
}
