//! Compiling the reverse search a wholly end-constrained pattern affords
//! (P10).
//!
//! # The one fact this tier trades on
//!
//! When every accepting path of a pattern passes through an exact end anchor,
//! the haystack alone fixes where a match must end -- before a single byte is
//! read. A forward search that rediscovers that position by scanning is doing
//! work the pattern already paid for, and on a long miss it is doing *all* of
//! it: `.*suffix\z` re-reads the entire haystack from byte zero to learn what
//! its last byte already implied. Walking the *mirrored* program backward from
//! the known end instead reads only as far as the pattern itself requires.
//!
//! # Why this is not just `CompiledDfa::reverse`
//!
//! [`super::compile`] already builds a mirrored automaton, and where it
//! succeeds this module has nothing to add -- a determinized table is one
//! lookup per byte, which nothing here beats. What it cannot do is *decline
//! gracefully*: eager determinization is worst-case exponential, and
//! [`super::MAX_TABLE_BYTES`] refuses a pattern whose reachable subsets are
//! wide even though its NFA is small. Before this module existed, that refusal
//! took the whole reverse candidate with it and an end-anchored pattern fell
//! back to a forward scan from byte zero.
//!
//! So this compiles the reverse program *without* determinizing it, from the
//! same [`super::nfa::build`] mirrored construction [`super::compile`]'s own
//! reverse pass uses, flattened by the same [`super::pike::flatten`]. Two
//! runtime drivers walk it, and [`ReverseProgram::driver`] picks between them
//! on program width alone:
//!
//! - **Pike** (`regexity::helpers::nfa::find_start`) -- an explicit
//!   active-state walk, `O(bytes × states)`, with no per-search allocation
//!   beyond the state list. Best for a narrow program, where a cache would
//!   cost more to fill than the closure it saves.
//! - **Lazy DFA** (`regexity::helpers::lazydfa::find_start`) -- the same walk
//!   with a bounded per-search transition cache in front of it, amortizing to
//!   one lookup per byte for a program whose reachable states repeat, and
//!   degrading to the Pike bound rather than growing when the cache ceiling is
//!   reached.
//!
//! Both are bounded, which is the property that matters: a wholly
//! end-constrained regular expression now has a reverse candidate whatever
//! eager determinization decides, and never falls back to scanning every start
//! position.
//!
//! # What reversal does not establish
//!
//! A reverse walk finds the *span*. It does not by itself establish which
//! capture history produced that span, because it visited the pattern's
//! alternatives in mirror order rather than in the priority order a
//! leftmost-first engine would. Whenever groups are observable, a forward
//! ordered confirmation runs inside the span reversal already reduced to --
//! [`ReverseConfirm`], priced as part of this candidate rather than treated as
//! free. The span itself needs no confirmation: with both ends pinned (the end
//! by the anchor, the start by "leftmost"), greedy and lazy quantifiers cannot
//! disagree about it.

use super::lazy::ByteClasses;
use super::nfa::{self, Unsupported};
use super::onepass::OnePassProgram;
use super::pike::{self, MAX_PIKE_STATES, PikeProgram};
use super::{CompiledDfa, LazyProgram};
use crate::ast::{AnchorKind, Node};
use crate::reduce::mirror;

/// Which runtime loop walks a [`ReverseProgram`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReverseDriver {
    /// `regexity::helpers::nfa::find_start`: an active-state walk with no
    /// cache.
    Pike,
    /// `regexity::helpers::lazydfa::find_start`: the same walk behind a
    /// bounded per-search transition cache.
    LazyDfa,
}

/// The program width at or above which caching transitions pays for itself.
///
/// Below it the active list is short enough that recomputing a closure costs
/// less than the cache's own per-search construction, and the cache's memory
/// is pure overhead. Deliberately the same order of magnitude as
/// `crate::emit::onepass::DIRECT_STATE_THRESHOLD`, and for the same kind of
/// reason: a threshold on program size is the only input either decision has
/// before a haystack exists.
const LAZY_DRIVER_MIN_STATES: usize = 24;
const MAX_PROBE_OFFSET: usize = 256;
const MAX_PROBE_WORK: usize = 65_536;

/// A byte constraint every accepting reverse walk must satisfy at a fixed
/// distance before its candidate end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReverseProbe {
    /// One-based byte distance before the candidate end.
    pub(crate) offset: u32,
    /// Inclusive byte ranges admitted at that position.
    pub(crate) ranges: Vec<(u8, u8)>,
}

