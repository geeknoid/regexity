//! Existence gate for a set of required literals: [`RequiredLiterals`].

use alloc::boxed::Box;
use alloc::vec::Vec;

use super::literal_set::{cheaper_fingerprint_len, literal_probe_frequency};
use super::substring::{pair_set_scanner_whole, starts_with_short};
use crate::helpers::simd::PairSetScanner;
use crate::helpers::{ByteClass, RangeScanner};
use core::iter;
use core::mem;

/// Answers whether any of several literals occurs at or after a position.
///
/// Each literal is anchored on its rarest byte, so a byte scan stops only
/// where one of those bytes occurs, and the literal is verified around it.
/// When the anchors keep failing in one call, the rest of the haystack is
/// searched with a packed multi-literal searcher instead, which checks whole
/// literal fingerprints per block.
#[doc(hidden)]
#[derive(Debug)]
pub struct RequiredLiterals {
    scanner: AnchorScanner,
    anchors: Box<[Anchor]>,
    neighbors: Option<NeighborFilter>,
    min_offset: usize,
    max_offset: usize,
    packed: Option<aho_corasick::packed::Searcher>,
    windowed: Option<Windowed>,
    pairs: Option<PairAnchors>,
    /// The pair scan over the latest other pair of each literal, tried when
    /// the rarest pairs keep failing, which happens where text repeats part
    /// of a literal but not the rest.
    late_pairs: Option<PairAnchors>,
    whole_pairs: Option<PairSetScanner>,
    confirmation: Option<Box<ConfirmationAnchors>>,
}

#[derive(Debug)]
struct ConfirmationAnchors {
    first: ByteClass,
    second: ByteClass,
    by_first: [u32; 256],
}

impl ConfirmationAnchors {
    fn matches(&self, anchors: &[Anchor], bytes: &[u8], start: usize) -> bool {
        let tail = &bytes[start..];
        let mut choices = self.by_first[usize::from(tail[0])];
        while choices != 0 {
            let index = choices.trailing_zeros() as usize;
            choices &= choices - 1;
            let literal = &anchors[index].literal;
            if tail.len() >= literal.len() && tail.iter().zip(&**literal).all(|(a, b)| a == b) {
                return true;
            }
        }
        false
    }
}

/// A scan for one adjacent byte pair of every literal. Dense false anchors
/// switch to it, because a second byte rejects most of them inside the vector
/// loop, where each one costs the anchor loop a verification.
#[derive(Debug)]
struct PairAnchors {
    first: ByteClass,
    second: ByteClass,
    /// For each anchor's literal, its pair's two bytes and the offset of the
    /// first one.
    pairs: Box<[(u8, u8, usize)]>,
    max_offset: usize,
}

impl PairAnchors {
    /// The pair scan over the adjacent pair of each literal at the offset
    /// `choose` picks, or `None` when a literal is a single byte or `choose`
    /// declines it, or when `compared` and a side of the pairs holds more
    /// than [`PAIR_SET_BYTES`] distinct bytes, which the pair scan then
    /// classifies at more cost per byte than the packed searcher.
    fn new(
        anchors: &[Anchor],
        compared: bool,
        choose: impl Fn(&[u8]) -> Option<usize>,
    ) -> Option<Self> {
        let pairs = anchors
            .iter()
            .map(|anchor| {
                let literal = &*anchor.literal;
                if literal.len() < 2 {
                    return None;
                }
                let offset = choose(literal)?;
                Some((literal[offset], literal[offset + 1], offset))
            })
            .collect::<Option<Box<[_]>>>()?;
        let distinct = |side: fn(&(u8, u8, usize)) -> u8| {
            let mut seen = [false; 256];
            pairs
                .iter()
                .filter(|pair| !mem::replace(&mut seen[usize::from(side(pair))], true))
                .count()
        };
        if compared
            && (distinct(|pair| pair.0) > PAIR_SET_BYTES
                || distinct(|pair| pair.1) > PAIR_SET_BYTES)
        {
            return None;
        }
        let scanner = |bytes: &mut dyn Iterator<Item = u8>| {
            let mut low = 0u128;
            let mut high = 0u128;
            for byte in bytes {
                if byte < 128 {
                    low |= 1u128 << byte;
                } else {
                    high |= 1u128 << (byte - 128);
                }
            }
            ByteClass::new(low, high)
        };
        Some(Self {
            first: scanner(&mut pairs.iter().map(|&(first, _, _)| first)),
            second: scanner(&mut pairs.iter().map(|&(_, second, _)| second)),
            max_offset: pairs
                .iter()
                .map(|&(_, _, offset)| offset)
                .max()
                .unwrap_or(0),
            pairs,
        })
    }
}

/// The most distinct bytes on one side of the pairs that the pair scan
/// compares one by one, below the packed searcher's cost per byte.
const PAIR_SET_BYTES: usize = 3;

