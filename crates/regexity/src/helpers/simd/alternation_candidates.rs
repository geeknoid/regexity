//! One-traversal candidate machine for wide alternations:
//! [`AlternationCandidates`].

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
#[cfg(test)]
use core::sync::atomic::{AtomicUsize, Ordering};

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
use super::backend::chunk;
use super::backend::{Backend, select_backend};
#[cfg(target_arch = "aarch64")]
use super::backend::{load_neon, neon_mask_nibbles};
#[cfg(target_arch = "x86_64")]
use super::backend::{load128, load256};

/// The fingerprint length, in bytes.
const FP: usize = 4;
/// The most bucket groups (of eight buckets each) the machine will build.
const MAX_GROUPS: usize = 4;
/// The most branch needles one machine will hold.
const MAX_NEEDLES: usize = 512;

/// A branch's required needle, and how to get from the needle back to the
/// position the branch itself could start at.
///
/// `lead` is the fixed number of bytes between the branch's start (or, when
/// `back` is set, the end of the branch's leading variable-width run) and the
/// needle's first byte. Recovering a start is therefore arithmetic, not a
/// second search.
#[derive(Clone, Debug)]
pub struct BranchNeedle<'a> {
    /// The needle bytes, in their as-written case.
    pub needle: &'a [u8],
    /// Fixed bytes from the branch start (or from the end of the leading run)
    /// to the needle.
    pub lead: u32,
    /// Whether the needle matches ASCII case-insensitively.
    pub ignore_case: bool,
    /// Whether the branch begins with `\b` and can only start on a byte that is
    /// an ASCII word byte, so a recovered start preceded by an ASCII word byte
    /// cannot begin a match.
    pub word_start: bool,
    /// Inclusive byte ranges of the branch's leading variable-width run, when it
    /// has one. Empty means the needle sits at a fixed offset from the start.
    pub back: &'a [(u8, u8)],
}

/// A 256-bit byte set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ByteSet([u64; 4]);

impl ByteSet {
    fn insert(&mut self, byte: u8) {
        self.0[(byte >> 6) as usize] |= 1u64 << (byte & 63);
    }

    fn contains(self, byte: u8) -> bool {
        self.0[(byte >> 6) as usize] >> (byte & 63) & 1 == 1
    }

    fn is_empty(self) -> bool {
        self.0 == [0; 4]
    }

    fn union(&mut self, other: Self) {
        for (slot, word) in self.0.iter_mut().zip(other.0) {
            *slot |= word;
        }
    }

    fn from_ranges(ranges: &[(u8, u8)]) -> Self {
        let mut set = Self::default();
        for &(lo, hi) in ranges {
            for byte in lo..=hi {
                set.insert(byte);
            }
        }
        set
    }
}

/// One needle, compiled.
#[derive(Debug)]
struct Needle {
    bytes: Box<[u8]>,
    /// Offset of the fingerprint window inside `bytes`.
    fingerprint_at: u32,
    lead: u32,
    ignore_case: bool,
    word_start: bool,
    back: Option<ByteSet>,
    run_index: u16,
    fingerprint_value: u32,
    fingerprint_mask: u32,
    discriminator_at: u32,
    discriminator: [u8; 2],
}

impl Needle {
    fn discriminator_matches(&self, hay: &[u8], start: usize) -> bool {
        let Some(discriminator_at) = start.checked_add(self.discriminator_at as usize) else {
            return false;
        };
        let Some(&byte) = hay.get(discriminator_at) else {
            return false;
        };
        self.discriminator.contains(&byte)
    }

    /// Whether this needle occurs with its fingerprint window at `at`.
    fn matches(&self, hay: &[u8], at: usize) -> bool {
        let Some(start) = at.checked_sub(self.fingerprint_at as usize) else {
            return false;
        };
        self.matches_at(hay, start)
    }

    fn matches_at(&self, hay: &[u8], start: usize) -> bool {
        let Some(window) = hay.get(start..start.wrapping_add(self.bytes.len())) else {
            return false;
        };
        if self.ignore_case {
            window.eq_ignore_ascii_case(&self.bytes)
        } else {
            window == &*self.bytes
        }
    }

    /// The distance from the fingerprint window back to the recovery anchor.
    fn recovery(&self) -> usize {
        self.fingerprint_at as usize + self.lead as usize
    }
}

#[derive(Clone, Copy, Default)]
struct RunBoundary {
    start: usize,
    end: usize,
}

/// Recovery state belongs to one search, never to a haystack reused by a caller.
struct Recovery {
    origin: usize,
    inline: Option<(usize, RunBoundary)>,
    runs: Vec<RunBoundary>,
    run_count: usize,
}

impl Recovery {
    fn run(&mut self, index: usize) -> &mut RunBoundary {
        if !self.runs.is_empty() {
            return &mut self.runs[index];
        }
        let (inline_index, boundary) = self
            .inline
            .get_or_insert_with(|| (index, RunBoundary::default()));
        if *inline_index == index {
            return boundary;
        }
        // One run-backed needle needs no heap storage, even across repeated hits.
        // Preserve its proven interval when another needle first needs a slot.
        self.runs = vec![RunBoundary::default(); self.run_count];
        self.runs[*inline_index] = *boundary;
        &mut self.runs[index]
    }
}

/// Whether `byte` is an ASCII word byte, which is what every `\b` dialect this
/// filter is used for agrees is a word byte.
fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// A rough per-byte frequency in ASCII-ish text, used only to pick fingerprint
/// windows and pack buckets. Being wrong costs candidates, never matches.
const fn byte_weight(byte: u8) -> u32 {
    match byte {
        b' ' => 180,
        b'e' | b'E' => 90,
        b't' | b'T' => 70,
        b'a' | b'A' => 65,
        b'o' | b'O' | b'i' | b'I' | b'n' | b'N' | b's' | b'S' => 60,
        b'r' | b'R' => 55,
        b'l' | b'L' => 40,
        b'\n' => 30,
        b'c' | b'C' | b'd' | b'D' => 30,
        b'u' | b'U' | b'h' | b'H' => 25,
        b'p' | b'P' | b'm' | b'M' => 22,
        b'_' | b'-' | b'.' | b',' => 20,
        b'f' | b'F' => 18,
        b'g' | b'G' => 16,
        b'y' | b'Y' => 15,
        b'b' | b'B' | b'w' | b'W' | b'0'..=b'9' => 12,
        b'v' | b'V' => 9,
        b'k' | b'K' => 7,
        b'x' | b'X' => 3,
        b'j' | b'J' => 2,
        b'q' | b'Q' | b'z' | b'Z' => 1,
        _ => 5,
    }
}

