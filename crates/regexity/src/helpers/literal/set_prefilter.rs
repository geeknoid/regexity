//! Shared leading-literal prefilter for regex sets: [`SetPrefilter`].

use core::mem;

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::helpers::literal::prefilter::built;
use crate::helpers::{INLINE_PATTERNS, PatternBits};

/// A bitset the presence pass can mark a pattern in, reporting whether that
/// pattern was newly marked.
///
/// Exists so the pass has one implementation and two representations: a bare
/// word for the sets that fit one, and [`PatternBits`] for the rest.
///
/// The pass marks bytes, not bits, and packs the word afterwards. Marking bits
/// directly costs a variable `1u128 << index` in the innermost loop — several
/// instructions on a 64-bit machine, run once per needle per match window — and
/// measured +0.6% on `set/literal-rich-hit` and `set/literal-dense`, which is
/// far more than the one allocation per call that this item removes.
trait Marks {
    fn mark(&mut self, index: usize) -> bool;
}

impl Marks for [bool] {
    #[inline]
    fn mark(&mut self, index: usize) -> bool {
        !mem::replace(&mut self[index], true)
    }
}

impl Marks for PatternBits {
    #[inline]
    fn mark(&mut self, index: usize) -> bool {
        self.set(index)
    }
}

/// A shared leading-literal prefilter for a [`RegexSet`](crate::RegexSet).
///
/// A single SIMD-accelerated Aho-Corasick over the union of every filterable
/// pattern's required leading literals, plus a needle->pattern map. Generated set
/// code builds one per set, once, via `OnceLock`.
///
/// - [`any_present`](SetPrefilter::any_present) answers, cheaply, whether *any*
///   required literal occurs (used to gate `is_match`).
/// - [`presence`](SetPrefilter::presence) returns a per-pattern bitset of which
///   patterns' required literals occur, in (close to) a single pass (used by
///   `matches`).
#[derive(Debug)]
pub struct SetPrefilter {
    ac: aho_corasick::AhoCorasick,
    small_presence: Option<Vec<memchr::memmem::Finder<'static>>>,
    /// Needle bytes, for the local-window soundness check.
    needles: Vec<Box<[u8]>>,
    /// Needle id -> owning pattern index.
    needle_pattern: Vec<usize>,
    /// Total number of patterns in the set.
    npatterns: usize,
    /// How many distinct patterns contributed a needle; the point at which
    /// [`presence`](SetPrefilter::presence) has learned everything it can and
    /// may stop scanning.
    filterable: usize,
    /// Whether matching is ASCII case-insensitive.
    case_insensitive: bool,
}

impl SetPrefilter {
    /// Build a prefilter from `needles` (each owned by `needle_pattern[i]`), for a
    /// set of `npatterns` patterns. Uses leftmost-first semantics so the scan is
    /// SIMD-prefilter accelerated.
    #[must_use]
    pub fn new(
        needles: &[&str],
        needle_pattern: &[usize],
        npatterns: usize,
        case_insensitive: bool,
    ) -> Self {
        let ac = built(
            aho_corasick::AhoCorasick::builder()
                .match_kind(aho_corasick::MatchKind::LeftmostFirst)
                .ascii_case_insensitive(case_insensitive)
                .build(needles),
            needles.len(),
            "set prefilter needles",
        );
        Self {
            ac,
            small_presence: (!case_insensitive
                && npatterns <= INLINE_PATTERNS
                && needles.len() <= 8)
                .then(|| {
                    needles
                        .iter()
                        .map(|needle| memchr::memmem::Finder::new(needle.as_bytes()).into_owned())
                        .collect()
                }),
            needles: needles.iter().map(|s| s.as_bytes().into()).collect(),
            needle_pattern: needle_pattern.to_vec(),
            npatterns,
            filterable: {
                let mut seen = alloc::vec![false; npatterns];
                for &p in needle_pattern {
                    seen[p] = true;
                }
                seen.iter().filter(|&&b| b).count()
            },
            case_insensitive,
        }
    }

    /// Whether any required literal occurs in `bytes`. When `false`, no filterable
    /// pattern can match. A single SIMD-accelerated pass that stops at the first hit.
    #[inline]
    #[must_use]
    pub fn any_present(&self, bytes: &[u8]) -> bool {
        self.ac.find(bytes).is_some()
    }

