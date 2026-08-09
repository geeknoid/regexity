//! What the emitter decided, reported back to the caller.
//!
//! The optimisation passes pick between search strategies whose *answers* are
//! identical and whose costs are not, so no behavioural test can tell which one
//! a pattern took. Regression tests that exist to pin a strategy therefore
//! reached it by guessing a pattern shape and asserting the match result, which
//! stays green when a threshold moves and the pattern quietly compiles down some
//! other path. This is the seam that makes the guess checkable.
//!
//! Reported by the emitter as it chooses, rather than recomputed here: a second
//! implementation of the same decision would be free to drift from the one that
//! actually runs, which is the failure this exists to prevent.

/// The search strategy a pattern compiled to -- how the matcher decides which
/// haystack positions are worth attempting a match from.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SearchStrategy {
    /// Built with [`RegexBuilder::heuristics(false)`]: every position in range is
    /// a candidate and nothing is skipped.
    ///
    /// [`RegexBuilder::heuristics(false)`]: crate::RegexBuilder::heuristics
    Disabled,
    /// A capture-free alternation of two or more literals, compiled to a direct
    /// literal search instead of to the CPS engine.
    LiteralSet,
    /// Reverse inner-literal: search for a required literal from the middle of
    /// the pattern, then walk the prefix backward to a candidate start.
    ///
    /// The flag is whether the forward pre-check over the literal and suffix was
    /// kept. It is dropped when the suffix reads capture state the pre-check does
    /// not have, and dropping it costs speed but never an answer -- so this is
    /// one of the decisions no behavioural test can see.
    ReverseInner {
        /// Whether the forward pre-check over the literal and suffix was kept.
        precheck: bool,
    },
    /// One required literal per alternation branch, followed by prefix recovery.
    ReverseInnerSet,
    /// A large alternation partitioned into leading- and inner-literal candidate
    /// streams, with the earliest candidate from either stream verified by the
    /// original matcher.
    PartitionedLiterals,
    /// Trailing class-pair: scan for the last class and reject hits whose
    /// preceding byte is not in the more selective one.
    TrailingClassPair,
    /// A leading dot-all lazy star delegates search to its required suffix.
    LazyAnySuffix,
    /// An exact repeated Unicode letter/number pair sequence.
    UnicodePairRun,
    /// Exact Unicode word runs separated by one non-word character.
    UnicodeWordRuns,
    /// A fixed ASCII sequence searched with a bit-parallel automaton.
    ShiftAnd,
    /// Anchored to the start of input; only position 0 is viable.
    AnchoredStart,
    /// Anchored to the start of a line; only position 0 or a byte after the
    /// configured line terminator is viable.
    LineStart,
    /// Every match begins with one literal string (SIMD substring search).
    Literal,
    /// Every match begins with one of several literals (Aho-Corasick/Teddy), or
    /// with one literal matched case-insensitively.
    Literals,
    /// Every match begins with a character in a known set.
    FirstSet,
    /// Every match begins with a run of at least `min` characters of one class.
    ClassRun,
    /// Every match begins with a run of at least `min` characters of one class
    /// that no byte scan can measure, so the run is counted in decoded
    /// characters instead.
    CharClassRun,
    /// A build-time DFA: the pattern is run as a transition table, one state
    /// per byte, rather than as the CPS engine.
    ///
    /// Chosen only where the alternative is weak, because a table walk has no
    /// answer to a SIMD literal scan -- it reads every byte, and a prefilter
    /// reads a sixteenth of them. Its advantage is over the case where there is
    /// nothing to scan *for*, and the engine would otherwise attempt every
    /// alternative at every position.
    Dfa,
    /// No useful narrowing; every position is attempted.
    None,
}

/// The emitter's observable choices for one pattern.
///
/// Everything here is a *decision*, not a behaviour: two matchers differing in
/// any of these fields agree on every haystack. That is what makes them worth
/// asserting separately -- and why nothing else in the suite can.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CodegenFacts {
    /// Which start-position strategy was chosen.
    pub strategy: SearchStrategy,
    /// Whether the matcher carries a failure-memoization table, which
    /// `MEMO_THRESHOLD` and the unbounded-ambiguity bypasses decide.
    pub memoized: bool,
    /// Whether a leading class run was fused into the entry point, so that
    /// `next_start`'s confirmed characters are not re-checked.
    pub fused_leading_run: bool,
    /// How many matcher functions were emitted, which `MAX_UNROLL` and
    /// `MAX_EMIT_FUNCS` between them bound.
    pub emitted_funcs: usize,
    /// How many alternations were dispatched through a switch on the first
    /// byte, rather than by trying every branch at every position.
    pub alternation_switches: usize,
}