/// The total weight of the byte alphabet, the denominator of every estimate.
fn alphabet_weight() -> u64 {
    (0..=255u8).map(|byte| u64::from(byte_weight(byte))).sum()
}

/// The nibble-mask superset of one bucket at one fingerprint position.
///
/// A PSHUFB table cannot express a set of bytes, only a set of low nibbles
/// crossed with a set of high nibbles, so this is what the hardware will
/// actually test -- and what the packing has to be scored against.
#[derive(Clone, Copy, Default)]
struct NibbleSet {
    lo: u16,
    hi: u16,
}

impl NibbleSet {
    fn add(&mut self, byte: u8) {
        self.lo |= 1 << (byte & 0x0F);
        self.hi |= 1 << (byte >> 4);
    }

    fn wildcard() -> Self {
        Self {
            lo: u16::MAX,
            hi: u16::MAX,
        }
    }

    /// The summed weight of every byte this mask pair admits.
    fn weight(self) -> u64 {
        let mut total = 0u64;
        for high in 0..16u8 {
            if self.hi >> high & 1 == 0 {
                continue;
            }
            for low in 0..16u8 {
                if self.lo >> low & 1 == 1 {
                    total += u64::from(byte_weight(high << 4 | low));
                }
            }
        }
        total
    }
}

/// A candidate machine for a wide alternation: one forward traversal that finds
/// the leftmost position at which *any* branch could begin.
///
/// Every branch contributes a needle it must contain at a known displacement
/// from its own start, so a needle hit recovers a branch start by subtraction
/// rather than by a second search. All the needles share a single Teddy-style
/// nibble-mask fingerprint scan over `FP` bytes, spread across up to
/// [`MAX_GROUPS`] groups of eight buckets; a lane survives only if some bucket's
/// fingerprint matches, and the bucket names the handful of needles worth
/// verifying. Because every branch rides the same scan, adding branches costs
/// bucket pressure rather than another pass over the haystack.
///
/// ASCII case-insensitive needles add both letter cases to their masks.
/// Case-sensitive needles retain exact bytes, avoiding the punctuation and
/// mixed-sensitivity collisions caused by normalizing the whole haystack.
#[derive(Debug)]
pub struct AlternationCandidates {
    needles: Vec<Needle>,
    /// Needle indices per bucket, indexed by `group * 8 + bit`.
    bucket_needles: Vec<Box<[u32]>>,
    /// Needles shorter than the fingerprint, which the fixed-width scan cannot
    /// reach in the last `FP - 1` bytes of a haystack.
    tail_needles: Box<[u32]>,
    lo: Vec<[[u8; 16]; FP]>,
    hi: Vec<[[u8; 16]; FP]>,
    groups: usize,
    max_recovery: usize,
    max_back_recovery: usize,
    /// The union of every branch's leading-run byte set; empty when no branch
    /// has one, which is what lets the scan stop early.
    back_union: ByteSet,
    run_count: usize,
    backend: Backend,
    /// Haystack positions the scan has advanced over, summed across calls.
    ///
    /// The claim this filter exists to make -- that a wide alternation costs
    /// *one* forward traversal rather than one per candidate family -- is a
    /// statement about how far the scan walks, and no timing can state it
    /// exactly. This counter can, so the tests assert it instead of a duration.
    #[cfg(test)]
    scanned: AtomicUsize,
}