#[expect(
    clippy::type_complexity,
    reason = "this private tuple bundles the dependent components of one generated plan or scanner"
)]
/// A cheaper packed search over one short window of each literal. Its false
/// candidates are verified, and once they come densely the search hands over
/// to the whole-fingerprint searcher.
#[derive(Debug)]
struct Windowed {
    searcher: aho_corasick::packed::Searcher,
    /// For each window, the literals holding it with the window's offset in
    /// them.
    groups: Box<[Box<[(usize, usize)]>]>,
    max_offset: usize,
}

/// False window candidates in one call before their density is judged.
const WINDOW_MISSES: usize = 2;

/// Mean distance in bytes between false window candidates below which their
/// verification costs more than the whole fingerprints.
const WINDOW_MISS_GAP: usize = 256;

impl Windowed {
    /// Whether a literal starts at or after `from`, searching windows from
    /// `at`. `Err` carries where the whole-fingerprint search must resume
    /// after false candidates came too densely.
    fn contains(
        &self,
        anchors: &[Anchor],
        bytes: &[u8],
        from: usize,
        at: usize,
    ) -> Result<bool, usize> {
        let start = at;
        let mut at = at;
        let mut misses = 0usize;
        while let Some(found) = self
            .searcher
            .find_in(bytes, aho_corasick::Span::from(at..bytes.len()))
        {
            let window = found.start();
            for &(literal, offset) in &*self.groups[found.pattern().as_usize()] {
                let literal = &*anchors[literal].literal;
                if let Some(start) = window.checked_sub(offset)
                    && start >= from
                    && bytes[start..].starts_with(literal)
                {
                    return Ok(true);
                }
            }
            at = window + 1;
            misses += 1;
            if misses >= WINDOW_MISSES && at - start < misses * WINDOW_MISS_GAP {
                // Every literal starting before this holds its window before
                // `at`, and those were all verified.
                return Err(at.saturating_sub(self.max_offset).max(from));
            }
        }
        Ok(false)
    }
}

/// Finds the next anchor byte. Up to three bytes go to `memchr`, whose
/// unrolled loops beat a general class scan.
#[derive(Debug)]
enum AnchorScanner {
    One(u8),
    Two(u8, u8),
    Three(u8, u8, u8),
    Class(RangeScanner),
}

impl AnchorScanner {
    fn new(bytes: &[u8]) -> Self {
        match *bytes {
            [a] => Self::One(a),
            [a, b] => Self::Two(a, b),
            [a, b, c] => Self::Three(a, b, c),
            _ => {
                let ranges: Vec<(u8, u8)> = bytes.iter().map(|&byte| (byte, byte)).collect();
                Self::Class(RangeScanner::new(&ranges, false))
            }
        }
    }
}

/// The bytes beside each anchor in its literal, on the side where they are
/// rarest. A candidate whose neighbor on that side is none of them starts no
/// literal, so one lookup rejects it before the anchors are verified.
#[derive(Debug)]
struct NeighborFilter {
    after: bool,
    bytes: [u64; 4],
}

impl NeighborFilter {
    /// The filter on the side whose neighbors are estimated to pass fewer
    /// candidates, or `None` when no side has a neighbor in every literal.
    fn new(anchors: &[Anchor]) -> Option<Self> {
        let side = |after: bool| {
            let mut bytes = [0u64; 4];
            for anchor in anchors {
                let at = if after {
                    anchor.offset + 1
                } else {
                    anchor.offset.checked_sub(1)?
                };
                let byte = *anchor.literal.get(at)?;
                bytes[usize::from(byte >> 6)] |= 1 << (byte & 63);
            }
            let filter = Self { after, bytes };
            let cost: u32 = (0..=255u8)
                .filter(|&byte| filter.holds(byte))
                .map(|byte| u32::from(literal_probe_frequency(byte)))
                .sum();
            Some((cost, filter))
        };
        [side(true), side(false)]
            .into_iter()
            .flatten()
            .min_by_key(|&(cost, _)| cost)
            .map(|(_, filter)| filter)
    }

    #[inline]
    fn holds(&self, byte: u8) -> bool {
        self.bytes[usize::from(byte >> 6)] >> (byte & 63) & 1 != 0
    }

    /// Whether the neighbor of `candidate` can belong to a literal anchored
    /// there.
    #[inline]
    fn admits(&self, bytes: &[u8], candidate: usize) -> bool {
        let at = if self.after {
            candidate + 1
        } else {
            candidate.wrapping_sub(1)
        };
        bytes.get(at).is_some_and(|&byte| self.holds(byte))
    }
}

#[derive(Debug)]
struct Anchor {
    byte: u8,
    offset: usize,
    literal: Box<[u8]>,
}

/// Failed anchor candidates in one call before switching to the packed search.
const DENSE_MISSES: usize = 4;

/// Failed single-byte anchors in one call before their density is judged
/// for the switch to the pair scan.
const PAIR_MISSES: usize = 3;

/// Mean distance in bytes between failed single-byte anchors below which a
/// pair scan, about twice the cost per byte of a byte scan, is cheaper than
/// their verification.
const PAIR_MISS_GAP: usize = 128;

/// Failed single-byte anchors that cost about as much as the pair scan's
/// setup. The switch waits until the rest of the haystack, at the density
/// seen so far, is expected to hold at least this many.
const PAIR_SETUP_MISSES: usize = 4;

