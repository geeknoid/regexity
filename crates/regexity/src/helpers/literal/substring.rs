//! Fixed-needle substring search: [`Substring`].

mod substring_rev;
use core::mem;
pub use substring_rev::SubstringRev;

use alloc::boxed::Box;

use crate::helpers::simd::{FixedByteSetScanner, PairSetScanner, ProbeScanner};

/// Reusable SIMD substring searcher for a fixed needle. Build the
/// `memmem::Finder` once per pattern via `OnceLock` to avoid per-call setup.
#[derive(Debug)]
pub struct Substring {
    pub(super) finder: memchr::memmem::Finder<'static>,
    single: Option<u8>,
    needle: &'static [u8],
    pub(super) probe: Option<(u8, usize)>,
    /// The rarest byte of a two- or three-byte needle that has no `probe`,
    /// which only searches of haystacks too short for the finder use.
    short_probe: Option<(u8, usize)>,
    pair: Option<ProbeScanner>,
    /// A vector scanner for the probe byte of a short needle, which
    /// [`PrefixCandidates`](super::prefix_candidates::PrefixCandidates)
    /// streams once candidates prove dense.
    probe_stream: Option<FixedByteSetScanner<1>>,
}

impl Substring {
    /// Build a searcher for a `'static` needle, borrowing it.
    ///
    /// This is what generated code calls: every emitted needle is a byte-string
    /// literal, so it already has the `'static` lifetime the finder wants and
    /// nothing needs to be copied.
    #[must_use]
    pub fn new(needle: &'static [u8]) -> Self {
        let rarest = (needle.len() >= 2).then(|| rarest_probe(needle)).flatten();
        let (probe, short_probe) = if needle.len() >= 4 {
            (rarest, None)
        } else {
            (None, rarest)
        };
        Self {
            finder: memchr::memmem::Finder::new(needle),
            single: match needle {
                [byte] => Some(*byte),
                _ => None,
            },
            needle,
            probe,
            short_probe,
            pair: pair_scanner(needle),
            probe_stream: probe_stream(needle, probe),
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The needle.
    #[inline(always)]
    pub(super) const fn needle(&self) -> &'static [u8] {
        self.needle
    }

    /// Cache a byte probe for a shared Count prefix of at least two bytes.
    #[doc(hidden)]
    #[must_use]
    pub fn new_count_prefix(needle: &'static [u8]) -> Self {
        let mut finder = Self::new(needle);
        if finder.probe.is_none() && needle.len() >= 2 {
            finder.probe = rarest_probe(needle);
            finder.probe_stream = probe_stream(needle, finder.probe);
        }
        finder
    }

    /// Cache the probe a fixed-prefix scan walks: the last UTF-8 lead byte,
    /// which is rare in any text, or else the rarest byte.
    #[must_use]
    pub(super) fn new_fixed_prefix(needle: &'static [u8]) -> Self {
        let mut finder = Self::new_count_prefix(needle);
        if let Some(offset) = needle.iter().rposition(|byte| *byte >= 0xc0) {
            finder.probe = Some((needle[offset], offset));
            finder.probe_stream = probe_stream(needle, finder.probe);
        }
        finder
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// The probe byte, its offset in the needle, and a vector scanner for it,
    /// when the needle is short and has a probe.
    #[inline(always)]
    pub(super) fn probe_stream(&self) -> Option<(&FixedByteSetScanner<1>, usize)> {
        Some((self.probe_stream.as_ref()?, self.probe?.1))
    }

    /// Find the needle at or after byte offset `from`.
    #[inline]
    #[must_use]
    pub fn find(&self, bytes: &[u8], from: usize) -> Option<usize> {
        if from > bytes.len() {
            return None;
        }
        let haystack = &bytes[from..];
        if let Some(byte) = self.single {
            return crate::helpers::simd::memchr(byte, haystack).map(|index| index + from);
        }
        if haystack.len() < 64 {
            if let Some((probe, offset)) = self.probe.or(self.short_probe) {
                return self
                    .find_short(haystack, probe, offset)
                    .map(|index| index + from);
            }
        } else if let Some((probe, offset)) = self.probe {
            // The first probe hit is often the needle, and verifying it costs
            // less than starting the finder. A miss resumes after the hit, so
            // no byte is scanned twice.
            let start = crate::helpers::simd::memchr(probe, haystack.get(offset..)?)?;
            if self.matches_at(haystack, start) {
                return Some(start + from);
            }
            let rest = &haystack[start + 1..];
            let found = if rest.len() < 64 {
                self.find_short(rest, probe, offset)
            } else {
                self.find_long(rest)
            };
            return found.map(|index| index + start + 1 + from);
        }
        self.find_long(haystack).map(|index| index + from)
    }

    /// The finder's search of `haystack`, through the pair filter when the
    /// haystack is long enough to repay it.
    #[inline(never)]
    fn find_long(&self, haystack: &[u8]) -> Option<usize> {
        match &self.pair {
            Some(pair) if haystack.len() >= PAIRED_MIN_LEN => self.find_paired(haystack, pair),
            _ => self.finder.find(haystack),
        }
    }

    /// Scan a long haystack with the vector pair filter and verify each
    /// candidate. The substring finder starts cheaper, so it takes a short
    /// lead, where nearby matches end most searches. Once failed candidates
    /// come denser than one per 256 bytes, the finder takes the rest, which
    /// keeps the scan linear.
    #[inline]
    fn find_paired(&self, haystack: &[u8], pair: &ProbeScanner) -> Option<usize> {
        const FREE_MISSES: usize = 8;
        const LEAD: usize = 256;
        let lead_end = (LEAD + self.finder.needle().len() - 1).min(haystack.len());
        if let Some(start) = self.finder.find(&haystack[..lead_end]) {
            return Some(start);
        }
        let mut from = LEAD;
        let mut misses = 0usize;
        loop {
            let start = pair.find(haystack, from)?;
            if self.matches_at(haystack, start) {
                return Some(start);
            }
            misses += 1;
            from = start + 1;
            if misses > FREE_MISSES && misses * 256 > from {
                return self
                    .finder
                    .find(&haystack[from..])
                    .map(|index| from + index);
            }
        }
    }

    /// Whether the needle occurs at or after byte offset `from`.
    ///
    /// An absence test scans the whole haystack, and `memchr` on the rare
    /// probe byte scans faster than the substring finder does. The finder
    /// starts at the first probe hit, because no earlier start can match.
    #[inline]
    #[must_use]
    pub fn contains(&self, bytes: &[u8], from: usize) -> bool {
        let Some(haystack) = bytes.get(from..) else {
            return false;
        };
        if let Some(byte) = self.single {
            return crate::helpers::simd::memchr(byte, haystack).is_some();
        }
        if haystack.len() < 64 {
            return match self.probe.or(self.short_probe) {
                Some((probe, offset)) => self.find_short(haystack, probe, offset).is_some(),
                None => self.finder.find(haystack).is_some(),
            };
        }
        let Some((probe, offset)) = self.probe else {
            return self.finder.find(haystack).is_some();
        };
        let Some(first) = haystack
            .get(offset..)
            .and_then(|tail| crate::helpers::simd::memchr(probe, tail))
        else {
            return false;
        };
        // The first probe hit is often the needle itself, and a direct compare
        // there is cheaper than starting the finder.
        self.matches_at(haystack, first) || self.contains_after(&haystack[first + 1..])
    }

    /// Whether the needle occurs in `rest`. Kept out of line so that
    /// [`contains`](Self::contains) stays small enough to inline.
    #[inline(never)]
    fn contains_after(&self, rest: &[u8]) -> bool {
        match (&self.pair, self.probe) {
            (_, Some((probe, offset))) if rest.len() < 64 => {
                self.find_short(rest, probe, offset).is_some()
            }
            (Some(pair), _) if rest.len() >= PAIRED_MIN_LEN => {
                self.find_paired(rest, pair).is_some()
            }
            _ => self.finder.find(rest).is_some(),
        }
    }

    /// Below 64 bytes the substring finder hashes every window. One `memchr`
    /// on the rare probe byte plus a compare per hit is cheaper, until the
    /// hits turn out dense.
    #[inline]
    fn find_short(&self, haystack: &[u8], probe: u8, offset: usize) -> Option<usize> {
        let mut probe_from = offset;
        let mut misses = 0;
        while let Some(relative) = crate::helpers::simd::memchr(probe, haystack.get(probe_from..)?)
        {
            let start = probe_from + relative - offset;
            if self.matches_at(haystack, start) {
                return Some(start);
            }
            misses += 1;
            if misses == 4 {
                return self
                    .finder
                    .find(&haystack[start + 1..])
                    .map(|index| start + 1 + index);
            }
            probe_from = start + offset + 1;
        }
        None
    }

    /// Count non-overlapping occurrences of a non-empty needle.
    #[inline]
    #[must_use]
    pub fn count(&self, bytes: &[u8], needle_len: usize) -> usize {
        debug_assert!(needle_len > 0);
        if let Some(byte) = self.single {
            return memchr::memchr_iter(byte, bytes).count();
        }
        let mut count = 0;
        let mut from = 0;
        while let Some(start) = self.finder.find(&bytes[from..]) {
            count += 1;
            from += start + needle_len;
        }
        count
    }

    /// Count an exact whole-literal matcher whose candidates are the starts
    /// where every fixed-offset byte of `probes` matches the needle.
    ///
    /// Once failed verifications have compared more bytes than the scan has
    /// passed, the probes no longer filter, and the substring finder counts
    /// the rest. This keeps the count linear in the haystack length.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn count_with_probe_scanner(
        &self,
        bytes: &[u8],
        needle_len: usize,
        probes: &ProbeScanner,
    ) -> usize {
        const SLACK: usize = 1_024;
        let mut count = 0;
        let mut from = 0;
        let mut compared = 0usize;
        while let Some(start) = probes.find(bytes, from) {
            if bytes[start..].starts_with(self.needle) {
                count += 1;
                from = start + needle_len;
            } else {
                from = start + 1;
                compared += needle_len;
                if compared > from + SLACK {
                    return count + self.count(&bytes[from..], needle_len);
                }
            }
        }
        count
    }

    /// Count with a caller-selected probe and dense-candidate fallback.
    #[doc(hidden)]
    #[inline]
    #[must_use]
    pub fn count_with_byte_probe(
        &self,
        bytes: &[u8],
        needle_len: usize,
        probe: u8,
        probe_offset: usize,
    ) -> usize {
        // Five probe hits in the first 512 bytes mark the probe as dense.
        // Deciding during the walk avoids a separate sampling pass.
        let sample_end = 512 + probe_offset;
        let mut state = super::super::count_kernel::ForwardCount::new();
        let mut candidates = 0;
        let mut previous = None;
        while let Some(found) = state
            .from()
            .checked_add(probe_offset)
            .and_then(|from| crate::helpers::simd::memchr(probe, bytes.get(from..)?))
            .map(|relative| state.from() + probe_offset + relative)
        {
            if (candidates == 5 && found < sample_end)
                || (candidates == 16 && previous.is_some_and(|previous| found - previous <= 8))
            {
                return state.finish() + self.count(&bytes[found - probe_offset..], needle_len);
            }
            candidates += 1;
            previous = Some(found);
            let start = found - probe_offset;
            if self.matches_at(bytes, start) {
                state.accept_nonempty(start, start + needle_len);
            } else {
                state.reject_byte(start);
            }
        }
        state.finish()
    }

    /// Whether the needle occurs at `start`. The final byte rejects most probe
    /// hits before the full comparison.
    #[inline]
    pub(super) fn matches_at(&self, bytes: &[u8], start: usize) -> bool {
        let Some(window) = bytes.get(start..start + self.needle.len()) else {
            return false;
        };
        window.last() == self.needle.last() && short_equal(window, self.needle)
    }

    /// Find an explicit structural candidate with an adaptively gated probe.
    #[doc(hidden)]
    #[expect(
        clippy::inline_always,
        reason = "a verified first hit must not pay for a call frame"
    )]
    #[inline(always)]
    #[must_use]
    pub fn find_with_probe(&self, bytes: &[u8], from: usize) -> Option<usize> {
        let Some((probe, offset)) = self.probe else {
            return self.find(bytes, from);
        };
        self.find_with_byte_probe(bytes, from, probe, offset)
    }

    /// Find with a caller-selected probe, falling back when candidates are dense.
    #[doc(hidden)]
    #[expect(
        clippy::inline_always,
        reason = "a verified first hit must not pay for a call frame"
    )]
    #[inline(always)]
    #[must_use]
    pub fn find_with_byte_probe(
        &self,
        bytes: &[u8],
        from: usize,
        probe: u8,
        offset: usize,
    ) -> Option<usize> {
        bytes.get(from..)?;
        // The first hit is often the needle, so it is verified inline and
        // only a miss pays for the out-of-line walk.
        let start_from = from.checked_add(offset)?;
        let found = start_from + crate::helpers::simd::memchr(probe, bytes.get(start_from..)?)?;
        let start = found - offset;
        if self.matches_at(bytes, start) {
            return Some(start);
        }
        self.find_with_byte_probe_after(bytes, start_from, found, probe, offset)
    }

    /// The rest of [`find_with_byte_probe`](Self::find_with_byte_probe) after
    /// its first probe hit at `first` failed to verify.
    #[inline(never)]
    fn find_with_byte_probe_after(
        &self,
        bytes: &[u8],
        start_from: usize,
        first: usize,
        probe: u8,
        offset: usize,
    ) -> Option<usize> {
        // A failed candidate costs about as much as the substring finder
        // spends on 200 bytes. So two failed candidates in the first 256
        // bytes or within 32 bytes of each other, or three in the first 768,
        // mark the probe as dense. Deciding during the walk avoids a separate
        // sampling pass. With fewer than 64 bytes left, the finder cannot repay
        // its setup cost, so only a run of 16 close candidates bails there.
        let close = self.needle.len().max(32);
        let mut probe_from = first + 1;
        let mut candidates = 1;
        let mut previous = Some(first);
        loop {
            let found = probe_from + crate::helpers::simd::memchr(probe, bytes.get(probe_from..)?)?;
            candidates += 1;
            let long_rest = bytes.len() - found >= 64;
            if (long_rest
                && ((candidates == 2
                    && (found - start_from < 256
                        || previous.is_some_and(|previous| found - previous < close)))
                    || (candidates == 3 && found - start_from < 768)))
                || (candidates == 16 && previous.is_some_and(|previous| found - previous <= 8))
            {
                return self.find(bytes, found - offset);
            }
            previous = Some(found);
            let start = found - offset;
            if self.matches_at(bytes, start) {
                return Some(start);
            }
            probe_from = found + 1;
        }
    }
}

