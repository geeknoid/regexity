//! Compiling the bounded lazy DFA backend (F2).
//!
//! # Why this exists beside the eager tier and the Pike-VM floor
//!
//! [`super::determinize`] enumerates every reachable subset-construction state
//! at *build* time, which is free for us to abandon on a blow-up but still
//! bounds the tier to patterns whose *reachable state count* is itself small
//! (see [`super::MAX_TABLE_BYTES`]). The rebar `url` workload and its kin are
//! regular expressions with wide alternations whose reachable set is large
//! even though any *one run* of the automaton only ever visits a handful of
//! those states. Determinizing all of them to serve one haystack that visits
//! a fraction is the wasted work this tier exists to avoid.
//!
//! [`super::pike`] already has the opposite property: it never determinizes,
//! so it can never blow up, but it pays an `O(states)` epsilon-closure on
//! *every* byte, including the ones whose closure it already computed one byte
//! ago.
//!
//! A lazy DFA is the middle ground: it determinizes on demand, discovering and
//! caching only the states a given search actually reaches, up to an explicit
//! cache-state ceiling. Below the ceiling a revisited state costs one lookup;
//! at or beyond it, this compiles nothing further and the *runtime* falls back
//! to paying the Pike-VM's per-byte closure cost for the overflow, so the
//! bound never regresses past the floor already proven for [`super::pike`].
//! See `regexity::helpers::lazydfa` for that runtime half.
//!
//! # What this module actually compiles
//!
//! Not a cache -- the cache is a runtime structure, sized once per search call
//! rather than once per pattern, because a build-time cache would have to be
//! either unbounded (the exact problem this tier exists to avoid) or shared
//! across calls (a global mutable table no generated `fn` here has a slot
//! for). What this module compiles is the two flattened, capture-erased
//! Thompson programs the runtime lazily determinizes: a forward one (built
//! unanchored, exactly like [`super::compile`]'s forward pass) that finds
//! where a match *ends*, and a reverse one (built from the mirrored pattern,
//! exactly like that pass's reverse half) that finds where it *began* by
//! walking backward from that end. Both reuse [`super::pike::flatten`], so the
//! compiler representation is shared with [`super::pike`]. The emitter translates
//! it into native Rust expansion and transition branches before runtime.
//!
//! Byte classes are computed once, at compile time, exactly as
//! [`super::determinize::compute_byte_classes`] does for the eager tier: they
//! are a property of the automaton's own transitions and look conditions, not
//! of which states a particular search happens to visit, so there is nothing
//! to gain by deferring them to the runtime cache too.

use super::determinize::compute_byte_classes;
use super::nfa::{self, Unsupported};
use super::pike::{self, PikeProgram};
use crate::ast::Node;
use crate::reduce::mirror;

/// The most NFA states either direction's program may have.
///
/// Identical in spirit to [`super::pike::MAX_PIKE_STATES`] and deliberately the
/// same value: this tier's programs are flattened by the same function and
/// bound the same per-search-call active/closure work.
pub(crate) const MAX_LAZY_PROGRAM_STATES: usize = pike::MAX_PIKE_STATES;

/// Which equivalence class each byte belongs to, and how many classes there
/// are, for one direction's program.
///
/// A thin wrapper rather than a bare `([u8; 256], usize)` tuple so call sites
/// name what they are holding; see
/// [`super::determinize::compute_byte_classes`] for how the table is built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ByteClasses {
    /// The class of every byte, `0..class_count`.
    pub(crate) table: [u8; 256],
    /// How many distinct classes there are.
    pub(crate) count: usize,
}

impl ByteClasses {
    pub(super) fn of(nfa: &nfa::Nfa, terminator: u8) -> Self {
        let table = compute_byte_classes(nfa, terminator);
        let count = usize::from(*table.iter().max().expect("256 entries")) + 1;
        Self { table, count }
    }
}

/// One direction's compiled half: the flattened program a search walks, plus
/// the byte classes its lazily-discovered states are keyed by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LazyDirProgram {
    /// The flattened Thompson program (Byte/Split/Look/Match instructions).
    pub(crate) program: PikeProgram,
    /// This program's byte-class table.
    pub(crate) classes: ByteClasses,
}