/// Failed anchor candidates that cost about as much as the packed searcher's
/// setup. The switch waits until the rest of the haystack, at the density
/// seen so far, is expected to hold at least this many.
const PACKED_SETUP_MISSES: usize = 16;

/// Selection weight of a candidate anchor byte. UTF-8 continuation bytes are
/// shared by every non-ASCII character of a script, so they never anchor when
/// the literal has another byte.
fn anchor_weight(byte: u8) -> u16 {
    if byte & 0xC0 == 0x80 {
        u16::MAX
    } else {
        literal_probe_frequency(byte)
    }
}

/// Scan cost of one more distinct anchor byte, in the units of
/// [`literal_probe_frequency`]: each byte the scan compares costs about as
/// much as this many false candidates per ten thousand haystack bytes.
const ANCHOR_SCAN_COST: u32 = 25;

/// The estimated cost of scanning for `bytes`, in the units of
/// [`literal_probe_frequency`].
fn anchor_cost(bytes: impl Iterator<Item = u8>) -> u32 {
    let mut seen = [false; 256];
    bytes
        .filter(|&byte| !mem::replace(&mut seen[usize::from(byte)], true))
        .map(|byte| u32::from(anchor_weight(byte)) + ANCHOR_SCAN_COST)
        .sum()
}

/// A byte that every literal holds, when one scan for it is estimated to cost
/// less than the scan for each literal's own rarest byte.
fn cheaper_shared_anchor(literals: &[&[u8]], anchors: &[Anchor]) -> Option<u8> {
    let (first, rest) = literals.split_first()?;
    let current = anchor_cost(anchors.iter().map(|anchor| anchor.byte));
    first
        .iter()
        .copied()
        .filter(|&byte| anchor_weight(byte) != u16::MAX)
        .filter(|byte| rest.iter().all(|literal| literal.contains(byte)))
        .map(|byte| (anchor_cost(iter::once(byte)), byte))
        .filter(|&(cost, _)| cost < current)
        .min()
        .map(|(_, byte)| byte)
}

impl RequiredLiterals {
    /// Build the gate for non-empty `literals`.
    ///
    /// # Panics
    ///
    /// Panics if `literals` is empty or contains an empty literal.
    #[must_use]
    pub fn new(literals: &[&[u8]]) -> Self {
        Self::build(literals, true)
    }