/// A mirrored, byte-reversed, anchored Thompson program plus everything a
/// backward walk over it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReverseProgram {
    /// The flattened program, walked right to left from a known end.
    pub(crate) program: PikeProgram,
    /// The program's byte classes, used only by the lazy driver.
    pub(crate) classes: ByteClasses,
    /// The byte that terminates a line for `^`/`$` in multiline mode.
    pub(crate) terminator: u8,
    /// Whether non-ASCII input must fall back for Unicode word boundaries;
    /// the caller declines this backend rather than the search quitting.
    pub(crate) quit_non_ascii: bool,
    /// Whether a look condition needs the concrete haystack position.
    pub(crate) positional_look: bool,
}

impl ReverseProgram {
    /// Which runtime loop should walk this program.
    pub(crate) fn driver(&self) -> ReverseDriver {
        if self.positional_look || self.quit_non_ascii {
            ReverseDriver::Pike
        } else if self.program.insts.len() >= LAZY_DRIVER_MIN_STATES {
            ReverseDriver::LazyDfa
        } else {
            ReverseDriver::Pike
        }
    }

    /// How many program states a bound over this walk carries as its constant
    /// factor.
    pub(crate) fn states(&self) -> u32 {
        u32::try_from(self.program.insts.len()).unwrap_or(u32::MAX)
    }

    /// Find the narrowest sound fixed-offset byte probe exposed by the
    /// mirrored program's bounded consuming frontiers.
    pub(crate) fn probe(&self) -> Option<ReverseProbe> {
        use super::pike::PikeInst;

        let mut seeds = vec![self.program.start];
        let mut best: Option<(usize, usize, Vec<(u8, u8)>)> = None;
        let mut frontiers = std::collections::BTreeSet::new();
        let mut work = 0usize;
        'frontier: for offset in 1..=MAX_PROBE_OFFSET {
            seeds.sort_unstable();
            seeds.dedup();
            if !frontiers.insert(seeds.clone()) {
                break;
            }
            let mut seen = vec![false; self.program.insts.len()];
            let mut stack = seeds;
            let mut byte_states = Vec::new();
            let mut nullable = false;
            while let Some(state) = stack.pop() {
                let index = state as usize;
                if seen[index] {
                    continue;
                }
                seen[index] = true;
                work += 1;
                if work > MAX_PROBE_WORK {
                    break 'frontier;
                }
                match &self.program.insts[index] {
                    PikeInst::Byte { .. } => byte_states.push(state),
                    PikeInst::Split { off, len, .. } => {
                        let start = *off as usize;
                        let end = start + *len as usize;
                        stack.extend(self.program.splits[start..end].iter().copied());
                    }
                    PikeInst::Look { next, .. } | PikeInst::Save { next, .. } => {
                        stack.push(*next);
                    }
                    PikeInst::Match => nullable = true,
                }
            }
            if nullable || byte_states.is_empty() {
                break;
            }

            let mut members = [false; 256];
            let mut next = Vec::with_capacity(byte_states.len());
            for state in byte_states {
                if let PikeInst::Byte { lo, hi, next: to } = self.program.insts[state as usize] {
                    for byte in lo..=hi {
                        members[byte as usize] = true;
                    }
                    next.push(to);
                }
            }
            let member_count = members.iter().filter(|&&member| member).count();
            if member_count < 256
                && best
                    .as_ref()
                    .is_none_or(|(_, best_count, _)| member_count < *best_count)
            {
                let mut ranges = Vec::new();
                let mut byte = 0usize;
                while byte < 256 {
                    if !members[byte] {
                        byte += 1;
                        continue;
                    }
                    let lo = byte;
                    while byte + 1 < 256 && members[byte + 1] {
                        byte += 1;
                    }
                    ranges.push((lo as u8, byte as u8));
                    byte += 1;
                }
                best = Some((offset, member_count, ranges));
                if member_count == 1 {
                    break;
                }
            }
            seeds = next;
        }
        best.map(|(offset, _, ranges)| ReverseProbe {
            offset: u32::try_from(offset).expect("probe offset is statically bounded"),
            ranges,
        })
    }
}

/// Compile the reverse program for `root`, or explain why not.
///
/// `root` must be the tree **as parsed**, before the atomicity pass, for the
/// identical reason [`super::compile`], [`super::pike::compile`] and
/// [`super::lazy::compile`] all require it.
pub(crate) fn compile(
    root: &Node,
    terminator: u8,
    bytes: bool,
) -> Result<ReverseProgram, Unsupported> {
    let mirrored = mirror::mirror(root);
    let rev_nfa = nfa::build(&mirrored, terminator, false, true, bytes, false)?;
    if rev_nfa.states.len() > MAX_PIKE_STATES {
        return Err(Unsupported::TooLarge);
    }
    let classes = ByteClasses::of(&rev_nfa, terminator);
    let quit_non_ascii = rev_nfa.unicode_word;
    let positional_look = rev_nfa.positional_look || rev_nfa.unicode_word;
    Ok(ReverseProgram {
        program: pike::flatten(rev_nfa, 0),
        classes,
        terminator,
        quit_non_ascii,
        positional_look,
    })
}

