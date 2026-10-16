//! Case-insensitive substring search: [`CiSubstring`].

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

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use super::backend::chunk;
use super::backend::{Backend, select_backend};
#[cfg(target_arch = "aarch64")]
use super::backend::{load_neon, neon_mask_nibbles};
#[cfg(target_arch = "x86_64")]
use super::backend::{load128, load256};

/// A case-insensitive (ASCII) substring searcher accelerated by a *two-probe* SIMD scan.
///
/// A single case-folded `memchr` anchors on one byte; when the needle has no
/// rare byte (e.g. "Holmes" — every letter is common) that yields far too many
/// candidates. Instead we require the two rarest needle positions to match
/// simultaneously (each tested for both ASCII cases) and AND the masks, which is
/// dramatically more selective, then verify the full literal case-insensitively.
#[derive(Debug)]
pub struct CiSubstring {
    needle: Box<[u8]>,
    off1: usize,
    p1_raw: u8,
    /// The probe byte or-ed with `0x20`, to be compared against a haystack lane
    /// folded the same way. Both sides *must* use this rule and no other: folding
    /// the probe with `to_ascii_lowercase` while folding the input with `| 0x20`
    /// is the `CiTeddy` fold defect, in which a non-letter probe such as `@`
    /// (0x40) never matches its folded lane. Over-folding non-letters is safe in
    /// the other direction -- `@` and `` ` `` collide at 0x60 -- because that only
    /// proposes extra candidates, which `matches_at` rejects.
    p1_fold: u8,
    off2: usize,
    p2_fold: u8,
    backend: Backend,
}

impl CiSubstring {
    /// Build a case-insensitive searcher for `needle` (assumed ASCII-foldable).
    #[must_use]
    pub fn new(needle: &str) -> Self {
        let raw = needle.as_bytes();
        // Probe the two rarest distinct positions (lower expected frequency → fewer
        // false candidates).
        let off1 = (0..raw.len()).min_by_key(|&i| ci_freq(raw[i])).unwrap_or(0);
        // Prefer a second probe with a *different* byte value, even when a repeat of
        // the first byte scores rarer. Two probes of the same byte are correlated
        // rather than independent, and in structured text they are strongly so: the
        // four `-` of a UUID sit at 8, 13, 18 and 23, so probing `-` and `-` five
        // apart fires at three of them where only one can be a match. A pair of
        // equal bytes filters barely better than one probe while costing two.
        //
        // `ci_freq` cannot see this. It is a table over byte values, so it scores the
        // repeat exactly as rare as the original and picks it. The rule below is a
        // property of the *needle*, not of any corpus, so it holds for prose too.
        let distinct = |i: usize| !raw[i].eq_ignore_ascii_case(&raw[off1]);
        let rarest_other = |keep: &dyn Fn(usize) -> bool| {
            (0..raw.len())
                .filter(|&i| i != off1 && keep(i))
                .min_by_key(|&i| ci_freq(raw[i]))
        };
        // A needle of one repeated byte has no distinct position; fall back to any.
        let off2 = rarest_other(&distinct)
            .or_else(|| rarest_other(&|_| true))
            .unwrap_or(off1);
        let fold = |b: u8| b | 0x20;
        Self {
            needle: raw.to_vec().into_boxed_slice(),
            off1,
            p1_raw: raw.get(off1).copied().unwrap_or(0),
            p1_fold: raw.get(off1).map_or(0, |&b| fold(b)),
            off2,
            p2_fold: raw.get(off2).map_or(0, |&b| fold(b)),
            backend: select_backend(),
        }
    }

    /// Whether the needle matches case-insensitively starting at byte `s`.
    #[inline]
    fn matches_at(&self, hay: &[u8], s: usize) -> bool {
        let nl = self.needle.len();
        nl <= hay.len() && s <= hay.len() - nl && hay[s..s + nl].eq_ignore_ascii_case(&self.needle)
    }