/// The needle's rarest byte by the static frequency table, and its offset.
fn rarest_probe(needle: &[u8]) -> Option<(u8, usize)> {
    needle
        .iter()
        .copied()
        .enumerate()
        .min_by_key(|(_, byte)| substring_probe_frequency(*byte))
        .map(|(offset, byte)| (byte, offset))
}

fn sampled_probe(needle: &[u8], sample: &[u8]) -> Option<(u8, usize, usize)> {
    let mut frequencies = [0u16; 256];
    for &byte in sample {
        frequencies[byte as usize] += 1;
    }

    let mut seen = [false; 256];
    let mut best = None;
    for (offset, &byte) in needle.iter().enumerate() {
        if mem::replace(&mut seen[byte as usize], true) {
            continue;
        }
        let candidates = usize::from(frequencies[byte as usize].min(5));
        let key = (candidates, substring_probe_frequency(byte), offset);
        if best.is_none_or(|(_, best_offset, best_candidates)| {
            key < (
                best_candidates,
                substring_probe_frequency(needle[best_offset]),
                best_offset,
            )
        }) {
            best = Some((byte, offset, candidates));
        }
    }
    best
}

/// The offset of the rarest byte of a non-empty `needle`, the first on ties.
#[doc(hidden)]
#[must_use]
pub const fn substring_probe_offset(needle: &[u8]) -> usize {
    let mut best = 0;
    let mut best_frequency = u16::MAX;
    let mut at = 0;
    while at < needle.len() {
        let frequency = substring_probe_frequency(needle[at]);
        if frequency < best_frequency {
            best = at;
            best_frequency = frequency;
        }
        at += 1;
    }
    best
}