/// The engine a reverse candidate walks backward from the pattern's fixed end.
#[derive(Clone, Debug)]
pub(crate) enum ReverseEngine {
    /// The eager tier's mirrored transition table: one lookup per byte, no
    /// cache, and nothing this module can improve on where it exists.
    Dfa(Box<CompiledDfa>),
    /// The undeterminized mirrored program, walked by whichever driver
    /// [`ReverseProgram::driver`] selects.
    Program(Box<ReverseProgram>),
}

/// The forward ordered confirmation a reverse candidate runs inside the span
/// it found, when groups are observable.
#[derive(Clone, Debug)]
pub(crate) enum ReverseConfirm {
    /// A one-pass machine, which writes slots directly because
    /// [`super::onepass::compile`] already proved there is one path to write
    /// them from.
    OnePass(Box<OnePassProgram>),
    /// A tagged Pike walk, for a pattern that is ambiguous and so has no
    /// one-pass machine. Bounded exactly as the capture-erased floor is; see
    /// `regexity::helpers::nfa::find_span_captures`.
    Pike(Box<PikeProgram>),
}

/// Everything the reverse backend (P10) needs to lower one pattern.
#[derive(Clone, Debug)]
pub(crate) struct ReversePlan {
    /// The end anchor that fixes where a match must end.
    pub(crate) anchor: AnchorKind,
    /// The backward search that recovers the leftmost start.
    pub(crate) engine: ReverseEngine,
    /// The forward confirmation, present exactly when the pattern declares
    /// capture groups a caller can observe.
    pub(crate) confirm: Option<ReverseConfirm>,
    /// A sound fixed-offset rejection probe derived from the mirrored program.
    pub(crate) probe: Option<ReverseProbe>,
    /// The byte that terminates a line for `^`/`$` in multiline mode.
    pub(crate) terminator: u8,
}

impl ReversePlan {
    /// Whether the backward arm evaluates assertions from concrete positions
    /// and therefore participates in the measured forward/reverse crossover.
    pub(crate) fn positional_pike(&self) -> bool {
        matches!(
            &self.engine,
            ReverseEngine::Program(program) if program.positional_look
        )
    }

    /// The state count a complexity bound over this plan carries as its
    /// constant factor, or `None` when the engine is a determinized table and
    /// so has none.
    pub(crate) fn states(&self) -> Option<u32> {
        match &self.engine {
            ReverseEngine::Dfa(_) => None,
            ReverseEngine::Program(program) => Some(program.states()),
        }
    }

    /// Which runtime loop the backward search uses, for reporting.
    pub(crate) fn driver(&self) -> Option<ReverseDriver> {
        match &self.engine {
            ReverseEngine::Dfa(_) => None,
            ReverseEngine::Program(program) => Some(program.driver()),
        }
    }

    /// The per-byte constant factor the *backward* walk contributes to a
    /// complexity bound over this plan: one table lookup for a determinized
    /// table, and the program's state count for either undeterminized driver.
    pub(crate) fn backward_factor(&self) -> u32 {
        self.states().unwrap_or(1)
    }

    /// The per-byte constant factor the *forward confirmation* contributes,
    /// or `None` when there is no confirmation to run.
    ///
    /// A one-pass machine follows exactly one path and reads each byte of the
    /// span once, which is the same per-byte shape a determinized table has,
    /// so it contributes one. A tagged Pike walk carries an active-thread list
    /// and contributes its program's state count, exactly as the capture-erased
    /// floor's own bound does. Either way the confirmation is a *second*
    /// traversal of the span the backward walk reduced to, which is why the
    /// two factors add rather than either one standing for the pair.
    pub(crate) fn confirm_factor(&self) -> Option<u32> {
        match self.confirm.as_ref()? {
            ReverseConfirm::OnePass(_) => Some(1),
            ReverseConfirm::Pike(program) => {
                Some(u32::try_from(program.insts.len()).unwrap_or(u32::MAX))
            }
        }
    }
}