    /// The byte offset of the next case-insensitive occurrence at or after `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, hay: &[u8], mut from: usize) -> Option<usize> {
        let nl = self.needle.len();
        if nl == 0 {
            return (from <= hay.len()).then_some(from);
        }
        if nl > hay.len() || from > hay.len() - nl {
            return None;
        }
        if nl == 1 {
            return memchr::memchr2(
                self.p1_raw.to_ascii_lowercase(),
                self.p1_raw.to_ascii_uppercase(),
                &hay[from..],
            )
            .map(|offset| from + offset);
        }
        if nl == 2 {
            let end = hay.len() - nl + self.off1 + 1;
            let offset = memchr::memchr2(
                self.p1_raw.to_ascii_lowercase(),
                self.p1_raw.to_ascii_uppercase(),
                &hay[from + self.off1..end],
            )?;
            let candidate = from + offset;
            if self.matches_at(hay, candidate) {
                return Some(candidate);
            }
            // A rejected single-byte probe can be dense; resume with both probes.
            from = candidate + 1;
            if from > hay.len() - nl {
                return None;
            }
        }
        if self.matches_at(hay, from) {
            return Some(from);
        }
        if !self.p1_raw.is_ascii_alphanumeric() && !self.p1_raw.is_ascii_whitespace() {
            let mut probe_from = from + self.off1;
            let probe_end = hay.len() - nl + self.off1 + 1;
            while let Some(probe) = memchr::memchr(self.p1_raw, &hay[probe_from..probe_end]) {
                let probe = probe_from + probe;
                let start = probe - self.off1;
                if hay[start + self.off2] | 0x20 == self.p2_fold && self.matches_at(hay, start) {
                    return Some(start);
                }
                probe_from = probe + 1;
            }
            return None;
        }
        match self.backend {
            Backend::Scalar => self.find_scalar(hay, from),
            #[cfg(target_arch = "x86_64")]
            // SAFETY: SSE2 is part of the x86_64 baseline.
            Backend::Sse2 => unsafe { self.find_sse2(hay, from) },
            #[cfg(target_arch = "x86_64")]
            // SAFETY: `Backend::Avx2` is only ever reachable when AVX2 was confirmed
            // present -- by `select_backend` in production, and by `test_backends`
            // (which filters through that same detection) in tests.
            Backend::Avx2 => unsafe { self.find_avx2(hay, from) },
            #[cfg(target_arch = "aarch64")]
            // SAFETY: NEON is part of the AArch64 baseline.
            Backend::Neon => unsafe { self.find_neon(hay, from) },
        }
    }

    /// Scalar reference / fallback and the oracle for the SIMD property tests.
    #[inline]
    fn find_scalar(&self, hay: &[u8], from: usize) -> Option<usize> {
        let nl = self.needle.len();
        if nl > hay.len() {
            return None;
        }
        (from..=hay.len() - nl).find(|&s| {
            hay[s + self.off1] | 0x20 == self.p1_fold
                && hay[s + self.off2] | 0x20 == self.p2_fold
                && self.matches_at(hay, s)
        })
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "sse2")]
    fn find_sse2(&self, hay: &[u8], from: usize) -> Option<usize> {
        use core::arch::x86_64::*;
        const LANES: usize = 16;
        let starts = hay.len() - self.needle.len() + 1;
        if starts - from < LANES {
            return self.find_scalar(hay, from);
        }
        let last = starts - LANES;
        let mut base = from;
        let p1 = _mm_set1_epi8(self.p1_fold as i8);
        let p2 = _mm_set1_epi8(self.p2_fold as i8);
        let case = _mm_set1_epi8(0x20);
        loop {
            let c1 = chunk::<LANES>(hay, base + self.off1)?;
            let c2 = chunk::<LANES>(hay, base + self.off2)?;
            let v1 = load128(c1);
            let v2 = load128(c2);
            let m1 = _mm_cmpeq_epi8(_mm_or_si128(v1, case), p1);
            let m2 = _mm_cmpeq_epi8(_mm_or_si128(v2, case), p2);
            let mut mask = _mm_movemask_epi8(_mm_and_si128(m1, m2)) as u32;
            while mask != 0 {
                let k = mask.trailing_zeros() as usize;
                let s = base + k;
                if self.matches_at(hay, s) {
                    return Some(s);
                }
                mask &= mask - 1;
            }
            if base == last {
                return None;
            }
            // Recheck an overlapping final vector instead of a scalar tail.
            base = (base + LANES).min(last);
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn find_avx2(&self, hay: &[u8], from: usize) -> Option<usize> {
        use core::arch::x86_64::*;
        const LANES: usize = 32;
        let starts = hay.len() - self.needle.len() + 1;
        if starts - from < LANES {
            return self.find_sse2(hay, from);
        }
        let last = starts - LANES;
        let mut base = from;
        let p1 = _mm256_set1_epi8(self.p1_fold as i8);
        let p2 = _mm256_set1_epi8(self.p2_fold as i8);
        let case = _mm256_set1_epi8(0x20);
        let pair = |left: &[u8; LANES], right: &[u8; LANES]| {
            let m1 = _mm256_cmpeq_epi8(_mm256_or_si256(load256(left), case), p1);
            let m2 = _mm256_cmpeq_epi8(_mm256_or_si256(load256(right), case), p2);
            _mm256_and_si256(m1, m2)
        };
        while last - base >= 3 * LANES {
            let c1 = chunk::<128>(hay, base + self.off1)?;
            let c2 = chunk::<128>(hay, base + self.off2)?;
            let (left, _) = c1.as_chunks::<LANES>();
            let (right, _) = c2.as_chunks::<LANES>();
            let masks = [
                pair(&left[0], &right[0]),
                pair(&left[1], &right[1]),
                pair(&left[2], &right[2]),
                pair(&left[3], &right[3]),
            ];
            let any = _mm256_or_si256(
                _mm256_or_si256(masks[0], masks[1]),
                _mm256_or_si256(masks[2], masks[3]),
            );
            // Most blocks contain no pair; share their scalar mask extraction.
            if _mm256_movemask_epi8(any) != 0 {
                for (block, vector) in masks.into_iter().enumerate() {
                    let mut mask = _mm256_movemask_epi8(vector) as u32;
                    while mask != 0 {
                        let s = base + block * LANES + mask.trailing_zeros() as usize;
                        if self.matches_at(hay, s) {
                            return Some(s);
                        }
                        mask &= mask - 1;
                    }
                }
            }
            base += 4 * LANES;
            if base > last {
                base = last;
                break;
            }
        }
        loop {
            let c1 = chunk::<LANES>(hay, base + self.off1)?;
            let c2 = chunk::<LANES>(hay, base + self.off2)?;
            let v1 = load256(c1);
            let v2 = load256(c2);
            let m1 = _mm256_cmpeq_epi8(_mm256_or_si256(v1, case), p1);
            let m2 = _mm256_cmpeq_epi8(_mm256_or_si256(v2, case), p2);
            let mut mask = _mm256_movemask_epi8(_mm256_and_si256(m1, m2)) as u32;
            while mask != 0 {
                let k = mask.trailing_zeros() as usize;
                let s = base + k;
                if self.matches_at(hay, s) {
                    return Some(s);
                }
                mask &= mask - 1;
            }
            if base == last {
                return None;
            }
            base = (base + LANES).min(last);
        }
    }

    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    fn find_neon(&self, hay: &[u8], from: usize) -> Option<usize> {
        use core::arch::aarch64::*;
        const LANES: usize = 16;
        let starts = hay.len() - self.needle.len() + 1;
        if starts - from < LANES {
            return self.find_scalar(hay, from);
        }
        let last = starts - LANES;
        let mut base = from;
        let p1 = vdupq_n_u8(self.p1_fold);
        let p2 = vdupq_n_u8(self.p2_fold);
        let case = vdupq_n_u8(0x20);
        loop {
            let c1 = chunk::<LANES>(hay, base + self.off1)?;
            let c2 = chunk::<LANES>(hay, base + self.off2)?;
            let v1 = load_neon(c1);
            let v2 = load_neon(c2);
            let m1 = vceqq_u8(vorrq_u8(v1, case), p1);
            let m2 = vceqq_u8(vorrq_u8(v2, case), p2);
            let mut mask = neon_mask_nibbles(vandq_u8(m1, m2));
            while mask != 0 {
                let k = mask.trailing_zeros() as usize >> 2;
                let s = base + k;
                if self.matches_at(hay, s) {
                    return Some(s);
                }
                // Clear this lane's whole nibble before probing the next.
                mask &= !(0xFu64 << (k << 2));
            }
            if base == last {
                return None;
            }
            base = (base + LANES).min(last);
        }
    }
}

/// Case-folded relative frequency of an ASCII byte (higher = more common). Used to
/// pick the two rarest needle positions to probe.
fn ci_freq(b: u8) -> u32 {
    match b.to_ascii_lowercase() {
        b' ' => 1800,
        b'e' => 1270,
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
        b'0'..=b'9' => 100,
        _ => 20,
    }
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

    use super::super::test_rng::Rng;

    /// Both sides of the probe comparison fold with `| 0x20`, and nothing else.
    ///
    /// This is the `CiTeddy` fold defect in its second possible home. Folding the
    /// stored probe with `to_ascii_lowercase()` while folding the haystack lane with
    /// `| 0x20` leaves a non-letter probe unable to match itself: `@` is 0x40, its
    /// lane folds to 0x60, and a probe left at 0x40 never equals it. `ci_freq`
    /// scores every non-alphanumeric byte at 20, so punctuation is *preferentially*
    /// chosen as a probe and this is the common case, not the exotic one.
    #[test]
    fn a_punctuation_probe_still_matches_its_folded_lane() {
        let mut s = CiSubstring::new("x@y");
        // `@` is the rarest byte by `ci_freq`, so it is one of the two probes.
        assert!(s.needle[s.off1] == b'@' || s.needle[s.off2] == b'@');
        // Long enough that every backend takes its vector path rather than the tail.
        let hay = "q".repeat(200) + "x@y" + &"q".repeat(200);
        for &backend in &super::super::backend::test_backends() {
            s.backend = backend;
            assert_eq!(s.find(hay.as_bytes(), 0), Some(200), "backend {backend:?}");
        }
    }

    /// Over-folding non-letters proposes extra candidates and never extra matches.
    ///
    /// `@` (0x40) and `` ` `` (0x60) collide under `| 0x20`, so a haystack holding
    /// the wrong one produces a vector hit that `matches_at` must reject.
    #[test]
    fn a_folded_collision_is_a_candidate_and_not_a_match() {
        let mut s = CiSubstring::new("x@y");
        let hay = "q".repeat(200) + "x`y" + &"q".repeat(200);
        for &backend in &super::super::backend::test_backends() {
            s.backend = backend;
            assert_eq!(s.find(hay.as_bytes(), 0), None, "backend {backend:?}");
        }
    }

    /// The two probes must not be the same byte value while a third value exists.
    ///
    /// This is a performance property, not a correctness one, so nothing else in
    /// the suite would notice if it regressed -- and its absence cost 30% on UUID
    /// traffic.
    #[test]
    fn the_two_probes_do_not_share_a_byte_value() {
        // `ci_freq` buckets every non-alphanumeric byte at 20, so in this UUID
        // fragment the two rarest positions are both `-`. The `-` of a UUID sit at
        // 8, 13, 18 and 23, so a `-`/`-` pair five apart fires at three of them
        // where at most one can match.
        let s = CiSubstring::new("-e29b-41d4-");
        assert_ne!(s.off1, s.off2);
        assert_ne!(
            s.needle[s.off1], s.needle[s.off2],
            "both probes landed on {:?}",
            s.needle[s.off1] as char
        );
        // Case-folded: `A` and `a` are one probe, not two.
        let s = CiSubstring::new("aXbXcA");
        assert!(!s.needle[s.off1].eq_ignore_ascii_case(&s.needle[s.off2]));
    }

    /// A needle with only one distinct byte has no second value to reach for. The
    /// rule must degrade to the old behaviour rather than misbehave.
    #[test]
    fn a_needle_of_one_repeated_byte_still_searches() {
        let s = CiSubstring::new("aaaa");
        assert_eq!(s.find(b"zzzaaaazzz", 0), Some(3));
        assert_eq!(s.find(b"zzzaaazzz", 0), None);
        let s = CiSubstring::new("a");
        assert_eq!(s.find(b"zza", 0), Some(2));
    }

    #[test]
    fn ci_basic() {
        let s = CiSubstring::new("Holmes");
        let hay = b"...holmes... HOLMES ... HoLmEs end";
        assert_eq!(s.find(hay, 0), Some(3));
        assert_eq!(s.find(hay, 4), Some(13));
        assert_eq!(s.find(hay, 14), Some(24));
        assert_eq!(s.find(hay, 25), None);
    }

    #[test]
    fn ci_short_and_single() {
        assert_eq!(CiSubstring::new("the").find(b"in THE end", 0), Some(3));
        assert_eq!(CiSubstring::new("x").find(b"aaaXaaa", 0), Some(3));
        assert_eq!(CiSubstring::new("ab").find(b"xyzAB", 0), Some(3));
        assert_eq!(CiSubstring::new("z").find(b"abcdef", 0), None);
    }

    #[test]
    fn ci_no_partial_at_end() {
        // Needle longer than remaining bytes must not match.
        let s = CiSubstring::new("holmes");
        assert_eq!(s.find(b"holme", 0), None);
        assert_eq!(s.find(b"xholme", 0), None);
    }

    #[test]
    fn ci_empty_needle_matches_at_offset() {
        // An empty needle matches at every offset up to and including the end,
        // and nowhere past it.
        let s = CiSubstring::new("");
        assert_eq!(s.find(b"abc", 0), Some(0));
        assert_eq!(s.find(b"abc", 3), Some(3));
        assert_eq!(s.find(b"abc", 4), None);
    }

    /// The leftmost case-insensitive occurrence, derived from the needle alone.
    ///
    /// `find_scalar` happens not to read `p1_fold`/`p2_fold`, so it is already
    /// independent of the probe tables -- but that is a property of today's
    /// implementation, not a guarantee, and nothing recorded it. Spelling the
    /// oracle out here rather than borrowing the type's own scalar path makes the
    /// independence structural: this function cannot start consulting the probes
    /// without someone writing them into it.
    fn semantic_find(needle: &[u8], hay: &[u8], from: usize) -> Option<usize> {
        if needle.len() > hay.len() {
            return None;
        }
        (from..=hay.len() - needle.len())
            .find(|&s| hay[s..s + needle.len()].eq_ignore_ascii_case(needle))
    }

    #[test]
    fn every_backend_agrees_with_the_semantic_oracle() {
        let mut rng = Rng(0xD1B54A32D192ED03);
        for _ in 0..400 {
            // Random needle (1..8 bytes) over an alphabet that spans the block
            // where `| 0x20` and `to_ascii_lowercase()` part company.
            let nl = 1 + (rng.next() % 7) as usize;
            let needle: String = (0..nl)
                .map(|_| PATTERN_BYTES[(rng.next() as usize) % PATTERN_BYTES.len()] as char)
                .collect();
            let mut s = CiSubstring::new(&needle);

            let len = (rng.next() % 200) as usize;
            let hay: Vec<u8> = (0..len)
                .map(|_| HAYSTACK_BYTES[(rng.next() as usize) % HAYSTACK_BYTES.len()])
                .collect();
            for &from in &[0usize, 1, 5, 17] {
                if from > hay.len() {
                    continue;
                }
                let want = semantic_find(needle.as_bytes(), &hay, from);
                for &backend in &super::super::backend::test_backends() {
                    s.backend = backend;
                    assert_eq!(
                        s.find(&hay, from),
                        want,
                        "backend {backend:?} needle={needle:?} from={from} hay={:?}",
                        String::from_utf8_lossy(&hay)
                    );
                }
            }
        }
    }

    /// Every byte on which the two folds disagree, as a probe, on every backend.
    ///
    /// `a_punctuation_probe_still_matches_its_folded_lane` pins one such byte.
    /// The defect class is the whole `0x40`-`0x5F` block plus the two high-half
    /// blocks, and `ci_freq` scores all of them at the same rarity, so which one
    /// a needle gets is an accident of the needle. Sweep them all.
    #[test]
    fn a_probe_whose_folds_disagree_still_matches_its_lane_on_every_backend() {
        for byte in (0u16..256).map(|b| b as u8).filter(|&b| folds_disagree(b)) {
            // Built from raw bytes: an arbitrary byte is not a `&str`. `e` and `t`
            // are the two commonest bytes by `ci_freq`, so the rare byte is
            // certain to be chosen as a probe.
            let mut s = CiSubstring::new("ete");
            s.needle = alloc::vec![b'e', byte, b't', b'e'].into_boxed_slice();
            s.off1 = 1;
            s.p1_fold = byte | 0x20;
            s.off2 = 2;
            s.p2_fold = b't' | 0x20;

            let mut hay = alloc::vec![b'q'; 200];
            hay.extend_from_slice(&s.needle);
            hay.extend_from_slice(&[b'q'; 200]);
            let want = semantic_find(&s.needle, &hay, 0);
            assert_eq!(want, Some(200), "the oracle must see byte {byte:#04x}");
            for &backend in &super::super::backend::test_backends() {
                s.backend = backend;
                assert_eq!(
                    s.find(&hay, 0),
                    want,
                    "backend {backend:?} byte {byte:#04x}"
                );
            }
        }
    }

    #[test]
    fn ci_freq_table_is_pinned() {
        // `ci_freq` is a case-folded relative-frequency heuristic. Pin every arm
        // (and the case-folding + default fall-through) so deleting or altering an
        // arm is detected, even though it only affects which positions are probed.
        for (b, f) in [
            (b' ', 1800u32),
            (b'e', 1270),
            (b't', 910),
            (b'a', 820),
            (b'o', 750),
            (b'i', 700),
            (b'n', 670),
            (b's', 630),
            (b'h', 610),
            (b'r', 600),
            (b'd', 430),
            (b'l', 400),
            (b'c', 280),
            (b'u', 280),
            (b'm', 240),
            (b'w', 240),
            (b'f', 220),
            (b'g', 200),
            (b'y', 200),
            (b'p', 190),
            (b'b', 150),
            (b'v', 98),
            (b'k', 77),
            (b'j', 15),
            (b'x', 15),
            (b'q', 10),
            (b'z', 7),
        ] {
            assert_eq!(ci_freq(b), f, "ci_freq({:?})", b as char);
            // Case folding: uppercase yields the same frequency.
            assert_eq!(ci_freq(b.to_ascii_uppercase()), f);
        }
        // Digits share a single bucket.
        for d in b'0'..=b'9' {
            assert_eq!(ci_freq(d), 100);
        }
        // Everything else falls through to the default.
        for b in *b"!.@-~" {
            assert_eq!(ci_freq(b), 20);
        }
    }

    #[test]
    fn every_backend_agrees_with_the_scalar_oracle() {
        // `new` picks whichever backend this CPU supports, so the other dispatch
        // arms are only reached by overriding the choice.
        let hay = b"xxAbCdxxabcdxxABCDxxAbCxxabcdefxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxABCD";
        for needle in ["abcd", "a", "abcdef", "zz"] {
            let mut s = CiSubstring::new(needle);
            let oracle: Vec<Option<usize>> = (0..=hay.len())
                .map(|from| {
                    s.backend = Backend::Scalar;
                    s.find(hay, from)
                })
                .collect();
            for &backend in &super::super::backend::test_backends() {
                s.backend = backend;
                for (from, expected) in oracle.iter().enumerate() {
                    assert_eq!(
                        s.find(hay, from),
                        *expected,
                        "backend {backend:?} disagrees on {needle:?} at {from}"
                    );
                }
            }
        }
    }
}