    /// Keep contained literals whose surrounding context can differ.
    ///
    /// Use with [`Self::contains_where`].
    ///
    /// # Panics
    ///
    /// Panics if `literals` is empty or contains an empty literal.
    #[must_use]
    pub fn new_for_confirmation(literals: &[&[u8]]) -> Self {
        Self::build(literals, false)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one lowering or scanner keeps its mutually dependent grammar branches together"
    )]
    fn build(literals: &[&[u8]], prune: bool) -> Self {
        assert!(!literals.is_empty(), "required literal set is empty");
        assert!(
            literals.iter().all(|literal| !literal.is_empty()),
            "required literal is empty"
        );
        // A literal holding another one is implied by it, because the other
        // starts at or after it.
        let literals: Vec<&[u8]> = literals
            .iter()
            .enumerate()
            .filter(|&(index, literal)| {
                !prune
                    || !literals.iter().enumerate().any(|(other_index, other)| {
                        other_index != index
                            && (other.len() < literal.len()
                                || (other.len() == literal.len() && other_index < index))
                            && literal.windows(other.len()).any(|window| window == *other)
                    })
            })
            .map(|(_, &literal)| literal)
            .collect();
        let literals = &*literals;
        let mut anchors: Box<[Anchor]> = literals
            .iter()
            .map(|literal| {
                let (offset, byte) = if prune || literals.len() == 1 {
                    literal
                        .iter()
                        .enumerate()
                        .min_by_key(|&(_, &byte)| anchor_weight(byte))
                        .map(|(offset, &byte)| (offset, byte))
                        .expect("required literal is empty")
                } else {
                    (0, literal[0])
                };
                Anchor {
                    byte,
                    offset,
                    literal: (*literal).into(),
                }
            })
            .collect();
        if prune && let Some(shared) = cheaper_shared_anchor(literals, &anchors) {
            for anchor in &mut anchors {
                anchor.byte = shared;
                anchor.offset = anchor
                    .literal
                    .iter()
                    .position(|&byte| byte == shared)
                    .expect("every literal holds the shared anchor");
            }
        }
        let min_len = literals
            .iter()
            .map(|literal| literal.len())
            .min()
            .unwrap_or(0);
        let window_len = cheaper_fingerprint_len(min_len, |len| {
            let mut windows = Vec::<&[u8]>::with_capacity(literals.len());
            for literal in literals {
                let window = rarest_window(literal, len);
                if !windows.contains(&window) {
                    windows.push(window);
                }
            }
            windows
        });
        let packed = aho_corasick::packed::Searcher::new(literals.iter().copied());
        let windowed = window_len.filter(|_| packed.is_some()).and_then(|len| {
            let mut windows = Vec::<&[u8]>::with_capacity(literals.len());
            let mut groups = Vec::<Vec<(usize, usize)>>::with_capacity(literals.len());
            let mut max_offset = 0;
            for (index, literal) in literals.iter().enumerate() {
                let window = rarest_window(literal, len);
                let offset = window.as_ptr() as usize - literal.as_ptr() as usize;
                max_offset = max_offset.max(offset);
                if let Some(group) = windows.iter().position(|&known| known == window) {
                    groups[group].push((index, offset));
                } else {
                    windows.push(window);
                    groups.push(alloc::vec![(index, offset)]);
                }
            }
            Some(Windowed {
                searcher: aho_corasick::packed::Searcher::new(windows.iter().copied())?,
                groups: groups.into_iter().map(Vec::into_boxed_slice).collect(),
                max_offset,
            })
        });
        let mut bytes: Vec<u8> = anchors.iter().map(|anchor| anchor.byte).collect();
        bytes.sort_unstable();
        bytes.dedup();
        let pairs = PairAnchors::new(&anchors, packed.is_some(), |literal| {
            Some(rarest_window(literal, 2).as_ptr() as usize - literal.as_ptr() as usize)
        });
        let late_pairs = pairs.as_ref().and_then(|rarest| {
            PairAnchors::new(&anchors, packed.is_some(), |literal| {
                let last = literal.len() - 2;
                let rarest =
                    rarest_window(literal, 2).as_ptr() as usize - literal.as_ptr() as usize;
                Some(if rarest == last {
                    last.saturating_sub(1)
                } else {
                    last
                })
            })
            .filter(|late| late.pairs != rarest.pairs)
        });
        let confirmation = (!prune
            && literals.len() > 1
            && literals.len() <= u32::BITS as usize
            && literals.iter().all(|literal| literal.len() >= 2))
        .then(|| {
            let mut masks = [(0u128, 0u128); 2];
            let mut by_first = [0u32; 256];
            for (index, literal) in literals.iter().enumerate() {
                by_first[usize::from(literal[0])] |= 1u32 << index;
                for (index, &byte) in literal[..2].iter().enumerate() {
                    if byte < 128 {
                        masks[index].0 |= 1u128 << byte;
                    } else {
                        masks[index].1 |= 1u128 << (byte - 128);
                    }
                }
            }
            Box::new(ConfirmationAnchors {
                first: ByteClass::new(masks[0].0, masks[0].1),
                second: ByteClass::new(masks[1].0, masks[1].1),
                by_first,
            })
        });
        Self {
            scanner: AnchorScanner::new(&bytes),
            neighbors: NeighborFilter::new(&anchors),
            min_offset: anchors
                .iter()
                .map(|anchor| anchor.offset)
                .min()
                .unwrap_or(0),
            max_offset: anchors
                .iter()
                .map(|anchor| anchor.offset)
                .max()
                .unwrap_or(0),
            anchors,
            windowed,
            packed,
            pairs,
            late_pairs,
            whole_pairs: pair_set_scanner_whole(literals),
            confirmation,
        }
    }

    /// Whether any literal starts at or after `from`.
    #[must_use]
    pub fn contains(&self, bytes: &[u8], from: usize) -> bool {
        use crate::helpers::simd::{memchr_or_len, memchr2_or_len, memchr3_or_len};
        // Each scanner gets its own loop, which loads only what it uses.
        match self.scanner {
            AnchorScanner::One(a) => {
                self.anchor_contains(bytes, from, |at| at + memchr_or_len(a, &bytes[at..]))
            }
            AnchorScanner::Two(a, b) => {
                self.anchor_contains(bytes, from, |at| at + memchr2_or_len(a, b, &bytes[at..]))
            }
            AnchorScanner::Three(a, b, c) => {
                self.anchor_contains(bytes, from, |at| at + memchr3_or_len(a, b, c, &bytes[at..]))
            }
            AnchorScanner::Class(ref scanner) => {
                if self.packed.is_some()
                    && self.pairs.is_none()
                    && self.whole_pairs.is_none()
                    && bytes.len().saturating_sub(from) >= 64
                {
                    return self.packed_contains(bytes, from);
                }
                self.anchor_contains(bytes, from, |at| {
                    scanner.find(bytes, at).unwrap_or(bytes.len())
                })
            }
        }
    }

    /// Whether a literal starts at or after `from` and `accept` permits its span.
    ///
    /// Uses the anchor scan without the dense-input fallbacks. Call
    /// [`Self::new_for_confirmation`] when a contained literal can fail
    /// `accept` where its containing literal passes.
    #[must_use]
    pub fn contains_where(
        &self,
        bytes: &[u8],
        from: usize,
        accept: impl Fn(usize, usize) -> bool,
    ) -> bool {
        self.contains_anchors_where(bytes, from, |candidate| {
            self.anchored_at_where(bytes, from, candidate, &accept)
        })
    }

    /// Whether a literal starts at a position accepted by `accept`.
    ///
    /// Use [`Self::new_for_confirmation`] when context distinguishes contained literals.
    #[inline]
    pub fn contains_start_where(
        &self,
        bytes: &[u8],
        from: usize,
        accept: impl Fn(usize) -> bool,
    ) -> bool {
        if self.max_offset != 0 {
            return self.contains_where(bytes, from, |start, _| accept(start));
        }
        if let Some(confirmation) = &self.confirmation {
            return confirmation
                .first
                .find_adjacent_where(&confirmation.second, bytes, from, |candidate| {
                    accept(candidate) && confirmation.matches(&self.anchors, bytes, candidate)
                })
                .is_some();
        }
        self.contains_anchors_where(bytes, from, |candidate| {
            accept(candidate) && self.anchored_at(bytes, from, candidate)
        })
    }

    /// Whether a literal follows a member of `previous` at or after `from`.
    #[inline]
    #[must_use]
    pub fn contains_after(&self, bytes: &[u8], from: usize, previous: &ByteClass) -> bool {
        if self.max_offset == 0
            && let Some(confirmation) = &self.confirmation
        {
            return confirmation
                .first
                .find_adjacent_where(
                    &confirmation.second,
                    bytes,
                    from.saturating_add(1),
                    |start| {
                        previous.contains(bytes[start - 1])
                            && confirmation.matches(&self.anchors, bytes, start)
                    },
                )
                .is_some();
        }
        self.contains_start_where(bytes, from, |start| {
            start > from && previous.contains(bytes[start - 1])
        })
    }

    #[inline]
    fn contains_anchors_where(
        &self,
        bytes: &[u8],
        from: usize,
        confirm: impl Fn(usize) -> bool,
    ) -> bool {
        use crate::helpers::simd::{memchr_or_len, memchr2_or_len, memchr3_or_len};
        let start = from.saturating_add(self.min_offset);
        if start >= bytes.len() {
            return false;
        }
        if bytes.len() - start <= 128 {
            match self.scanner {
                AnchorScanner::One(a) => {
                    return Self::anchor_window_where([a], bytes, start, &confirm);
                }
                AnchorScanner::Two(a, b) => {
                    return Self::anchor_window_where([a, b], bytes, start, &confirm);
                }
                AnchorScanner::Three(a, b, c) => {
                    return Self::anchor_window_where([a, b, c], bytes, start, &confirm);
                }
                AnchorScanner::Class(_) => {}
            }
        }
        match self.scanner {
            AnchorScanner::One(a) => self.anchor_contains_where(
                bytes,
                from,
                |at| at + memchr_or_len(a, &bytes[at..]),
                &confirm,
            ),
            AnchorScanner::Two(a, b) => self.anchor_contains_where(
                bytes,
                from,
                |at| at + memchr2_or_len(a, b, &bytes[at..]),
                &confirm,
            ),
            AnchorScanner::Three(a, b, c) => self.anchor_contains_where(
                bytes,
                from,
                |at| at + memchr3_or_len(a, b, c, &bytes[at..]),
                &confirm,
            ),
            AnchorScanner::Class(ref scanner) => self.anchor_contains_where(
                bytes,
                from,
                |at| scanner.find(bytes, at).unwrap_or(bytes.len()),
                &confirm,
            ),
        }
    }

    #[expect(
        clippy::inline_always,
        reason = "small bitmask window scan must inline to fold const needle count and confirm closure"
    )]
    #[inline(always)]
    fn anchor_window_where<const N: usize>(
        needles: [u8; N],
        bytes: &[u8],
        start: usize,
        confirm: &impl Fn(usize) -> bool,
    ) -> bool {
        let mut chunk = start;
        while chunk < bytes.len() {
            let mut mask = crate::helpers::simd::byte_set_window(needles, bytes, chunk);
            let remaining = bytes.len() - chunk;
            if remaining < 64 {
                mask &= (1u64 << remaining) - 1;
            }
            while mask != 0 {
                let candidate = chunk + mask.trailing_zeros() as usize;
                mask &= mask - 1;
                if confirm(candidate) {
                    return true;
                }
            }
            chunk += 64;
        }
        false
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    #[inline(always)]
    fn anchor_contains_where(
        &self,
        bytes: &[u8],
        from: usize,
        find: impl Fn(usize) -> usize,
        confirm: &impl Fn(usize) -> bool,
    ) -> bool {
        let mut at = from.saturating_add(self.min_offset);
        let scan_start = at;
        let mut misses = 0usize;
        let mut checked_dense = false;
        while at < bytes.len() {
            let candidate = find(at);
            if candidate >= bytes.len() {
                break;
            }
            if confirm(candidate) {
                return true;
            }
            at = candidate + 1;
            misses += 1;
            if misses >= PAIR_MISSES
                && !checked_dense
                && let Some(found) = self.after_misses(bytes, from, at, scan_start, misses)
            {
                if !found {
                    return false;
                }
                checked_dense = true;
            }
        }
        false
    }

    #[expect(
        clippy::inline_always,
        reason = "hot matcher leaf operations must inline into their specialized caller"
    )]
    /// [`Self::contains`] over the anchor candidates `find` returns from a
    /// position, or the length when none is left.
    #[inline(always)]
    fn anchor_contains(&self, bytes: &[u8], from: usize, find: impl Fn(usize) -> usize) -> bool {
        let mut at = from.saturating_add(self.min_offset);
        let scan_start = at;
        let mut misses = 0usize;
        while at < bytes.len() {
            let candidate = find(at);
            if candidate >= bytes.len() {
                break;
            }
            if self
                .neighbors
                .as_ref()
                .is_none_or(|neighbors| neighbors.admits(bytes, candidate))
                && self.anchored_at(bytes, from, candidate)
            {
                return true;
            }
            at = candidate + 1;
            misses += 1;
            if misses >= PAIR_MISSES
                && let Some(found) = self.after_misses(bytes, from, at, scan_start, misses)
            {
                return found;
            }
        }
        false
    }

    /// Whether a literal anchored at `candidate` starts at or after `from`.
    #[inline]
    fn anchored_at(&self, bytes: &[u8], from: usize, candidate: usize) -> bool {
        self.anchored_at_where(bytes, from, candidate, &|_, _| true)
    }

    #[inline]
    fn anchored_at_where(
        &self,
        bytes: &[u8],
        from: usize,
        candidate: usize,
        accept: &impl Fn(usize, usize) -> bool,
    ) -> bool {
        let byte = bytes[candidate];
        self.anchors.iter().any(|anchor| {
            if anchor.byte != byte || candidate < from + anchor.offset {
                return false;
            }
            let tail = &bytes[candidate - anchor.offset..];
            // Inline comparison exits at the first differing byte, where a
            // library comparison would cost a call per failed candidate.
            tail.len() >= anchor.literal.len()
                && accept(
                    candidate - anchor.offset,
                    candidate - anchor.offset + anchor.literal.len(),
                )
                && tail.iter().zip(&*anchor.literal).all(|(a, b)| a == b)
        })
    }

    /// The answer of a denser search from `at` after `misses` false anchor
    /// candidates since `scan_start`, or `None` while the anchors stay the
    /// cheaper search.
    #[inline(never)]
    fn after_misses(
        &self,
        bytes: &[u8],
        from: usize,
        at: usize,
        scan_start: usize,
        misses: usize,
    ) -> Option<bool> {
        // Every literal starting before `resume` has its anchor before `at`,
        // and those were all verified.
        let resume = || at.saturating_sub(self.max_offset).max(from);
        if at - scan_start < misses * PAIR_MISS_GAP
            && misses * (bytes.len() - at) >= PAIR_SETUP_MISSES * (at - scan_start)
        {
            if let Some(whole_pairs) = &self.whole_pairs {
                return Some(self.whole_pair_contains(whole_pairs, bytes, resume()));
            }
            if let Some(pairs) = &self.pairs {
                return Some(self.pair_contains(
                    pairs,
                    self.late_pairs.as_ref(),
                    bytes,
                    from,
                    resume(),
                ));
            }
        }
        if misses >= DENSE_MISSES
            && self.packed.is_some()
            && misses * (bytes.len() - at) >= PACKED_SETUP_MISSES * (at - scan_start)
        {
            return Some(self.packed_contains(bytes, resume()));
        }
        None
    }

    /// Dense fallback of [`Self::contains`] that scans for each literal's
    /// pair from `resume`, the first start not yet ruled out. When its false
    /// pairs come densely, the scan moves on to the `next` pairs, if any.
    #[inline(never)]
    fn pair_contains(
        &self,
        pairs: &PairAnchors,
        next: Option<&PairAnchors>,
        bytes: &[u8],
        from: usize,
        resume: usize,
    ) -> bool {
        let mut at = resume;
        let scan_start = at;
        let mut misses = 0usize;
        while let Some(candidate) =
            pairs
                .first
                .find_adjacent_where(&pairs.second, bytes, at, |_| true)
        {
            let (first, second) = (bytes[candidate], bytes[candidate + 1]);
            for (anchor, &(pair_first, pair_second, offset)) in
                self.anchors.iter().zip(&*pairs.pairs)
            {
                if pair_first != first || pair_second != second || candidate < from + offset {
                    continue;
                }
                let tail = &bytes[candidate - offset..];
                if tail.len() >= anchor.literal.len()
                    && tail.iter().zip(&*anchor.literal).all(|(a, b)| a == b)
                {
                    return true;
                }
            }
            at = candidate + 1;
            misses += 1;
            if misses >= PAIR_MISSES && at - scan_start < misses * PAIR_MISS_GAP {
                let resume = at.saturating_sub(pairs.max_offset).max(from);
                if let Some(next) = next
                    && misses * (bytes.len() - at) >= PAIR_SETUP_MISSES * (at - scan_start)
                {
                    return self.pair_contains(next, None, bytes, from, resume);
                }
                // False pairs as dense as the false bytes that led here leave
                // the whole fingerprints as the cheaper search.
                if self.packed.is_some()
                    && misses * (bytes.len() - at) >= PACKED_SETUP_MISSES * (at - scan_start)
                {
                    return self.packed_contains(bytes, resume);
                }
            }
        }
        false
    }

    /// Dense fallback of [`Self::contains`] from `resume`, the first start
    /// not yet ruled out. It is kept out of line so that the anchor loop does
    /// not pay the packed searcher's setup on entry.
    #[cold]
    #[inline(never)]
    fn packed_contains(&self, bytes: &[u8], resume: usize) -> bool {
        if let Some(pairs) = &self.whole_pairs {
            return self.whole_pair_contains(pairs, bytes, resume);
        }
        self.packed_fingerprint_contains(bytes, resume)
    }

    fn whole_pair_contains(&self, pairs: &PairSetScanner, bytes: &[u8], mut from: usize) -> bool {
        let scan_start = from;
        let mut misses = 0;
        let matches = |start| {
            self.anchors
                .iter()
                .any(|anchor| starts_with_short(&bytes[start..], &anchor.literal))
        };
        while let Some(start) = pairs.find(bytes, from) {
            if matches(start) {
                return true;
            }
            from = start + 1;
            misses += 1;
            if misses >= DENSE_MISSES
                && from - scan_start < misses * PAIR_MISS_GAP
                && self.packed.is_some()
            {
                return self.packed_fingerprint_contains(bytes, from);
            }
        }
        let longest = self
            .anchors
            .iter()
            .map(|anchor| anchor.literal.len())
            .max()
            .unwrap_or(0);
        // The shared probe span can skip shorter literals at the haystack's end.
        (from.max(bytes.len().saturating_sub(longest))..bytes.len()).any(matches)
    }

    #[cold]
    #[inline(never)]
    fn packed_fingerprint_contains(&self, bytes: &[u8], mut resume: usize) -> bool {
        let Some(packed) = &self.packed else {
            return false;
        };
        if let Some(windowed) = &self.windowed {
            match windowed.contains(&self.anchors, bytes, resume, resume) {
                Ok(found) => return found,
                Err(next) => resume = next,
            }
        }
        packed
            .find_in(bytes, aho_corasick::Span::from(resume..bytes.len()))
            .is_some()
    }
}