/// Reuse `lazy`'s already-built reverse half rather than compiling a third
/// copy of the same mirrored program.
///
/// [`super::lazy::compile`] builds exactly the program [`compile`] does for
/// its own reverse direction, from the same mirrored tree with the same
/// arguments. Where a caller already holds one, taking it costs nothing and
/// keeps the two tiers provably walking identical instructions.
pub(crate) fn from_lazy(lazy: &LazyProgram) -> ReverseProgram {
    ReverseProgram {
        program: lazy.reverse.program.clone(),
        classes: lazy.reverse.classes.clone(),
        terminator: lazy.terminator,
        quit_non_ascii: lazy.quit_non_ascii,
        positional_look: lazy.quit_non_ascii,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::regex_options::RegexOptions;

    fn compiled(pattern: &str) -> ReverseProgram {
        let parsed = crate::parser::parse(pattern, RegexOptions::NONE)
            .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"))
            .root;
        compile(&parsed, b'\n', false).expect("test pattern is regular and small")
    }

    /// Walk the compiled program the way a generated matcher will: through
    /// `crate::nfa_search`, the same file the runtime crate exports as
    /// `pike_find_start`.
    fn find_start_at(program: &ReverseProgram, haystack: &[u8], end: usize) -> Option<usize> {
        let (tags, arg_a, arg_b, arg_c) = program.program.flat_arrays();
        let tables = crate::nfa_search::PikeTables {
            tags: &tags,
            arg_a: &arg_a,
            arg_b: &arg_b,
            arg_c: &arg_c,
            splits: &program.program.splits,
            start: program.program.start,
            terminator: program.terminator,
            // Unused by a backward walk, which is anchored at the end it is
            // handed and injects no seeds of its own; set to the mode these
            // programs are compiled in so the value cannot mislead a reader.
            utf8: true,
        };
        crate::nfa_search::find_start(&tables, haystack, end, 0)
    }

    /// The reverse walk agrees with the `regex` crate about where the (single,
    /// end-anchored) match begins.
    #[track_caller]
    fn agrees(pattern: &str, haystacks: &[&str]) {
        let program = compiled(pattern);
        let oracle = regex::Regex::new(pattern)
            .unwrap_or_else(|e| panic!("`{pattern}` was refused by the oracle: {e}"));
        for h in haystacks {
            let want = oracle.find(h).map(|m| m.start());
            let got = find_start_at(&program, h.as_bytes(), h.len());
            assert_eq!(
                got, want,
                "`{pattern}` on {h:?}: reverse walk found {got:?}, oracle found {want:?}"
            );
        }
    }

    const END_ANCHORED: &[&str] = &[
        "",
        "xyz",
        "abcxyz",
        "aaaaaaaaaaaaxyz",
        "xyzxyz",
        "xyz ",
        "the quick brown xyz",
    ];

    #[test]
    fn end_anchored_literals_agree_with_the_oracle() {
        agrees(r"xyz\z", END_ANCHORED);
        agrees(r"[a-z]*xyz\z", END_ANCHORED);
        agrees(r".*xyz\z", END_ANCHORED);
    }

    #[test]
    fn the_earliest_start_is_reported_not_merely_a_valid_one() {
        // `a+\z` on "aaa" has valid reverse matches beginning at 0, 1 and 2;
        // leftmost demands the earliest, which is the *longest* reverse
        // match. A leftmost-first truncation rule would report 2.
        let program = compiled(r"a+\z");
        assert_eq!(find_start_at(&program, b"aaa", 3), Some(0));
    }

    #[test]
    fn a_pattern_without_a_match_at_the_end_reports_none() {
        let program = compiled(r"xyz\z");
        assert_eq!(find_start_at(&program, b"xyzq", 4), None);
    }

    #[test]
    fn word_boundaries_are_evaluated_in_the_reversed_stream() {
        agrees(r"(?-u)\bword\z", &["word", "a word", "sword", "", "words"]);
    }

    #[test]
    fn backreferences_decline_exactly_as_the_other_tiers_do() {
        let parsed = crate::parser::parse(r"(a)\1\z", RegexOptions::NONE)
            .expect("test pattern parses")
            .root;
        assert_eq!(
            compile(&parsed, b'\n', false),
            Err(Unsupported::Backreference)
        );
    }

    #[test]
    fn a_narrow_program_declines_the_cache_a_wide_one_takes() {
        assert_eq!(compiled(r"a\z").driver(), ReverseDriver::Pike);
        assert_eq!(
            compiled(r"[a-z]{16,32}xq\z").driver(),
            ReverseDriver::LazyDfa
        );
    }

    #[test]
    fn probes_are_derived_beyond_the_first_mirrored_byte_frontier() {
        let program = compiled(r".*[Q][a-z]\z");
        let probe = program
            .probe()
            .expect("the required Q is a fixed-offset mirrored probe");
        assert_eq!(probe.offset, 2);
        assert_eq!(probe.ranges, vec![(b'Q', b'Q')]);
    }
}