/// The shortest haystack the pair filter searches. Below it the substring
/// finder's lower setup cost wins.
const PAIRED_MIN_LEN: usize = 1_024;

/// The longest fixed prefix whose dense candidates stream from its probe
/// byte. Up to here a candidate compares in two word loads, so streaming
/// costs a constant per haystack byte.
const PREFIX_STREAM_MAX_LEN: usize = 16;

/// A vector scanner for `probe` when `needle` is short enough to stream.
fn probe_stream(needle: &[u8], probe: Option<(u8, usize)>) -> Option<FixedByteSetScanner<1>> {
    let (probe, _) = probe?;
    (needle.len() <= PREFIX_STREAM_MAX_LEN).then(|| FixedByteSetScanner::new([probe]))
}

/// Probe pairs for two or three literals: each literal's two rarest bytes below
/// the shortest literal's length, so every match start is a candidate. Four
/// pairs cost as much per byte as a packed nibble search, which has the lower
/// setup cost.
pub(super) fn pair_set_scanner(literals: &[&[u8]]) -> Option<PairSetScanner> {
    let min_len = literals.iter().map(|literal| literal.len()).min()?;
    pair_set_scanner_within(literals, min_len)
}

/// [`pair_set_scanner`] with probes anywhere in each literal. The second
/// probe of a literal sits at least two bytes from its rarest byte when the
/// literal allows: adjacent bytes recur together, so a text that repeats one
/// word of a literal passes a pair of its neighbouring letters at every
/// start. The scanner skips the starts within the longest literal of the end
/// of the haystack, so the caller must test those itself.
pub(super) fn pair_set_scanner_whole(literals: &[&[u8]]) -> Option<PairSetScanner> {
    pair_set_scanner_within(literals, usize::MAX)
}