/// The `len`-byte window of `literal` whose bytes are rarest in typical text,
/// the earliest among equals.
fn rarest_window(literal: &[u8], len: usize) -> &[u8] {
    literal
        .windows(len)
        .min_by(|left, right| {
            let weight = |window: &[u8]| {
                window
                    .iter()
                    .map(|&byte| f64::from(literal_probe_frequency(byte)))
                    .product::<f64>()
            };
            weight(left).total_cmp(&weight(right))
        })
        .unwrap_or(literal)
}

#[cfg(test)]
mod tests {
    use super::{ByteClass, RequiredLiterals};
    use alloc::format;
    use alloc::string::String;
    use alloc::vec::Vec;

    fn reference(literals: &[&[u8]], bytes: &[u8], from: usize) -> bool {
        (from..=bytes.len()).any(|start| literals.iter().any(|lit| bytes[start..].starts_with(lit)))
    }

    #[test]
    fn dense_few_literal_probes_keep_short_matches_at_every_tail_offset() {
        let literals: &[&[u8]] = &[b"ZEBRA", b"8Q", b"PQR", b"MNR", b"QV"];
        let gate = RequiredLiterals::new(literals);
        let noise: Vec<u8> = (b'A'..=b'Z')
            .chain(b'0'..=b'9')
            .flat_map(|byte| [byte, b'.'])
            .collect::<Vec<_>>()
            .repeat(64);
        for from in [0, 1, 31, 32, 63, 64, noise.len() - 1, noise.len()] {
            assert_eq!(
                gate.contains(&noise, from),
                reference(literals, &noise, from)
            );
        }
        for literal in literals {
            for trailing in [0, 1, 3, 31] {
                let mut bytes = noise.clone();
                bytes.extend_from_slice(literal);
                bytes.extend(core::iter::repeat_n(b'x', trailing));
                for from in [
                    0,
                    1,
                    63,
                    noise.len(),
                    noise.len() + 1,
                    bytes.len(),
                    bytes.len() + 1,
                ] {
                    assert_eq!(
                        gate.contains(&bytes, from),
                        reference(literals, &bytes, from),
                        "{literal:?}, {trailing}, {from}",
                    );
                }
            }
        }
    }

