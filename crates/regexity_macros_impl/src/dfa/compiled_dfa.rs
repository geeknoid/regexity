#[cfg(test)]
use super::budget;
use super::budget::Budget;
use super::determinize::{Dfa, Semantics, determinize};
use super::nfa::{self, Unsupported};
use crate::ast::Node;
use crate::reduce::mirror;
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
    /// The literals the forward walk searches for while its start state is idle.
    pub(crate) start_literals: Option<crate::emit::StartLiterals>,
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

fn is_zero_width(node: &Node) -> bool {
    match node {
        Node::Empty | Node::Anchor(_) | Node::Boundary(_) => true,
        Node::Capture { child, .. } | Node::Atomic(child) => is_zero_width(child),
        Node::Concatenate(children) => children.iter().all(is_zero_width),
        Node::Alternate(children) => !children.is_empty() && children.iter().all(is_zero_width),
        _ => false,
    }
}

pub(super) fn anchored_to_beginning(root: &Node) -> bool {
    match root {
        Node::Anchor(crate::ast::AnchorKind::Beginning) => true,
        Node::Capture { child, .. } | Node::Atomic(child) => anchored_to_beginning(child),
        Node::Concatenate(children) => {
            for child in children {
                if anchored_to_beginning(child) {
                    return true;
                }
                if !is_zero_width(child) {
                    return false;
                }
            }
            false
        }
        Node::Alternate(children) => {
            !children.is_empty() && children.iter().all(anchored_to_beginning)
        }
        _ => false,
    }
}

/// Compile only the forward DFA table of `root`, giving it the full work
/// budget when the caller never uses the reverse table (such as single-result
/// anchored existence checks).
pub(crate) fn compile_forward_only(
    root: &Node,
    terminator: u8,
    bytes: bool,
) -> Result<CompiledDfa, Unsupported> {
    let mut budget = Budget::new();
    let fwd_nfa = nfa::build(
        root,
        terminator,
        !anchored_to_beginning(root),
        false,
        bytes,
        false,
    )?;
    if fwd_nfa.positional_look {
        return Err(Unsupported::LineAnchor);
    }
    let quit_non_ascii = fwd_nfa.unicode_word;
    let mut forward = determinize(&fwd_nfa, Semantics::LeftmostFirst, terminator, &mut budget)
        .ok_or(Unsupported::TooLarge)?;
    forward.literal_start =
        crate::emit::forward_start_literals(root, &forward, bytes, quit_non_ascii)
            .is_some_and(|start| !start.group && start.stops.is_empty());
    let forward = crate::emit::number_accelerated_last(forward);
    let start_literals = crate::emit::forward_start_literals(root, &forward, bytes, quit_non_ascii);
    let reverse = Dfa {
        byte_classes: [0; 256],
        class_count: 1,
        trans: vec![0],
        eoi_match: vec![false],
        starts: [0; super::determinize::Prev::COUNT],
        literal_start: false,
    };
    let compiled = CompiledDfa {
        forward,
        reverse,
        terminator,
        quit_non_ascii,
        start_literals,
    };
    if !table_size_fits(compiled.table_entries()) {
        return Err(Unsupported::TableTooBig);
    }
    Ok(compiled)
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
    let mut forward = determinize(&fwd_nfa, Semantics::LeftmostFirst, terminator, budget)
        .ok_or(Unsupported::TooLarge)?;
    if !table_size_fits(forward.trans.len()) {
        return Err(Unsupported::TableTooBig);
    }
    // The reverse pass wants the earliest start, which is the longest reverse
    // match, so it must not stop at the first one it sees.
    let reverse = determinize(&rev_nfa, Semantics::Longest, terminator, budget)
        .ok_or(Unsupported::TooLarge)?;
    // A single start state's literals do not depend on how the states are
    // numbered, and the numbering must know whether the walk scans that state.
    forward.literal_start =
        crate::emit::forward_start_literals(root, &forward, bytes, quit_non_ascii)
            .is_some_and(|start| !start.group && start.stops.is_empty());
    let forward = crate::emit::number_accelerated_last(forward);
    let reverse = crate::emit::number_accelerated_last(reverse);
    let start_literals = crate::emit::forward_start_literals(root, &forward, bytes, quit_non_ascii);

    let compiled = CompiledDfa {
        forward,
        reverse,
        terminator,
        quit_non_ascii,
        start_literals,
    };
    if !table_size_fits(compiled.table_entries()) {
        return Err(Unsupported::TableTooBig);
    }
    Ok(compiled)
}

/// Compile the mirrored table that walks `prefix` back from the position
/// where the rest of the pattern begins, or `None` when that walk could read
/// `stop`, cannot read anything, or would refuse non-ASCII input.
///
/// `prefix` must be a part of the tree as parsed, for the reason
/// [`compile`] gives. A walk that cannot read `stop` dies at every occurrence
/// of it, which is what bounds a count that starts one walk per occurrence.
pub(crate) fn compile_prefix_reverse(
    prefix: &Node,
    stop: u8,
    terminator: u8,
    bytes: bool,
) -> Option<Dfa> {
    let nfa = nfa::build(
        &mirror::mirror(prefix),
        terminator,
        false,
        true,
        bytes,
        false,
    )
    .ok()?;
    if nfa.positional_look || nfa.unicode_word {
        return None;
    }
    let mut consumes = false;
    for state in &nfa.states {
        if let nfa::State::Byte { lo, hi, .. } = state {
            if (*lo..=*hi).contains(&stop) {
                return None;
            }
            consumes = true;
        }
    }
    if !consumes {
        return None;
    }
    let dfa = determinize(&nfa, Semantics::Longest, terminator, &mut Budget::new())?;
    table_size_fits(dfa.trans.len()).then(|| crate::emit::number_accelerated_last(dfa))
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
#[path = "tests.rs"]
mod tests;