/// A pair set scanner whose probes come from the first `reach` bytes of each
/// literal, spread apart when `reach` covers every literal.
fn pair_set_scanner_within(literals: &[&[u8]], reach: usize) -> Option<PairSetScanner> {
    let min_len = literals.iter().map(|literal| literal.len()).min()?;
    let spread = reach == usize::MAX;
    // Spread pairs reject repeated words that defeat a packed search's
    // leading fingerprint, which pays for a fourth and fifth pair.
    let max_literals = if spread { 5 } else { 3 };
    if min_len < 2 || literals.len() > max_literals || !PairSetScanner::vectorized() {
        return None;
    }
    let mut pairs = [[(0, 0); 2]; 5];
    for (pair, literal) in pairs.iter_mut().zip(literals) {
        let probes = &literal[..literal.len().min(reach)];
        let rarest = |skip: &dyn Fn(usize) -> bool| {
            probes
                .iter()
                .enumerate()
                .filter(|&(offset, _)| !skip(offset))
                .min_by_key(|&(offset, &byte)| (substring_probe_frequency(byte), offset))
                .map(|(offset, _)| offset)
        };
        let first = rarest(&|_| false)?;
        let second = spread
            .then(|| rarest(&|offset| offset.abs_diff(first) < 2))
            .flatten()
            .or_else(|| rarest(&|offset| offset == first))?;
        *pair = [(first, literal[first]), (second, literal[second])];
    }
    PairSetScanner::new(&pairs[..literals.len()])
}