    #[test]
    fn contextual_confirmation_retains_contained_literals() {
        let literals: &[&[u8]] = &[b"abc", b"xabcx"];
        let gate = RequiredLiterals::new_for_confirmation(literals);
        for bytes in [b"1xabcx!".as_slice(), b"1abc!"] {
            assert!(gate.contains_where(bytes, 0, |start, end| {
                start > 0 && bytes[start - 1].is_ascii_digit() && bytes.get(end) == Some(&b'!')
            }));
        }
    }

    #[test]
    fn contextual_candidates_match_a_naive_search() {
        let sets: [&[&[u8]]; 8] = [
            &[b"abc", b"xabcx"],
            &[b"aba", b"ba"],
            &[b"a", b"b"],
            &[b"a", b"b", b"c"],
            &[b"a", b"b", b"c", b"d"],
            &[b"abcd", b"bcde", b"cdef", b"defg"],
            &["яя".as_bytes(), "яa".as_bytes(), b"aa"],
            &[b"\xffa", b"aa"],
        ];
        let dense = format!("{} 1xabcx! 1aba! 1defg! 1яa!", "abax ".repeat(64));
        let haystacks: &[&[u8]] = &[
            b"",
            b"1",
            b"1xabc!",
            b"1xabcx! 1abc!",
            b"1ababa! 1ba!",
            b"a b c d 1d!",
            b"1a 2b 3c! 4d!",
            "яabc!1abc!".as_bytes(),
            b"1\xffa!",
            dense.as_bytes(),
        ];
        let previous = ByteClass::new(0x03ff_u128 << b'0', 0);
        for literals in sets {
            let gate = RequiredLiterals::new_for_confirmation(literals);
            for &bytes in haystacks {
                for from in (0..=bytes.len() + 1).chain(core::iter::once(usize::MAX)) {
                    let accept = |start: usize, end: usize| {
                        start > from
                            && bytes[start - 1].is_ascii_digit()
                            && bytes.get(end) == Some(&b'!')
                    };
                    let expected = (from..=bytes.len()).any(|start| {
                        literals.iter().any(|literal| {
                            bytes[start..].starts_with(literal)
                                && accept(start, start + literal.len())
                        })
                    });
                    assert_eq!(
                        gate.contains_where(bytes, from, accept),
                        expected,
                        "{literals:?} in {bytes:?} from {from}",
                    );
                    let accept_start =
                        |start: usize| start > from && bytes[start - 1].is_ascii_digit();
                    let expected = (from..=bytes.len()).any(|start| {
                        accept_start(start)
                            && literals
                                .iter()
                                .any(|literal| bytes[start..].starts_with(literal))
                    });
                    assert_eq!(
                        gate.contains_start_where(bytes, from, accept_start),
                        expected,
                        "{literals:?} in {bytes:?} from {from}",
                    );
                    assert_eq!(
                        gate.contains_after(bytes, from, &previous),
                        expected,
                        "{literals:?} after a digit in {bytes:?} from {from}",
                    );
                }
            }
        }
    }