/// Both directions the bounded lazy DFA backend needs (F2): forward to find
/// where a match ends, reverse (over the mirrored pattern) to find where it
/// began. See the module docs for why this pair mirrors [`super::CompiledDfa`]
/// exactly, down to the semantics each direction wants.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LazyProgram {
    /// The pattern, run left to right, unanchored, finding where a match ends.
    pub(crate) forward: LazyDirProgram,
    /// The mirrored pattern, run right to left, finding where it began.
    pub(crate) reverse: LazyDirProgram,
    /// The byte that terminates a line for `^`/`$` in multiline mode.
    pub(crate) terminator: u8,
    /// Whether non-ASCII input must fall back for Unicode word boundaries.
    pub(crate) quit_non_ascii: bool,
}

/// Compile `root` to a pair of lazily-determinized programs, or explain why
/// not.
///
/// `root` must be the tree **as parsed**, before the atomicity pass, for the
/// identical reason [`super::compile`] and [`super::pike::compile`] both
/// require it: only a loop the pattern's author wrote atomic may be refused as
/// one, and after the atomicity pass a compiler-derived atomic loop is
/// indistinguishable from one that is not.
pub(crate) fn compile_forward(
    root: &Node,
    terminator: u8,
    bytes: bool,
) -> Result<(LazyDirProgram, bool), Unsupported> {
    let unanchored = !super::compiled_dfa::anchored_to_beginning(root);
    let fwd_nfa = nfa::build(root, terminator, unanchored, false, bytes, false)?;
    if fwd_nfa.positional_look {
        return Err(Unsupported::LineAnchor);
    }
    if fwd_nfa.states.len() > MAX_LAZY_PROGRAM_STATES {
        return Err(Unsupported::TooLarge);
    }
    let forward_classes = ByteClasses::of(&fwd_nfa, terminator);
    let forward_quit = fwd_nfa.unicode_word;
    let forward = pike::flatten(fwd_nfa, 0);
    Ok((
        LazyDirProgram {
            program: forward,
            classes: forward_classes,
        },
        forward_quit,
    ))
}

pub(crate) fn compile(
    root: &Node,
    terminator: u8,
    bytes: bool,
) -> Result<LazyProgram, Unsupported> {
    let (forward, forward_quit) = compile_forward(root, terminator, bytes)?;

    let mirrored = mirror::mirror(root);
    let rev_nfa = nfa::build(&mirrored, terminator, false, true, bytes, false)?;
    if rev_nfa.positional_look {
        return Err(Unsupported::LineAnchor);
    }
    if rev_nfa.states.len() > MAX_LAZY_PROGRAM_STATES {
        return Err(Unsupported::TooLarge);
    }
    let reverse_classes = ByteClasses::of(&rev_nfa, terminator);
    let quit_non_ascii = forward_quit || rev_nfa.unicode_word;
    let reverse = pike::flatten(rev_nfa, 0);

    Ok(LazyProgram {
        forward,
        reverse: LazyDirProgram {
            program: reverse,
            classes: reverse_classes,
        },
        terminator,
        quit_non_ascii,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::builder::regex_options::RegexOptions;

    fn compiled(pattern: &str) -> LazyProgram {
        let parsed = crate::parser::parse(pattern, RegexOptions::NONE)
            .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"))
            .root;
        compile(&parsed, b'\n', false).expect("test pattern is regular and small")
    }

    #[test]
    fn literal_compiles_both_directions() {
        let p = compiled("abc");
        assert!(
            p.forward
                .program
                .insts
                .iter()
                .any(|i| matches!(i, pike::PikeInst::Byte { .. }))
        );
        assert!(
            p.reverse
                .program
                .insts
                .iter()
                .any(|i| matches!(i, pike::PikeInst::Byte { .. }))
        );
    }

    #[test]
    fn backreferences_decline_exactly_as_the_other_tiers_do() {
        let parsed = crate::parser::parse(r"(a)\1", RegexOptions::NONE)
            .expect("test pattern parses")
            .root;
        assert_eq!(
            compile(&parsed, b'\n', false),
            Err(Unsupported::Backreference)
        );
    }

    #[test]
    fn byte_classes_are_never_more_than_256() {
        let p = compiled(r"(?-u:[a-z0-9_]+)");
        assert!(p.forward.classes.count <= 256);
        assert!(p.reverse.classes.count <= 256);
    }
}