/// A vector filter on the two rarest needle bytes, confirmed by the third
/// rarest, or `None` where the filter would run scalar.
pub(super) fn pair_scanner(needle: &[u8]) -> Option<ProbeScanner> {
    if needle.len() < 2 || !ProbeScanner::vectorized() {
        return None;
    }
    let mut ranked = [(u16::MAX, 0usize); 3];
    for (offset, &byte) in needle.iter().enumerate() {
        let key = (substring_probe_frequency(byte), offset);
        if key < ranked[2] {
            ranked[2] = key;
            ranked.sort_unstable();
        }
    }
    let probe = |rank: usize| {
        let offset = ranked[rank].1;
        (offset, needle[offset])
    };
    Some(if needle.len() == 2 {
        ProbeScanner::new(&[probe(0), probe(1)])
    } else {
        ProbeScanner::new(&[probe(0), probe(1), probe(2)])
    })
}

/// Find the first occurrence of `needle` without building a searcher.
///
/// `memmem::find` builds a full searcher, or a rolling hash on short inputs,
/// on every call, which costs more than the scan on a record of a few dozen
/// bytes. This probes the rarest needle byte instead and falls back to
/// `memmem` once the probe turns out dense.
#[inline]
#[must_use]
pub(crate) fn find_literal(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    const DENSE_MISSES: usize = 8;
    let [first, rest @ ..] = needle else {
        return Some(0);
    };
    if rest.is_empty() {
        return crate::helpers::simd::memchr(*first, haystack);
    }
    let last_start = haystack.len().checked_sub(needle.len())?;
    let offset = substring_probe_offset(needle);
    let probe = needle[offset];
    let mut probe_from = offset;
    let probe_end = last_start + offset + 1;
    let mut misses = 0;
    while let Some(relative) = crate::helpers::simd::memchr(probe, &haystack[probe_from..probe_end])
    {
        let start = probe_from + relative - offset;
        if haystack[start..].starts_with(needle) {
            return Some(start);
        }
        misses += 1;
        if misses == DENSE_MISSES {
            return memchr::memmem::find(&haystack[start + 1..], needle)
                .map(|relative| start + 1 + relative);
        }
        probe_from = start + offset + 1;
    }
    None
}

/// [`probe_frequency`] for every byte, so that a runtime ranking of a
/// needle costs one load per byte rather than a chain of compares.
const PROBE_FREQUENCY: [u16; 256] = {
    let mut table = [0u16; 256];
    let mut byte = 0;
    while byte < table.len() {
        table[byte] = probe_frequency(byte as u8);
        byte += 1;
    }
    table
};

#[inline]
pub(super) const fn substring_probe_frequency(byte: u8) -> u16 {
    PROBE_FREQUENCY[byte as usize]
}