impl AlternationCandidates {
    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
    /// Build a machine for one needle per alternation branch.
    ///
    /// # Panics
    ///
    /// Panics if `branches` is empty, holds more than [`MAX_NEEDLES`] needles,
    /// or contains an empty needle -- all of which the emitter rules out before
    /// choosing this filter, and none of which has a meaningful runtime
    /// recovery.
    #[must_use]
    pub fn new(branches: &[BranchNeedle<'_>]) -> Self {
        assert!(
            !branches.is_empty() && branches.len() <= MAX_NEEDLES,
            "alternation candidate machine needs 1..={MAX_NEEDLES} needles, got {}",
            branches.len()
        );
        let mut needles = Vec::with_capacity(branches.len());
        let mut run_count = 0;
        for branch in branches {
            assert!(
                !branch.needle.is_empty(),
                "alternation candidate needles must be non-empty"
            );
            let back = (!branch.back.is_empty()).then(|| ByteSet::from_ranges(branch.back));
            let fingerprint_at = fingerprint_window(branch.needle, branch.ignore_case);
            let mut value = [0u8; FP];
            let mut mask = [0u8; FP];
            for (position, &byte) in branch.needle[fingerprint_at as usize..]
                .iter()
                .take(FP)
                .enumerate()
            {
                mask[position] = if branch.ignore_case && byte.is_ascii_alphabetic() {
                    !0x20
                } else {
                    u8::MAX
                };
                value[position] = byte & mask[position];
            }
            let (discriminator_at, discriminator) =
                discriminator(branch.needle, fingerprint_at, branch.ignore_case);
            let run_index = run_count as u16;
            run_count += usize::from(back.is_some_and(|set| !set.is_empty()));
            needles.push(Needle {
                fingerprint_at,
                bytes: branch.needle.into(),
                lead: branch.lead,
                ignore_case: branch.ignore_case,
                word_start: branch.word_start && back.is_none(),
                back,
                run_index,
                fingerprint_value: u32::from_ne_bytes(value),
                fingerprint_mask: u32::from_ne_bytes(mask),
                discriminator_at,
                discriminator,
            });
        }

        let (groups, assignment) = pack_buckets(&needles);
        let mut lo = vec![[[0u8; 16]; FP]; groups];
        let mut hi = vec![[[0u8; 16]; FP]; groups];
        let mut members = vec![Vec::new(); groups * 8];
        for (index, needle) in needles.iter().enumerate() {
            let bucket = assignment[index];
            let (group, bit) = (bucket / 8, 1u8 << (bucket % 8));
            for position in 0..FP {
                match fingerprint_bytes(needle, position) {
                    Some(bytes) => {
                        for byte in bytes {
                            lo[group][position][(byte & 0x0F) as usize] |= bit;
                            hi[group][position][(byte >> 4) as usize] |= bit;
                        }
                    }
                    None => {
                        for slot in 0..16 {
                            lo[group][position][slot] |= bit;
                            hi[group][position][slot] |= bit;
                        }
                    }
                }
            }
            members[bucket].push(index as u32);
        }

        let tail_needles = needles
            .iter()
            .enumerate()
            .filter(|(_, needle)| needle.bytes.len() < FP)
            .map(|(index, _)| index as u32)
            .collect();
        let max_recovery = needles
            .iter()
            .map(Needle::recovery)
            .max()
            .unwrap_or_default();
        let max_back_recovery = needles
            .iter()
            .filter(|needle| needle.back.is_some())
            .map(Needle::recovery)
            .max()
            .unwrap_or_default();
        let mut back_union = ByteSet::default();
        for needle in &needles {
            if let Some(set) = needle.back {
                back_union.union(set);
            }
        }

        Self {
            needles,
            bucket_needles: members.into_iter().map(Vec::into_boxed_slice).collect(),
            tail_needles,
            lo,
            hi,
            groups,
            max_recovery,
            max_back_recovery,
            back_union,
            run_count,
            backend: select_backend(),
            #[cfg(test)]
            scanned: AtomicUsize::new(0),
        }
    }

    /// The leftmost position at or after `from` at which some branch could
    /// begin, or `None` when no branch can begin anywhere at or after `from`.
    ///
    /// The result is a superset of the alternation's match starts, so the caller
    /// still verifies; what it may never do is skip one.
    #[must_use]
    pub fn find(&self, hay: &[u8], from: usize) -> Option<usize> {
        if from >= hay.len() {
            return None;
        }
        let mut best: Option<usize> = None;
        let mut recovery = Recovery {
            origin: from,
            inline: None,
            runs: Vec::new(),
            run_count: self.run_count,
        };
        let mut probe = from;
        // Once a start is in hand the scan is bounded: no needle far enough
        // ahead can recover anything earlier, so the traversal stops instead of
        // running on to the next needle occurrence somewhere in the haystack.
        let mut stop = hay.len();
        while let Some((at, start)) = self.next_hit(hay, probe, stop, &mut recovery) {
            if best.is_none_or(|current| start < current) {
                best = Some(start);
                if start == from {
                    break;
                }
                stop = stop.min(self.stop_after(hay, start));
            }
            probe = at + 1;
        }
        best
    }

    /// The first position whose needle hits cannot beat a start already found at
    /// `found`.
    ///
    /// For a fixed-offset needle that is just `found + max_recovery + 1`. A
    /// branch with a leading variable-width run can reach further back, but only
    /// through an unbroken run of that run's bytes, so the first byte outside
    /// the union of those runs pins the bound too. The window on that search is
    /// a cost cap, not a correctness one: not finding a byte outside the union
    /// leaves the scan unbounded, which is always sound.
    fn stop_after(&self, hay: &[u8], found: usize) -> usize {
        let mut stop = found.saturating_add(self.max_recovery).saturating_add(1);
        if !self.back_union.is_empty() {
            const WINDOW: usize = 4096;
            let window = &hay[found..hay.len().min(found.saturating_add(WINDOW))];
            let Some(outside) = window
                .iter()
                .position(|&byte| !self.back_union.contains(byte))
            else {
                return hay.len();
            };
            stop = stop.max(
                found
                    .saturating_add(outside)
                    .saturating_add(self.max_back_recovery)
                    .saturating_add(1),
            );
        }
        stop.min(hay.len())
    }

    /// The bucket mask of every bucket whose fingerprint matches at `at`.
    fn fingerprint(&self, hay: &[u8], at: usize) -> u32 {
        let mut mask = 0u32;
        for group in 0..self.groups {
            let mut tied = u8::MAX;
            for position in 0..FP {
                let byte = hay[at + position];
                tied &= self.lo[group][position][(byte & 0x0F) as usize]
                    & self.hi[group][position][(byte >> 4) as usize];
            }
            mask |= u32::from(tied) << (group * 8);
        }
        mask
    }

    /// The next position in `from..stop` with a verified needle that recovers a
    /// branch start at or after `origin`.
    fn next_hit(
        &self,
        hay: &[u8],
        from: usize,
        stop: usize,
        recovery: &mut Recovery,
    ) -> Option<(usize, usize)> {
        let hit = self.dispatch_hit(hay, from, stop, recovery);
        #[cfg(test)]
        {
            let end = hit.map_or_else(|| stop.min(hay.len()), |(at, _)| at + 1);
            self.scanned
                .fetch_add(end.saturating_sub(from), Ordering::Relaxed)
        };
        hit
    }

    fn dispatch_hit(
        &self,
        hay: &[u8],
        from: usize,
        stop: usize,
        recovery: &mut Recovery,
    ) -> Option<(usize, usize)> {
        if from >= stop {
            return None;
        }
        match self.backend {
            #[cfg(target_arch = "x86_64")]
            // SAFETY: `Backend::Avx2` is only reachable when AVX2 was confirmed
            // present, by `select_backend` in production and by the backend
            // tests (which filter through that same detection) in tests.
            Backend::Avx2 => unsafe { self.hit_avx2(hay, from, stop, recovery) },
            #[cfg(target_arch = "aarch64")]
            // SAFETY: NEON is part of the AArch64 baseline.
            Backend::Neon => unsafe { self.hit_neon(hay, from, stop, recovery) },
            _ => self.hit_scalar(hay, from, stop, recovery),
        }
    }

    fn hit_scalar(
        &self,
        hay: &[u8],
        from: usize,
        stop: usize,
        recovery: &mut Recovery,
    ) -> Option<(usize, usize)> {
        let windowed = hay.len().saturating_sub(FP - 1).min(stop);
        let mut at = from;
        while at < windowed {
            let mask = self.fingerprint(hay, at);
            if mask != 0
                && let Some(start) = self.recover_mask(hay, at, mask, recovery)
            {
                return Some((at, start));
            }
            at += 1;
        }
        self.hit_tail(hay, at.max(from), stop, recovery)
    }

    /// The last `FP - 1` positions, which the fixed-width fingerprint window
    /// cannot cover and where only a needle shorter than the window can start.
    fn hit_tail(
        &self,
        hay: &[u8],
        from: usize,
        stop: usize,
        recovery: &mut Recovery,
    ) -> Option<(usize, usize)> {
        if self.tail_needles.is_empty() {
            return None;
        }
        for at in from..hay.len().min(stop) {
            let mut best = None;
            for &index in &self.tail_needles {
                let needle = &self.needles[index as usize];
                if needle.matches(hay, at)
                    && let Some(start) = recover(needle, hay, at, recovery)
                {
                    if start == recovery.origin {
                        return Some((at, start));
                    }
                    best = Some(best.map_or(start, |current: usize| current.min(start)));
                }
            }
            if let Some(start) = best {
                return Some((at, start));
            }
        }
        None
    }

    /// Verify every needle named by `mask` once and return the earliest start
    /// any of them recovers.
    fn recover_mask(
        &self,
        hay: &[u8],
        at: usize,
        mask: u32,
        recovery: &mut Recovery,
    ) -> Option<usize> {
        let mut best = None;
        let fingerprint =
            u32::from_ne_bytes(hay[at..at + FP].try_into().expect("checked fingerprint"));
        let mut bits = mask;
        while bits != 0 {
            let bucket = bits.trailing_zeros() as usize;
            bits &= bits - 1;
            for &index in &self.bucket_needles[bucket] {
                let needle = &self.needles[index as usize];
                if fingerprint & needle.fingerprint_mask != needle.fingerprint_value {
                    continue;
                }
                let Some(needle_at) = at.checked_sub(needle.fingerprint_at as usize) else {
                    continue;
                };
                if !needle.discriminator_matches(hay, needle_at) {
                    continue;
                }
                if needle.matches_at(hay, needle_at)
                    && let Some(start) = recover(needle, hay, at, recovery)
                {
                    if start == recovery.origin {
                        return Some(start);
                    }
                    best = Some(best.map_or(start, |current: usize| current.min(start)));
                }
            }
        }
        best
    }

    #[cfg(target_arch = "x86_64")]
    #[target_feature(enable = "avx2")]
    fn hit_avx2(
        &self,
        hay: &[u8],
        from: usize,
        stop: usize,
        recovery: &mut Recovery,
    ) -> Option<(usize, usize)> {
        use core::arch::x86_64::*;
        const LANES: usize = 32;
        let n = hay.len();
        let mut base = from;
        let mut tables = [[_mm256_setzero_si256(); FP * 2]; MAX_GROUPS];
        for (group, table) in tables.iter_mut().enumerate().take(self.groups) {
            for position in 0..FP {
                table[position * 2] = bcast(&self.lo[group][position]);
                table[position * 2 + 1] = bcast(&self.hi[group][position]);
            }
        }
        let low_mask = _mm256_set1_epi8(0x0F);
        let zero = _mm256_setzero_si256();
        while base + LANES + FP - 1 <= n && base < stop {
            let mut folded = [zero; FP];
            for (position, slot) in folded.iter_mut().enumerate() {
                let block = chunk::<LANES>(hay, base + position).expect("checked SIMD block");
                *slot = load256(block);
            }
            let mut any = 0u32;
            let mut tied = [zero; MAX_GROUPS];
            for group in 0..self.groups {
                let mut acc = _mm256_set1_epi8(-1);
                for position in 0..FP {
                    acc = _mm256_and_si256(
                        acc,
                        teddy_match(
                            folded[position],
                            tables[group][position * 2],
                            tables[group][position * 2 + 1],
                            low_mask,
                        ),
                    );
                }
                tied[group] = acc;
                any |= (!_mm256_movemask_epi8(_mm256_cmpeq_epi8(acc, zero))) as u32;
            }
            if base + LANES > stop {
                any &= (1u32 << (stop - base)) - 1;
            }
            if any != 0 {
                let mut lanes = [[0u8; LANES]; MAX_GROUPS];
                for group in 0..self.groups {
                    lanes[group] = lane_bytes(tied[group]);
                }
                let mut bits = any;
                while bits != 0 {
                    let lane = bits.trailing_zeros() as usize;
                    let mut mask = 0u32;
                    for (group, bytes) in lanes.iter().enumerate().take(self.groups) {
                        mask |= u32::from(bytes[lane]) << (group * 8);
                    }
                    let at = base + lane;
                    if let Some(start) = self.recover_mask(hay, at, mask, recovery) {
                        return Some((at, start));
                    }
                    bits &= bits - 1;
                }
            }
            base += LANES;
        }
        self.hit_scalar(hay, base, stop, recovery)
    }

    #[cfg(target_arch = "aarch64")]
    #[target_feature(enable = "neon")]
    fn hit_neon(
        &self,
        hay: &[u8],
        from: usize,
        stop: usize,
        recovery: &mut Recovery,
    ) -> Option<(usize, usize)> {
        use core::arch::aarch64::*;
        const LANES: usize = 16;
        let n = hay.len();
        let mut base = from;
        let zero = vdupq_n_u8(0);
        let mut tables = [[zero; FP * 2]; MAX_GROUPS];
        for group in 0..self.groups {
            for position in 0..FP {
                tables[group][position * 2] = load_neon(&self.lo[group][position]);
                tables[group][position * 2 + 1] = load_neon(&self.hi[group][position]);
            }
        }
        let low_mask = vdupq_n_u8(0x0F);
        while base + LANES + FP - 1 <= n && base < stop {
            let mut folded = [zero; FP];
            for (position, slot) in folded.iter_mut().enumerate() {
                let block = chunk::<LANES>(hay, base + position).expect("checked SIMD block");
                *slot = load_neon(block);
            }
            let mut any = 0u64;
            let mut tied = [zero; MAX_GROUPS];
            for group in 0..self.groups {
                let mut acc = vdupq_n_u8(u8::MAX);
                for position in 0..FP {
                    acc = vandq_u8(
                        acc,
                        teddy_match_neon(
                            folded[position],
                            tables[group][position * 2],
                            tables[group][position * 2 + 1],
                            low_mask,
                        ),
                    );
                }
                tied[group] = acc;
                any |= neon_mask_nibbles(vtstq_u8(acc, acc));
            }
            if base + LANES > stop {
                any &= (1u64 << ((stop - base) << 2)) - 1;
            }
            if any != 0 {
                let mut lanes = [[0u8; LANES]; MAX_GROUPS];
                for group in 0..self.groups {
                    lanes[group] = lane_bytes_neon(tied[group]);
                }
                let mut bits = any;
                while bits != 0 {
                    let lane = bits.trailing_zeros() as usize >> 2;
                    bits &= !(0xFu64 << (lane << 2));
                    let mut mask = 0u32;
                    for group in 0..self.groups {
                        mask |= u32::from(lanes[group][lane]) << (group * 8);
                    }
                    let at = base + lane;
                    if let Some(start) = self.recover_mask(hay, at, mask, recovery) {
                        return Some((at, start));
                    }
                }
            }
            base += LANES;
        }
        self.hit_scalar(hay, base, stop, recovery)
    }
}

/// The branch start a needle hit at `at` recovers, when it recovers one at or
/// after `from`.
fn recover(needle: &Needle, hay: &[u8], at: usize, recovery: &mut Recovery) -> Option<usize> {
    let from = recovery.origin;
    let anchor = at.checked_sub(needle.recovery())?;
    if anchor < from {
        return None;
    }
    let Some(run) = needle.back else {
        if needle.word_start && anchor > 0 && is_word_byte(hay[anchor - 1]) {
            return None;
        }
        return Some(anchor);
    };
    if run.is_empty() || anchor == from {
        return Some(anchor);
    }
    // The branch's leading run is a contiguous class run ending at `anchor`, so
    // its leftmost start is the one this call must report; clamping at `from`
    // keeps a later re-entry able to report the positions after it.
    let cached = recovery.run(needle.run_index as usize);
    // Each needle's anchors advance monotonically. Reuse the proven interval
    // when this backward walk reaches it, so no run prefix is scanned twice.
    debug_assert!(anchor >= cached.end);
    let mut start = anchor;
    while start > from && start > cached.end && run.contains(hay[start - 1]) {
        start -= 1;
    }
    if start == cached.end {
        start = cached.start.max(from);
    }
    *cached = RunBoundary { start, end: anchor };
    Some(start)
}

/// The fingerprint byte a needle contributes at one window position, or `None`
/// when the needle is too short to reach it.
fn fingerprint_bytes(needle: &Needle, position: usize) -> Option<impl Iterator<Item = u8>> {
    let &byte = needle
        .bytes
        .get(needle.fingerprint_at as usize + position)?;
    let folded = needle.ignore_case && byte.is_ascii_alphabetic();
    Some(
        [byte, byte ^ 0x20]
            .into_iter()
            .take(if folded { 2 } else { 1 }),
    )
}

/// The rarest `FP`-byte window of a needle, by the static weight model.
fn fingerprint_window(needle: &[u8], ignore_case: bool) -> u32 {
    let Some(last) = needle.len().checked_sub(FP) else {
        return 0;
    };
    let cost = |offset: usize| {
        needle[offset..offset + FP]
            .iter()
            .map(|&byte| {
                let weight = u64::from(byte_weight(byte));
                if ignore_case && byte.is_ascii_alphabetic() {
                    weight.saturating_add(u64::from(byte_weight(byte ^ 0x20)))
                } else {
                    weight
                }
            })
            .product::<u64>()
    };
    (0..=last)
        .min_by_key(|&offset| cost(offset))
        .unwrap_or_default() as u32
}

fn discriminator(needle: &[u8], fingerprint_at: u32, ignore_case: bool) -> (u32, [u8; 2]) {
    let fingerprint = fingerprint_at as usize..fingerprint_at as usize + FP;
    let ranked = || {
        needle.iter().enumerate().min_by_key(|(_, byte)| {
            let weight = byte_weight(**byte);
            if ignore_case && byte.is_ascii_alphabetic() {
                weight.saturating_add(byte_weight(**byte ^ 0x20))
            } else {
                weight
            }
        })
    };
    let (at, &byte) = needle
        .iter()
        .enumerate()
        .filter(|(at, _)| !fingerprint.contains(at))
        .min_by_key(|(_, byte)| {
            let weight = byte_weight(**byte);
            if ignore_case && byte.is_ascii_alphabetic() {
                weight.saturating_add(byte_weight(**byte ^ 0x20))
            } else {
                weight
            }
        })
        .or_else(ranked)
        .expect("candidate needles are non-empty");
    if ignore_case && byte.is_ascii_alphabetic() {
        (at as u32, [byte, byte ^ 0x20])
    } else {
        (at as u32, [byte; 2])
    }
}

/// Spread the needles over as few groups of eight buckets as keep the estimated
/// false-positive rate under control, and return the packing.
///
/// Bucket packing is what decides the scan's selectivity: a bucket's admitted
/// byte set at each position is the *product* of its members' low and high
/// nibble sets, so two needles that share nothing still widen each other. The
/// greedy places each needle in whichever bucket it widens least, which is what
/// keeps a wide alternation's fingerprint sharp enough to be worth running.
fn pack_buckets(needles: &[Needle]) -> (usize, Vec<usize>) {
    // A group costs one more round of vector table lookups over every byte; a
    // candidate costs a store, a bucket walk and a needle compare. Measured
    // against each other on a wide alternation those come out about 3700
    // candidate-fractions to the group, and the weight model's independence
    // assumption undercounts real text's clustering by roughly the same factor
    // for every group count, so the comparison it is used for survives it.
    const CANDIDATE_WEIGHT: u64 = 3700;
    let total = alphabet_weight();
    let denominator = total
        .saturating_mul(total)
        .saturating_mul(total)
        .saturating_mul(total);
    let mut best: Option<(u64, usize, Vec<usize>)> = None;
    for groups in 1..=MAX_GROUPS {
        let (assignment, estimate) = greedy_pack(needles, groups);
        let cost = (groups as u64)
            .saturating_mul(denominator)
            .saturating_add(estimate.saturating_mul(CANDIDATE_WEIGHT));
        if best.as_ref().is_none_or(|(current, ..)| cost < *current) {
            best = Some((cost, groups, assignment));
        }
    }
    let (_, groups, assignment) = best.expect("at least one group count is tried");
    (groups, assignment)
}

/// Greedily pack `needles` into `groups * 8` buckets, returning the packing and
/// the estimated number of candidate positions per `alphabet_weight().pow(FP)`.
fn greedy_pack(needles: &[Needle], groups: usize) -> (Vec<usize>, u64) {
    let buckets = groups * 8;
    let mut sets = vec![[NibbleSet::default(); FP]; buckets];
    let mut used = vec![false; buckets];
    let mut assignment = vec![0usize; needles.len()];
    // Admit the most selective needles first, so common fingerprints cannot
    // consume the buckets that keep rare fingerprints narrow.
    let mut order = (0..needles.len()).collect::<Vec<_>>();
    order.sort_by_key(|&index| {
        let needle = &needles[index];
        (
            needle.bytes.len().min(FP),
            weight(&widened(&[NibbleSet::default(); FP], needle)),
            array::from_fn::<u8, FP, _>(|position| {
                fingerprint_bytes(needle, position)
                    .and_then(|mut bytes| bytes.next())
                    .unwrap_or_default()
            }),
        )
    });
    for index in order {
        let needle = &needles[index];
        let mut best = (u64::MAX, 0usize);
        for bucket in 0..buckets {
            let before = if used[bucket] {
                weight(&sets[bucket])
            } else {
                0
            };
            let after = weight(&widened(&sets[bucket], needle));
            let cost = after.saturating_sub(before);
            if cost < best.0 {
                best = (cost, bucket);
            }
        }
        assignment[index] = best.1;
        sets[best.1] = widened(&sets[best.1], needle);
        used[best.1] = true;
    }
    let estimate = sets
        .iter()
        .zip(&used)
        .filter(|&(_, &used)| used)
        .map(|(set, _)| weight(set))
        .fold(0u64, u64::saturating_add);
    (assignment, estimate)
}

/// A bucket's masks after admitting one more needle.
fn widened(set: &[NibbleSet; FP], needle: &Needle) -> [NibbleSet; FP] {
    array::from_fn(|position| {
        let mut slot = set[position];
        match fingerprint_bytes(needle, position) {
            Some(bytes) => {
                for byte in bytes {
                    slot.add(byte);
                }
            }
            None => slot = NibbleSet::wildcard(),
        }
        slot
    })
}

/// The weight product of a bucket's masks: how much of the alphabet, weighted by
/// how often each byte turns up, this bucket admits at a random position.
fn weight(set: &[NibbleSet; FP]) -> u64 {
    set.iter()
        .map(|position| position.weight())
        .fold(1u64, u64::saturating_mul)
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
    // SAFETY: `out` is exactly the 32 bytes the store writes, and the unaligned
    // form imposes no alignment requirement on the destination.
    unsafe { _mm256_storeu_si256(out.as_mut_ptr().cast(), v) };
    out
}

/// The buckets whose fingerprint byte matches each input byte.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
fn teddy_match(
    v: core::arch::x86_64::__m256i,
    lo: core::arch::x86_64::__m256i,
    hi: core::arch::x86_64::__m256i,
    low_mask: core::arch::x86_64::__m256i,
) -> core::arch::x86_64::__m256i {
    use core::arch::x86_64::*;
    let low = _mm256_shuffle_epi8(lo, _mm256_and_si256(v, low_mask));
    let high = _mm256_shuffle_epi8(hi, _mm256_and_si256(_mm256_srli_epi16(v, 4), low_mask));
    _mm256_and_si256(low, high)
}

/// The 16 per-lane bucket bytes of a vector, as an array.
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
fn lane_bytes_neon(v: core::arch::aarch64::uint8x16_t) -> [u8; 16] {
    use core::arch::aarch64::*;
    let mut out = [0u8; 16];
    // SAFETY: `out` is exactly the 16 bytes the store writes.
    unsafe { vst1q_u8(out.as_mut_ptr(), v) };
    out
}

/// NEON twin of [`teddy_match`].
#[cfg(target_arch = "aarch64")]
#[target_feature(enable = "neon")]
fn teddy_match_neon(
    v: core::arch::aarch64::uint8x16_t,
    lo: core::arch::aarch64::uint8x16_t,
    hi: core::arch::aarch64::uint8x16_t,
    low_mask: core::arch::aarch64::uint8x16_t,
) -> core::arch::aarch64::uint8x16_t {
    use core::arch::aarch64::*;
    let low = vqtbl1q_u8(lo, vandq_u8(v, low_mask));
    let high = vqtbl1q_u8(hi, vshrq_n_u8(v, 4));
    vandq_u8(low, high)
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::unwrap_used,
        clippy::unreadable_literal,
        clippy::needless_range_loop,
        reason = "test"
    )]
    use super::super::rng::Rng;
    use super::super::test_alphabet::HAYSTACK_BYTES;
    use super::*;
    use alloc::string::String;
    use core::sync::atomic::Ordering;

    /// One branch's filter obligation, owning what [`BranchNeedle`] borrows.
    #[derive(Clone, Debug)]
    struct Spec {
        needle: Vec<u8>,
        lead: u32,
        ignore_case: bool,
        word_start: bool,
        back: Vec<(u8, u8)>,
    }

    impl Spec {
        fn new(needle: &str) -> Self {
            Self {
                needle: needle.as_bytes().to_vec(),
                lead: 0,
                ignore_case: false,
                word_start: false,
                back: Vec::new(),
            }
        }

        fn lead(mut self, lead: u32) -> Self {
            self.lead = lead;
            self
        }

        fn folded(mut self) -> Self {
            self.ignore_case = true;
            self
        }

        fn word_start(mut self) -> Self {
            self.word_start = true;
            self
        }

        fn back(mut self, ranges: &[(u8, u8)]) -> Self {
            self.back = ranges.to_vec();
            self
        }
    }

    fn branches(specs: &[Spec]) -> Vec<BranchNeedle<'_>> {
        specs
            .iter()
            .map(|spec| BranchNeedle {
                needle: &spec.needle,
                lead: spec.lead,
                ignore_case: spec.ignore_case,
                word_start: spec.word_start,
                back: &spec.back,
            })
            .collect()
    }

    fn machine(specs: &[Spec]) -> AlternationCandidates {
        AlternationCandidates::new(&branches(specs))
    }

    /// The leftmost candidate start, derived from the branch obligations alone.
    ///
    /// This is the oracle the machine cannot be: it consults no fingerprint, no
    /// bucket and no stop bound. It says only *what a candidate is* -- a needle
    /// occurrence, its start recovered by subtraction and by walking a leading
    /// class run -- and then takes the smallest. A shared error is therefore not
    /// possible: nothing here reads the tables the scan reads.
    fn semantic_find(specs: &[BranchNeedle<'_>], hay: &[u8], from: usize) -> Option<usize> {
        let mut best: Option<usize> = None;
        for at in 0..=hay.len() {
            for branch in specs {
                let Some(window) = hay.get(at..at + branch.needle.len()) else {
                    continue;
                };
                let hit = if branch.ignore_case {
                    window.eq_ignore_ascii_case(branch.needle)
                } else {
                    window == branch.needle
                };
                if !hit {
                    continue;
                }
                let Some(anchor) = at.checked_sub(branch.lead as usize) else {
                    continue;
                };
                if anchor < from {
                    continue;
                }
                let start = if branch.back.is_empty() {
                    if branch.word_start && anchor > 0 && is_word_byte(hay[anchor - 1]) {
                        continue;
                    }
                    anchor
                } else {
                    let mut walk = anchor;
                    while walk > from
                        && branch
                            .back
                            .iter()
                            .any(|&(lo, hi)| (lo..=hi).contains(&hay[walk - 1]))
                    {
                        walk -= 1;
                    }
                    walk
                };
                best = Some(best.map_or(start, |current: usize| current.min(start)));
            }
        }
        best
    }

    #[track_caller]
    fn assert_every_backend_finds(specs: &[Spec], hay: &[u8], from: usize, want: Option<usize>) {
        let refs = branches(specs);
        assert_eq!(
            semantic_find(&refs, hay, from),
            want,
            "the oracle disagrees with the expected answer, so the test is wrong"
        );
        let mut m = AlternationCandidates::new(&refs);
        for &backend in &super::super::backend::test_backends() {
            m.backend = backend;
            assert_eq!(
                m.find(hay, from),
                want,
                "backend {backend:?} on {:?} from {from}",
                String::from_utf8_lossy(hay)
            );
        }
    }

    /// Every backend, over randomly shaped branches, against the oracle.
    #[test]
    fn every_backend_agrees_with_the_semantic_oracle() {
        const NEEDLE_BYTES: &[u8] = b"abABzZ019.@[\\]^_ `{|}~-";
        let mut rng = Rng(0x243F6A8885A308D3);
        for _ in 0..400 {
            let count = 1 + (rng.next() % 12) as usize;
            let specs: Vec<Spec> = (0..count)
                .map(|_| {
                    let len = 1 + (rng.next() % 6) as usize;
                    let needle: Vec<u8> = (0..len)
                        .map(|_| NEEDLE_BYTES[(rng.next() as usize) % NEEDLE_BYTES.len()])
                        .collect();
                    let back = match rng.next() % 4 {
                        0 => alloc::vec![(b'0', b'9')],
                        1 => alloc::vec![(b'a', b'z'), (b'A', b'Z')],
                        _ => Vec::new(),
                    };
                    Spec {
                        needle,
                        lead: (rng.next() % 5) as u32,
                        ignore_case: rng.next().is_multiple_of(2),
                        word_start: rng.next().is_multiple_of(3),
                        back,
                    }
                })
                .collect();
            // Long enough that every vector path runs its chunk loop and its tail.
            let len = (rng.next() % 200) as usize;
            let hay: Vec<u8> = (0..len)
                .map(|_| HAYSTACK_BYTES[(rng.next() as usize) % HAYSTACK_BYTES.len()])
                .collect();
            let refs = branches(&specs);
            let mut m = AlternationCandidates::new(&refs);
            for &from in &[0usize, 1, 7, 33] {
                if from > hay.len() {
                    continue;
                }
                let want = semantic_find(&refs, &hay, from);
                for &backend in &super::super::backend::test_backends() {
                    m.backend = backend;
                    assert_eq!(
                        m.find(&hay, from),
                        want,
                        "backend {backend:?} specs={specs:?} from={from} hay={:?}",
                        String::from_utf8_lossy(&hay)
                    );
                }
            }
        }
    }

    /// Declaration order is the alternation's tie-break, but it is not the
    /// filter's: the filter owes the caller the leftmost start any branch could
    /// have, whichever branch that is. A machine that returned the first
    /// *declared* branch's hit would skip an earlier start belonging to a later
    /// branch, and the alternation would lose a match it must report.
    #[test]
    fn a_later_branch_with_an_earlier_start_is_not_lost() {
        let specs = [Spec::new("zulu"), Spec::new("alpha")];
        assert_every_backend_finds(&specs, b"...alpha...zulu...", 0, Some(3));
        // And with the declaration order reversed, the same answer.
        let reversed = [Spec::new("alpha"), Spec::new("zulu")];
        assert_every_backend_finds(&reversed, b"...alpha...zulu...", 0, Some(3));
    }

    /// Needles that share a prefix land in overlapping nibble supersets, so the
    /// bucket that names one names the other; only the verify tells them apart.
    #[test]
    fn overlapping_prefixes_each_recover_their_own_start() {
        let specs = [
            Spec::new("token"),
            Spec::new("tokenizer"),
            Spec::new("toke"),
            Spec::new("tok"),
        ];
        assert_every_backend_finds(&specs, b"xx tokenizer", 0, Some(3));
        assert_every_backend_finds(&specs, b"xx tokenizer", 4, None);
        assert_every_backend_finds(&specs, b"xx tokenizer tok", 4, Some(13));
        assert_every_backend_finds(&specs, b"...tok...", 0, Some(3));
    }

    /// Exact and folded needles can share one machine without weakening the
    /// exact needle's mask.
    #[test]
    fn a_case_sensitive_needle_rejects_the_folded_hit_its_neighbour_accepts() {
        let specs = [Spec::new("SECRET"), Spec::new("apikey").folded()];
        assert_every_backend_finds(&specs, b"...secret...", 0, None);
        assert_every_backend_finds(&specs, b"...APIKEY...", 0, Some(3));
        assert_every_backend_finds(&specs, b"...SECRET...", 0, Some(3));
    }

    #[test]
    fn an_exact_punctuation_byte_is_not_normalized() {
        let specs = [Spec::new("@ABC"), Spec::new("apikey").folded()];
        assert_every_backend_finds(&specs, b"...`ABC...", 0, None);
        assert_every_backend_finds(&specs, b"...@ABC...", 0, Some(3));
    }

    #[test]
    fn a_folded_fingerprint_only_ignores_case_for_letters() {
        let specs = [Spec::new("Az@Q").folded(), Spec::new("a@").folded()];
        assert_every_backend_finds(&specs, b"...aZ@q...", 0, Some(3));
        assert_every_backend_finds(&specs, b"...aZ\0q...", 0, None);
        assert_every_backend_finds(&specs, b"...A\0", 0, None);
        assert_every_backend_finds(&specs, b"...A@", 0, Some(3));
    }

    #[test]
    fn an_out_of_window_discriminator_preserves_matches() {
        let specs = [Spec::new("common-prefix-zq-tail")];
        assert_every_backend_finds(&specs, b"...common-prefix-aa-tail...", 0, None);
        assert_every_backend_finds(&specs, b"...common-prefix-zq-tail...", 0, Some(3));
    }

    #[test]
    fn a_short_needle_reuses_a_fingerprint_byte_as_its_discriminator() {
        let specs = [Spec::new("ab"), Spec::new("cd").folded()];
        assert_every_backend_finds(&specs, b"...aB...", 0, None);
        assert_every_backend_finds(&specs, b"...ab...", 0, Some(3));
        assert_every_backend_finds(&specs, b"...CD...", 0, Some(3));
    }

    /// A needle in the middle of a branch: the start is the hit minus the fixed
    /// bytes before it, and a hit too close to the front recovers nothing.
    #[test]
    fn an_inner_literal_recovers_the_branch_start_by_subtraction() {
        let specs = [Spec::new(".apps.googleusercontent.com").lead(33)];
        let mut hay = alloc::vec![b'x'; 40];
        hay.extend_from_slice(b".apps.googleusercontent.com");
        assert_every_backend_finds(&specs, &hay, 0, Some(7));
        // Resuming past the recovered start rejects the only hit there is.
        assert_every_backend_finds(&specs, &hay, 8, None);
        // Too near the front to recover a start at all.
        assert_every_backend_finds(&specs, b"..apps.googleusercontent.com", 0, None);
    }

    /// A leading variable-width run: the start is the left end of the run, and
    /// re-entry clamps it rather than losing the candidate.
    #[test]
    fn a_leading_run_recovers_to_the_left_end_of_the_run() {
        let specs = [Spec::new(".myshopify.com").back(&[(b'a', b'z'), (b'0', b'9')])];
        let hay = b"   shop42.myshopify.com  ";
        assert_every_backend_finds(&specs, hay, 0, Some(3));
        // Re-entering inside the run clamps at the resume point: the branch may
        // still match from there, so rejecting the hit would lose it.
        assert_every_backend_finds(&specs, hay, 5, Some(5));
        assert_every_backend_finds(&specs, hay, 9, Some(9));
        // Past the needle itself there is nothing left.
        assert_every_backend_finds(&specs, hay, 10, None);
    }

    /// `\b` before a literal: a recovered start whose predecessor is a word byte
    /// cannot begin a match, and rejecting it is what makes the filter tight.
    #[test]
    fn a_word_start_needle_rejects_a_start_inside_a_word() {
        let specs = [Spec::new("key").word_start()];
        assert_every_backend_finds(&specs, b"the key", 0, Some(4));
        assert_every_backend_finds(&specs, b"monkey", 0, None);
        assert_every_backend_finds(&specs, b"key", 0, Some(0));
        assert_every_backend_finds(&specs, b"9key", 0, None);
        assert_every_backend_finds(&specs, b"-key", 0, Some(1));
    }

    /// A haystack no branch can match: the answer is `None` from every start,
    /// including one past the end.
    #[test]
    fn a_haystack_no_branch_matches_yields_nothing() {
        let specs = [
            Spec::new("alpha"),
            Spec::new("bravo").lead(3),
            Spec::new("charlie").folded(),
            Spec::new("delta").back(&[(b'0', b'9')]),
        ];
        let hay = b"nothing here but ordinary words and 12345 digits";
        for from in 0..=hay.len() {
            assert_eq!(machine(&specs).find(hay, from), None, "from {from}");
        }
        assert_eq!(machine(&specs).find(hay, hay.len() + 1), None);
    }

    /// A needle shorter than the fingerprint window cannot be found by the
    /// fixed-width scan in the last `FP - 1` bytes, which is what the tail pass
    /// is for -- and the boundary is exactly where an off-by-one hides.
    #[test]
    fn a_short_needle_is_found_in_the_final_bytes() {
        let specs = [Spec::new("ab"), Spec::new("longer-needle")];
        for tail in 0..8usize {
            let mut hay = alloc::vec![b'.'; tail];
            hay.extend_from_slice(b"ab");
            let want = Some(tail);
            assert_every_backend_finds(&specs, &hay, 0, want);
        }
    }

    /// Zero-length input, and a start at the very end.
    #[test]
    fn an_empty_haystack_and_an_end_start_find_nothing() {
        let specs = [Spec::new("ab"), Spec::new("cdef")];
        assert_every_backend_finds(&specs, b"", 0, None);
        assert_every_backend_finds(&specs, b"abcdef", 6, None);
    }

    /// The claim: the cost of the scan is one traversal of the haystack, and
    /// adding branches does not add a second.
    ///
    /// Asserted on the counter rather than on a clock, and on a haystack no
    /// branch matches so that the walk is the whole of the work: two branches
    /// and thirty-two branches must both read the haystack exactly once. A
    /// design that gave each candidate family a stream of its own would read it
    /// thirty-two times, and would pass every correctness test above.
    #[test]
    fn branch_count_does_not_multiply_the_traversal() {
        let hay: Vec<u8> = (0..4096u32).map(|i| b"qxjz"[(i % 4) as usize]).collect();
        let names = [
            "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel", "india",
            "juliet", "kilo", "lima", "mike", "november", "oscar", "papa", "quebec", "romeo",
            "sierra", "tango", "uniform", "victor", "whiskey", "xray", "yankee", "zulu", "anvil",
            "birch", "cedar", "dahlia", "elm", "fern",
        ];
        let mut counts = Vec::new();
        for width in [2usize, 8, 32] {
            let specs: Vec<Spec> = names[..width].iter().copied().map(Spec::new).collect();
            let m = machine(&specs);
            assert_eq!(m.find(&hay, 0), None);
            counts.push(m.scanned.load(Ordering::Relaxed));
        }
        assert_eq!(
            counts,
            alloc::vec![hay.len(); 3],
            "the traversal must be one pass at every branch count"
        );
    }

    /// The same claim over a haystack that *does* match, swept to exhaustion:
    /// the scan restarts after every candidate, so the bound is one traversal
    /// plus the bounded re-read each candidate costs -- never a pass per branch.
    #[test]
    fn a_full_sweep_costs_one_traversal_plus_bounded_re_reads() {
        let mut hay = Vec::new();
        for i in 0..512u32 {
            hay.extend_from_slice(b"........");
            if i % 8 == 0 {
                hay.extend_from_slice(b"needle-42");
            }
        }
        let specs = [
            Spec::new("needle-42").lead(0),
            Spec::new("haystack"),
            Spec::new("qqqq"),
        ];
        let m = machine(&specs);
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(start) = m.find(&hay, from) {
            found.push(start);
            from = start + 1;
        }
        assert_eq!(found.len(), 64);
        let scanned = m.scanned.load(Ordering::Relaxed);
        let bound = hay.len() + found.len() * (m.max_recovery + FP + 1);
        assert!(
            scanned <= bound,
            "sweep read {scanned} positions of a {}-byte haystack (bound {bound})",
            hay.len()
        );
    }

    /// A needle no branch can supply is a caller error, not a filter it can
    /// silently widen to everything.
    #[test]
    #[should_panic(expected = "non-empty")]
    fn an_empty_needle_is_rejected() {
        let spec = [Spec::new("")];
        drop(machine(&spec));
    }

    /// More needles than the bucket packing can hold.
    #[test]
    #[should_panic(expected = "needles")]
    fn too_many_needles_are_rejected() {
        let specs: Vec<Spec> = (0..=MAX_NEEDLES)
            .map(|i| Spec::new("x").needle_indexed(i))
            .collect();
        drop(machine(&specs));
    }

    impl Spec {
        /// A distinct needle per index, so the rejection is about the count.
        fn needle_indexed(mut self, index: usize) -> Self {
            self.needle = alloc::format!("n{index:04}").into_bytes();
            self
        }
    }
}
