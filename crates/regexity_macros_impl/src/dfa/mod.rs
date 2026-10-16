//! A DFA tier for the patterns that do not need backtracking.
//!
//! # Why this exists
//!
//! The emitter turns every node into a function that calls its continuation, so
//! the call stack is the backtracking stack. That buys backreferences,
//! lookaround and leftmost-first semantics, and it costs one attempt per
//! alternative: a pattern with 990 alternation branches pays for 990 of them at
//! every position it tries. No constant-factor improvement reaches that, because
//! the problem is the shape of the cost, not its size.
//!
//! A DFA does not have that shape. It merges the alternatives into states and
//! advances one state per byte, so the branch count stops appearing in the cost
//! at all.
//!
//! # Why compiling it is our advantage rather than our problem
//!
//! Determinization is worst-case exponential, which is why engines that build
//! automata at *run* time build them lazily and pay a cache lookup per byte for
//! the privilege. We are a build-time compiler, so a blow-up costs us nothing
//! but a fallback to the matcher we were going to emit anyway. That lets the
//! table be complete and static: no warmup, no cache, no eviction, no miss path.
//!
//! What that argument needs, and did not originally have, is a bound on *when*
//! the blow-up is noticed. The state and table caps bound the tables; they do
//! not bound the work of discovering a pattern exceeds them, and a pattern whose
//! state sets are wide can spend minutes on that discovery. See [`budget`].
//!
//! # What it does not do
//!
//! A DFA cannot report capture groups -- it has forgotten the path it took. The
//! tier finds the span and leaves the groups to the matcher that was already
//! there. That division is also why the tier can decline anything it finds
//! awkward: there is always a complete engine behind it.

mod budget;
mod determinize;
pub(crate) mod lazy;
mod nfa;
pub(crate) mod onepass;
pub(crate) mod pike;
pub(crate) mod reverse;
mod utf8;

use crate::ast::Node;
use crate::reduce::mirror;

use budget::Budget;
pub(crate) use determinize::Dfa;
use determinize::{Semantics, determinize};
pub(crate) use lazy::LazyProgram;
pub(crate) use nfa::{Look, Unsupported};
pub(crate) use onepass::{OnePassProgram, OnePassUnsupported};
pub(crate) use pike::PikeProgram;
pub(crate) use reverse::{ReverseConfirm, ReverseDriver, ReverseEngine, ReversePlan};

/// Both tables a search needs.
///
/// `PartialEq`/`Hash` compare the tables themselves, which is what lets a batch
/// recognize that two members would emit the same bytes and emit them once. The
/// key is deliberately the whole artifact and nothing else: no pattern text, no
/// type name, no declaration order.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct CompiledDfa {
    /// The pattern, run left to right, finding where a match ends.
    pub(crate) forward: Dfa,
    /// The mirrored pattern, run right to left, finding where it began.
    pub(crate) reverse: Dfa,
    /// The byte the pattern's dialect ends lines with.
    pub(crate) terminator: u8,
    /// Whether non-ASCII input must fall back for Unicode word boundaries.
    pub(crate) quit_non_ascii: bool,
}

/// Compile `root` to a pair of DFA tables, or explain why not.
///
/// `root` must be the tree **as parsed**, before the reductions. The atomicity
/// pass rewrites greedy loops into atomic ones wherever it can prove
/// backtracking into them cannot change the answer, and after it has run there
/// is no way to tell those apart from the atomic loops the user wrote. Only the
/// latter change the language, so only the latter must be refused -- and on the
/// parsed tree that distinction is still visible.
pub(crate) fn compile(
    root: &Node,
    terminator: u8,
    bytes: bool,
) -> Result<CompiledDfa, Unsupported> {
    compile_within(root, terminator, bytes, &mut Budget::new())
}

/// [`compile`], with the work ceiling supplied.
///
/// Only the tests pass their own, and they pass one because a ceiling nothing
/// crosses is a ceiling nothing tests.
fn compile_within(
    root: &Node,
    terminator: u8,
    bytes: bool,
    budget: &mut Budget,
) -> Result<CompiledDfa, Unsupported> {
    fn anchored_to_beginning(root: &Node) -> bool {
        match root {
            Node::Anchor(crate::ast::AnchorKind::Beginning) => true,
            Node::Capture { child, .. } | Node::Atomic(child) => anchored_to_beginning(child),
            Node::Concatenate(children) => children.first().is_some_and(anchored_to_beginning),
            Node::Alternate(children) => {
                !children.is_empty() && children.iter().all(anchored_to_beginning)
            }
            _ => false,
        }
    }
    let fwd_nfa = nfa::build(
        root,
        terminator,
        !anchored_to_beginning(root),
        false,
        bytes,
        false,
    )?;
    let mirrored = mirror::mirror(root);
    let rev_nfa = nfa::build(&mirrored, terminator, false, true, bytes, false)?;
    if fwd_nfa.positional_look || rev_nfa.positional_look {
        return Err(Unsupported::LineAnchor);
    }

    let quit_non_ascii = fwd_nfa.unicode_word || rev_nfa.unicode_word;

    // One budget across both passes, so it is the pair that is bounded. A
    // per-pass ceiling would let a pattern spend it twice, and the reverse
    // automaton is the more expensive of the two for exactly the patterns the
    // ceiling exists for.
    let forward = determinize(&fwd_nfa, Semantics::LeftmostFirst, terminator, budget)
        .ok_or(Unsupported::TooLarge)?;
    // The reverse pass wants the earliest start, which is the longest reverse
    // match, so it must not stop at the first one it sees.
    let reverse = determinize(&rev_nfa, Semantics::Longest, terminator, budget)
        .ok_or(Unsupported::TooLarge)?;

    let compiled = CompiledDfa {
        forward,
        reverse,
        terminator,
        quit_non_ascii,
    };
    if !table_size_fits(compiled.table_entries()) {
        return Err(Unsupported::TableTooBig);
    }
    Ok(compiled)
}

/// The most transition entries the two tables may hold between them.
///
/// The state cap alone does not bound this, because a state costs one entry per
/// byte class and the class count is a property of the pattern, not of the
/// state count.
///
/// The number is a code-size judgement, and it is set by what it replaces
/// rather than by what feels small. The date pattern that motivated this tier
/// needs 4,140,864 packed entries, or 8.28 MB of rodata when compiled with its
/// actual case-insensitive rebar flags, and the matcher it accelerates is 4,244
/// emitted functions. A ceiling below that would decline the one pattern the
/// tier exists for; the small margin above it keeps a materially larger pattern
/// on the fallback path.
const MAX_TABLE_BYTES: usize = 8_500_000;

fn table_size_fits(entries: usize) -> bool {
    entries
        .checked_mul(size_of::<u16>())
        .is_some_and(|bytes| bytes <= MAX_TABLE_BYTES)
}

impl CompiledDfa {
    /// How many transition entries the two tables hold between them.
    pub(crate) fn table_entries(&self) -> usize {
        self.forward.trans.len() + self.reverse.trans.len()
    }
}

#[cfg(test)]
mod tests;