const fn probe_frequency(byte: u8) -> u16 {
    if byte.is_ascii_uppercase() {
        return 20;
    }
    match byte {
        b'a' | b'b' | b'0' | b'1' | b'_' | b'-' | b' ' => 2_000,
        b'e' | b't' | b'o' | b'i' | b'n' | b's' | b'h' | b'r' => 1_000,
        b'c' | b'u' | b'm' | b'w' | b'd' | b'l' | b'\n' => 500,
        b'f' | b'g' | b'y' | b'p' | b'.' | b',' | b':' | b'/' | b'(' | b')' => 200,
        b'v' | b'k' | b'x' | b'=' | b';' | b'"' | b'\'' => 100,
        b'j' | b'q' | b'z' => 10,
        b'2'..=b'9' => 100,
        // Every character of an alphabetic or CJK script shares a few lead
        // bytes, while its continuation bytes spread over 64 values.
        0xc2..=0xdf | 0xe3..=0xed => 200,
        _ => 20,
    }
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Equal-length slice equality. Up to 16 bytes it compares bytes or two
/// overlapping words, which is cheaper than the library comparison call.
#[inline(always)]
pub(super) fn short_equal(a: &[u8], b: &[u8]) -> bool {
    debug_assert_eq!(a.len(), b.len());
    let len = a.len();
    if (8..=16).contains(&len) {
        let word =
            |s: &[u8], at: usize| u64::from_ne_bytes(s[at..at + 8].try_into().unwrap_or_default());
        return word(a, 0) == word(b, 0) && word(a, len - 8) == word(b, len - 8);
    }
    if (4..8).contains(&len) {
        let word =
            |s: &[u8], at: usize| u32::from_ne_bytes(s[at..at + 4].try_into().unwrap_or_default());
        return word(a, 0) == word(b, 0) && word(a, len - 4) == word(b, len - 4);
    }
    if len < 4 {
        return len == 0 || (a[0] == b[0] && a[len / 2] == b[len / 2] && a[len - 1] == b[len - 1]);
    }
    a == b
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Whether `bytes` starts with `needle`, through [`short_equal`].
#[inline(always)]
pub(super) fn starts_with_short(bytes: &[u8], needle: &[u8]) -> bool {
    bytes
        .get(..needle.len())
        .is_some_and(|head| short_equal(head, needle))
}

/// A literal prepared for [`folded_equal`]: the literal with bit 5 set at
/// each ASCII letter, followed by a mask that holds 0x20 at each ASCII letter
/// and zero elsewhere.
pub(super) fn folded_key(literal: &[u8]) -> Box<[u8]> {
    let mask = |byte: u8| if byte.is_ascii_alphabetic() { 0x20 } else { 0 };
    literal
        .iter()
        .map(|&byte| byte | mask(byte))
        .chain(literal.iter().map(|&byte| mask(byte)))
        .collect()
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Whether `window` equals the literal of `key` (see [`folded_key`]) under
/// ASCII case folding, the same test as `eq_ignore_ascii_case`.
///
/// A window byte matches a letter exactly when OR-ing 0x20 into it gives the
/// lowercase letter, and matches any other byte only when equal. So one OR and
/// one compare decide a whole word.
#[inline(always)]
pub(super) fn folded_equal(window: &[u8], key: &[u8]) -> bool {
    let len = key.len() / 2;
    if window.len() != len {
        return false;
    }
    let (folded, mask) = key.split_at(len);
    if len >= 8 {
        let mut at = 0;
        while at + 8 < len {
            if !folded_word_fits(window, folded, mask, at) {
                return false;
            }
            at += 8;
        }
        // The last word overlaps the one before it rather than leave a tail.
        return folded_word_fits(window, folded, mask, len - 8);
    }
    if len >= 4 {
        let half = |bytes: &[u8], at: usize| {
            u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
        };
        let last = len - 4;
        return half(window, 0) | half(mask, 0) == half(folded, 0)
            && half(window, last) | half(mask, last) == half(folded, last);
    }
    let mut at = 0;
    while at < len {
        if window[at] | mask[at] != folded[at] {
            return false;
        }
        at += 1;
    }
    true
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Whether the eight window bytes at `at` match `folded` under `mask`; see
/// [`folded_equal`].
#[inline(always)]
fn folded_word_fits(window: &[u8], folded: &[u8], mask: &[u8], at: usize) -> bool {
    let word = |bytes: &[u8]| u64::from_le_bytes(*bytes[at..].first_chunk().expect("in bounds"));
    word(window) | word(mask) == word(folded)
}

/// Byte-slice comparisons through [`short_equal`], for needles whose length
/// is only known at run time.
pub(super) trait ShortCompare {
    /// Same as `starts_with`.
    fn starts_with_short(&self, needle: &[u8]) -> bool;
    /// Whether the bytes `start..end` exist and equal `needle`.
    fn equal_at(&self, start: usize, end: usize, needle: &[u8]) -> bool;
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
impl ShortCompare for [u8] {
    #[inline(always)]
    fn starts_with_short(&self, needle: &[u8]) -> bool {
        starts_with_short(self, needle)
    }

    #[inline(always)]
    fn equal_at(&self, start: usize, end: usize, needle: &[u8]) -> bool {
        self.get(start..end)
            .is_some_and(|span| span.len() == needle.len() && short_equal(span, needle))
    }
}

#[cfg(test)]
mod tests {
    use super::{Substring, SubstringRev, sampled_probe};
    use crate::helpers::simd::ProbeScanner;

    #[test]
    fn long_haystacks_agree_with_memmem() {
        let needles: [&[u8]; 4] = [b"ab", b"needle", b") : ", b"/providers/x?api-version"];
        for needle in needles {
            let s = Substring::new(needle);
            let finder = memchr::memmem::Finder::new(needle);
            // Fillers give no candidates, sparse candidates, and a candidate at every byte.
            for filler in [&b"."[..], &needle[..1], &needle[..needle.len() - 1]] {
                for position in [0, 1, 63, 64, 200, 255, 258, 511, 900, 2_499] {
                    let mut haystack = filler.repeat(3_000 / filler.len());
                    haystack.truncate(3_000);
                    if position + needle.len() <= haystack.len() && position % 3 == 0 {
                        haystack[position..position + needle.len()].copy_from_slice(needle);
                    }
                    for from in [0, 1, position, position + 1, 700, 1_990, 2_300] {
                        let expected = haystack
                            .get(from..)
                            .and_then(|rest| finder.find(rest))
                            .map(|at| from + at);
                        assert_eq!(
                            s.find(&haystack, from),
                            expected,
                            "{needle:?} {position} {from}"
                        );
                        assert_eq!(s.contains(&haystack, from), expected.is_some());
                    }
                }
            }
        }
    }

    #[test]
    fn substring_find_offsets() {
        // bytes: x x b c b c  -> "bc" at 2 and 4.
        let s = Substring::new(b"bc");
        assert_eq!(s.find(b"xxbcbc", 0), Some(2));
        // Starting past the first hit returns the next absolute offset.
        assert_eq!(s.find(b"xxbcbc", 3), Some(4));
        assert_eq!(s.find(b"xxbcbc", 4), Some(4));
        // No occurrence.
        assert_eq!(s.find(b"zzzz", 0), None);
        // `from` past the end returns `None` (not a panic).
        assert_eq!(s.find(b"ab", 5), None);
    }

    #[test]
    fn reverse_substring_stays_within_its_window() {
        let s = SubstringRev::new(b"bc");
        assert_eq!(s.rfind(b"xbcbcx", 0, 6), Some(3));
        // An occurrence that crosses `before` is excluded.
        assert_eq!(s.rfind(b"xbcbcx", 0, 4), Some(1));
        // An occurrence that starts before `floor` is excluded.
        assert_eq!(s.rfind(b"xbcbcx", 2, 4), None);
        assert_eq!(s.rfind(b"xbc", 0, 9), None);
    }

    #[test]
    fn reverse_substring_falls_back_for_dense_probe_hits() {
        // ':' is the probe byte, and every other byte is one.
        let s = SubstringRev::new(b"a:b");
        let mut hay = b"x:".repeat(40);
        hay.splice(10..10, *b"a:b");
        hay.extend_from_slice(&b"x:".repeat(40));
        assert_eq!(s.rfind(&hay, 0, hay.len()), Some(10));
        assert_eq!(s.rfind(&hay, 0, 12), None);
        assert_eq!(s.rfind(&hay, 11, hay.len()), None);
        hay.extend_from_slice(b"a:b");
        assert_eq!(s.rfind(&hay, 0, hay.len()), Some(hay.len() - 3));
        assert_eq!(s.rfind(&hay, 0, hay.len() - 1), Some(10));
    }

    #[test]
    fn reverse_substring_switches_to_a_byte_that_is_rare_in_the_text() {
        // 'z' is the static probe, but here it is dense and 'F' is rare.
        let s = SubstringRev::new(b"File Size");
        let mut hay = b"File Size".to_vec();
        hay.extend_from_slice(&b"Size".repeat(200));
        assert_eq!(s.rfind(&hay, 0, hay.len()), Some(0));
        assert_eq!(s.rfind(&hay, 1, hay.len()), None);
        hay.extend_from_slice(b"File Size");
        hay.extend_from_slice(&b"Size".repeat(200));
        assert_eq!(s.rfind(&hay, 0, hay.len()), Some(809));
        assert_eq!(s.rfind(&hay, 0, 817), Some(0));
    }

    #[test]
    fn substring_find_empty_needle_at_end() {
        // Empty needle matches at every position including the end; the only
        // input distinguishing `> len` from `>= len`.
        let s = Substring::new(b"");
        assert_eq!(s.find(b"ab", 2), Some(2));
        assert_eq!(s.find(b"ab", 0), Some(0));
    }

    #[test]
    fn explicit_probe_find_falls_back_for_dense_candidates() {
        let substring = Substring::new(b"G_");
        assert_eq!(
            substring.find_with_byte_probe(b"_x_x_x_x_x G_VALID", 0, b'_', 1),
            Some(11)
        );
        assert_eq!(
            substring.find_with_byte_probe(b"aaaaaaaa G_VALID", 0, b'_', 1),
            Some(9)
        );
    }

    #[test]
    fn explicit_probe_find_agrees_with_the_finder_at_every_density() {
        let substring = Substring::new(b"G_VALID");
        for gap in [1, 7, 31, 33, 200, 300, 700] {
            for len in [10, 63, 64, 65, 71, 300, 1000] {
                let mut base = vec![b'a'; len];
                for at in (0..len).step_by(gap) {
                    base[at] = b'_';
                }
                for needle_at in [None, Some(0), Some(len / 2), Some(len.saturating_sub(7))] {
                    let mut hay = base.clone();
                    if let Some(at) = needle_at.filter(|at| at + 7 <= len) {
                        hay[at..at + 7].copy_from_slice(b"G_VALID");
                    }
                    for from in [0, 1, len / 3, len] {
                        assert_eq!(
                            substring.find_with_byte_probe(&hay, from, b'_', 1),
                            substring.find(&hay, from),
                            "gap={gap} len={len} needle_at={needle_at:?} from={from}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn substring_count_is_non_overlapping() {
        assert_eq!(Substring::new(b"aa").count(b"aaaaa", 2), 2);
        assert_eq!(Substring::new(b"a").count(b"banana", 1), 3);
        assert_eq!(Substring::new(b"xyz").count(b"abc", 3), 0);
    }

    fn probed_count(literal: &'static [u8], probes: &[(usize, u8)], haystack: &[u8]) -> usize {
        Substring::new(literal).count_with_probe_scanner(
            haystack,
            literal.len(),
            &ProbeScanner::new(probes),
        )
    }

    #[test]
    fn substring_probe_scanner_count_verifies_and_falls_back() {
        let literal = b"DEVICE_DT_INST_DEFINE";
        let probes = [(4, b'C'), (8, b'T'), (20, b'E')];
        let sparse = [b"xxxx".as_slice(), literal, b"xxxx", literal].concat();
        assert_eq!(probed_count(literal, &probes, &sparse), 2);
        let dense = [b"x".repeat(2_048), literal.to_vec(), literal.to_vec()].concat();
        assert_eq!(probed_count(literal, &probes, &dense), 2);
        assert_eq!(probed_count(literal, &probes, &literal[..20]), 0);

        // Every start passes the probes, so the scan hands off to the finder.
        let literal = b"aaaaaaaaaaaaaaaaaaab";
        let probes = [(0, b'a'), (1, b'a'), (2, b'a')];
        let passing = [
            b"a".repeat(4_096),
            literal.to_vec(),
            b"a".repeat(64),
            literal.to_vec(),
        ]
        .concat();
        assert_eq!(probed_count(literal, &probes, &passing), 2);

        let russian = "Шерлок Холмс".as_bytes();
        let probes = [(0, russian[0]), (1, russian[1]), (22, russian[22])];
        let mut utf8_lead_dense = vec![0xd0; 4_096];
        utf8_lead_dense.extend_from_slice(russian);
        utf8_lead_dense.push(0xff);
        utf8_lead_dense.extend_from_slice(russian);
        assert_eq!(probed_count(russian, &probes, &utf8_lead_dense), 2);
    }

    #[test]
    fn sampled_probe_uses_bounded_histogram_counts_and_stable_ties() {
        const ASCII: &[u8] = b"ABCDEFGHIJKLMNOPQRST";
        assert_eq!(sampled_probe(ASCII, b""), Some((b'A', 0, 0)));
        assert_eq!(sampled_probe(ASCII, &ASCII.repeat(32)), Some((b'A', 0, 5)));

        const BYTES: &[u8] = &[
            0x80, 0x81, 0x82, 0x83, 0x84, 0x85, 0x86, 0x87, 0x88, 0x89, 0x8a, 0x8b, 0x8c, 0x8d,
            0x8e, 0x8f, 0x90, 0x91, 0x92, 0x93, 0x94, 0x95, 0x96, 0x97, 0x98, 0x99, 0x9a, 0x9b,
            0x9c, 0x9d, 0x9e, 0x9f,
        ];
        assert_eq!(sampled_probe(BYTES, &[0x80; 512]), Some((0x81, 1, 0)));
        assert_eq!(sampled_probe(BYTES, &BYTES.repeat(32)), Some((0x80, 0, 5)));
    }
}