    #[test]
    fn start_confirmation_accepts_existing_offset_anchors() {
        let literals: &[&[u8]] = &[b"eeeeej", b"eeeeeq"];
        let gate = RequiredLiterals::new(literals);
        for bytes in [
            b"eeeeej 1eeeeeq".as_slice(),
            b"1eeeeej eeeeeq",
            b"eeeeej eeeeeq",
        ] {
            for from in 0..=bytes.len() {
                let accept = |start: usize| start > from && bytes[start - 1].is_ascii_digit();
                let expected = (from..=bytes.len()).any(|start| {
                    accept(start)
                        && literals
                            .iter()
                            .any(|literal| bytes[start..].starts_with(literal))
                });
                assert_eq!(gate.contains_start_where(bytes, from, accept), expected);
            }
        }
    }

    #[test]
    fn gate_matches_a_naive_search_over_dense_and_sparse_haystacks() {
        let sets: [&[&[u8]]; 12] = [
            &[b"run_", b"ses_", b"wrk_"],
            &[b"a_b_", b"_c"],
            &[b"if ", b" if "],
            &[b" if ", b"if "],
            &[b"xabcx", b"abc", b"abc", b"homepage"],
            &[b"qa", b"wb", b"ec", b"rd", b"zz"],
            &[b"ab", b"zq", b"xyz"],
            &[b"a", b"b"],
            &["Тв-".as_bytes(), b"TV-"],
            &[b"/src/", b"\\src\\", b"/src\\", b"/artifacts/"],
            &[b"nonce-", b"nonce=\""],
            &[b"ex", b"aqx"],
        ];
        let haystacks: Vec<String> = Vec::from([
            String::new(),
            " ".repeat(300),
            "if".repeat(300),
            format!("{} if {}", " ".repeat(200), "f".repeat(200)),
            format!("{}if ", "fi".repeat(150)),
            "fff qqq zzz xy xyz".into(),
            format!("{}Тв-", "в".repeat(100)),
            "ab".into(),
            "qwerzqarwbzz".into(),
            format!("{}xabcx{}homepage", "ab".repeat(400), "pa".repeat(400)),
            format!("{}abc", "e homepag ".repeat(80)),
            format!("{}wrk_", "run ses_x ".repeat(40)),
            "_a_b _c".into(),
            format!("{}/src\\", "a/b\\c/d/".repeat(60)),
            format!("{}\\src\\x", "/s/r\\c/sr".repeat(50)),
            format!("{}/artifacts/{}", "/sr/src".repeat(40), "/".repeat(100)),
            "nonce".repeat(120),
            format!("{}nonce=\"{}", "nonce".repeat(60), "nonce".repeat(60)),
            format!("{}nonce-", "nonce e- e=".repeat(50)),
            "xxex".into(),
            format!("x{}aqx", "x qx ax".repeat(40)),
        ]);
        for literals in sets {
            let gate = RequiredLiterals::new(literals);
            for haystack in &haystacks {
                let bytes = haystack.as_bytes();
                for from in 0..=bytes.len() {
                    assert_eq!(
                        gate.contains(bytes, from),
                        reference(literals, bytes, from),
                        "{literals:?} in {haystack:?} from {from}"
                    );
                }
            }
        }
    }
}