    /// A per-pattern bitset (length `npatterns`): `out.get(p)` is `true` iff one of
    /// pattern `p`'s required literals occurs in `bytes`. Patterns that contributed
    /// no needle are left clear.
    ///
    /// The bitset is [`PatternBits`], not a `Vec<bool>`, so a set of up to 128
    /// patterns costs no allocation: this runs once per `matches()` call, and the
    /// malloc/free pair it used to make was a large fraction of a query measured
    /// in tens of nanoseconds. That is the same reasoning, and now the same type,
    /// as the result the call returns.
    ///
    /// Small case-sensitive sets first seek a shared SIMD hit, then query reusable
    /// finders for the remaining patterns. A shared miss avoids scanning once per
    /// needle. Larger sets use
    /// one SIMD-accelerated leftmost `find_iter` pass. Because
    /// non-overlapping iteration can skip a literal that *straddles* (starts inside)
    /// a reported match, each reported match's span is additionally checked locally
    /// for every needle — this restores soundness while keeping the scan a single
    /// accelerated pass for the common (sparse-match) case.
    ///
    /// The scan stops as soon as every pattern that contributed a needle has been
    /// marked, because presence is monotone and no later match can change the
    /// answer. That bound is what makes the local rescan affordable: the rescan
    /// cost grows with match density, and the density at which it would start to
    /// hurt is exactly the density at which this exit fires early. Measured on a
    /// set of five needles that are all common in English prose, the exit takes
    /// the scan from 2,403,151 to 191,698 instructions (12.5x).
    ///
    /// Only the patterns marked by the outer `find_iter` are counted, not those
    /// marked by the local rescan. Counting the rescan's too costs 1.8% on a
    /// sparse set — the bookkeeping lands in its innermost loop — to make the exit
    /// fire slightly sooner on a dense one, where it already fires almost
    /// immediately. Under-counting only delays the exit; it never changes the
    /// answer.
    ///
    /// An *overlapping* Aho-Corasick pass would report the straddling needles
    /// directly and delete the rescan, and was implemented and measured. It is a
    /// clear loss: `MatchKind::Standard` with `find_overlapping_iter` cannot use
    /// the packed (Teddy) prefilter, because it has to report every match rather
    /// than seek the next one, so raw scanning speed collapses —
    /// `set/literal-rich-miss` went from 329,959 to 1,290,494 instructions (3.9x
    /// worse) on a haystack containing no match at all. The prefilter is worth far
    /// more than the rescan costs.
    #[must_use]
    pub fn presence(&self, bytes: &[u8]) -> PatternBits {
        if self.npatterns <= INLINE_PATTERNS {
            PatternBits::Inline(self.presence_word(bytes))
        } else {
            let mut out = PatternBits::new(self.npatterns);
            self.scan(bytes, &mut out);
            out
        }
    }

    /// The same pass as [`presence`](Self::presence) for a set of at most
    /// [`INLINE_PATTERNS`] patterns, as a bare word.
    ///
    /// Generated set code knows the pattern count at compile time and calls this
    /// one, so the bits it then tests with constant indices live in a register:
    /// no allocation to make or free, and no enum to look through per test.
    ///
    /// # Panics
    ///
    /// Debug-asserts that the set fits the word. A larger set would silently
    /// lose its high patterns, so generated code must pick
    /// [`presence`](Self::presence) instead.
    #[must_use]
    pub fn presence_word(&self, bytes: &[u8]) -> u128 {
        debug_assert!(
            self.npatterns <= INLINE_PATTERNS,
            "a set of {} patterns does not fit one word",
            self.npatterns
        );
        if let Some(finders) = &self.small_presence {
            let Some(first) = self.ac.find(bytes) else {
                return 0;
            };
            let mut out = 1u128 << self.needle_pattern[first.pattern().as_usize()];
            for (index, finder) in finders.iter().enumerate() {
                let bit = 1u128 << self.needle_pattern[index];
                if out & bit == 0 && finder.find(bytes).is_some() {
                    out |= bit;
                }
            }
            return out;
        }
        let mut seen = [false; INLINE_PATTERNS];
        self.scan(bytes, &mut seen[..]);
        let mut out = 0u128;
        for (i, &b) in seen.iter().take(self.npatterns).enumerate() {
            out |= u128::from(b) << i;
        }
        out
    }

    /// The presence pass itself, over any bitset that can mark a pattern.
    fn scan<M: Marks + ?Sized>(&self, bytes: &[u8], out: &mut M) {
        let mut found = 0;
        for m in self.ac.find_iter(bytes) {
            let (s, e) = (m.start(), m.end());
            let nid = m.pattern().as_usize();
            found += usize::from(out.mark(self.needle_pattern[nid]));
            self.mark_window(bytes, s, e, out);
            if found == self.filterable {
                break;
            }
        }
    }

    /// Mark every needle that *starts* at a position within `[s, e)` — the only
    /// positions a non-overlapping `find_iter` can skip (a needle straddling, or
    /// sharing a start with, the match reported over `[s, e)`).
    ///
    /// Returns how many patterns this newly marked, so the caller can tell when it
    /// has learned everything and stop.
    #[inline]
    fn mark_window<M: Marks + ?Sized>(&self, bytes: &[u8], s: usize, e: usize, out: &mut M) {
        for q in s..e {
            let rest = &bytes[q..];
            for (nid, needle) in self.needles.iter().enumerate() {
                if rest.len() < needle.len() {
                    continue;
                }
                let slice = &rest[..needle.len()];
                let hit = if self.case_insensitive {
                    slice.eq_ignore_ascii_case(needle)
                } else {
                    slice == &**needle
                };
                if hit {
                    out.mark(self.needle_pattern[nid]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SetPrefilter;

    #[test]
    fn set_prefilter_any_present() {
        let sp = SetPrefilter::new(&["foo", "bar"], &[0, 1], 2, false);
        assert!(sp.any_present(b"a foo here"));
        assert!(sp.any_present(b"the bar"));
        assert!(!sp.any_present(b"nothing here"));
    }

    #[test]
    fn set_prefilter_presence_bitset() {
        let sp = SetPrefilter::new(&["foo", "bar", "baz"], &[0, 1, 2], 3, false);
        let bits = |b: &[u8]| {
            let p = sp.presence(b);
            [p.get(0), p.get(1), p.get(2)]
        };
        assert_eq!(bits(b"foo and baz"), [true, false, true]);
        assert_eq!(bits(b"only bar"), [false, true, false]);
        assert_eq!(bits(b"none"), [false, false, false]);
    }

    #[test]
    fn set_prefilter_mark_window_includes_match_at_end() {
        // A needle filling exactly the remaining bytes (`rest.len() ==
        // needle.len()`) must still be marked.
        let sp = SetPrefilter::new(&["ab", "b"], &[0, 1], 2, false);
        let mut out = [false; 2];
        sp.mark_window(b"xab", 1, 3, &mut out[..]);
        assert_eq!(out, [true, true]);
    }
}
