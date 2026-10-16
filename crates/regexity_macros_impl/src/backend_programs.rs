//! Alternative backend programs, compiled only where something asks for one.
//!
//! The primary matcher is decided by [`crate::emit::regex`]'s primary
//! candidate portfolio, and that selection reaches exactly one lowering.
//! Four other backends exist beside it -- the P8 Pike-VM floor, the P9
//! one-pass floor, the P10 reverse walk and the F2 bounded lazy DFA -- and
//! each of them has a *program* that has to be built before it can be emitted
//! or priced.
//!
//! Building all four for every pattern is what this type exists to stop.
//! [`RegexBuilder::analyze`](crate::RegexBuilder::analyze) used to compile the
//! Pike, one-pass and lazy programs eagerly, for every structurally eligible
//! pattern, whether or not anything went on to use one; ordinary selection
//! consults the Pike program only as the bounded floor beneath an unbounded
//! continuation-passing search, and nothing but `force_backend` selects the
//! one-pass or lazy tiers at all. Each of those compiles walks the whole tree,
//! builds an NFA, and (for the lazy tier) a mirrored one beside it, so the
//! eager form charged every `regex!` in a build for three matchers it would
//! never emit -- between 2x and 29x the compiler's own cost in
//! the `benches/codegen.rs` Gungraun engine.
//!
//! So each program is held behind a [`OnceCell`] and compiled on first
//! demand: a forced backend asks for exactly the one it was told to run, the
//! bounded floor asks for the Pike program only once it has decided it needs
//! one, and the reverse tier asks for its own engine only for a pattern whose
//! end anchor makes it eligible in the first place. A pattern that selects
//! none of them compiles none of them, and the memoization means a program
//! demanded twice -- by the floor and again by the portfolio that reports it
//! -- is still built once.

use std::cell::OnceCell;

use crate::ast::{AnchorKind, Node};
use crate::dialect::Dialect;
use crate::dfa::{
    self, CompiledDfa, LazyProgram, OnePassProgram, PikeProgram, ReverseConfirm, ReverseEngine,
    ReversePlan,
};
use crate::emit::{BackendDecline, SemanticProfile, end_anchor_kind, end_anchor_to_end};

/// One backend's compile attempt: the program it produced, or the reason it
/// declined. Both are `None` only for a backend nothing has asked for yet.
type Attempt<T> = (Option<Box<T>>, Option<BackendDecline>);

/// Everything a backend compile needs that the pattern and the builder options
/// between them decide.
struct Inputs {
    /// The tree the automaton tiers lower, which is the tree *as parsed*: after
    /// the atomicity pass a compiler-derived atomic loop is indistinguishable
    /// from one the user wrote, and only the latter changes the language.
    root: Node,
    line_terminator: u8,
    bytes: bool,
    right_to_left: bool,
    push: bool,
    capture_count: u32,
    heuristics: bool,
    dialect: Dialect,
}

/// The alternative backends' programs, each compiled at most once and only
/// when demanded. See the module docs.
pub(crate) struct BackendPrograms {
    /// `None` for a context that offers no alternative backend at all: the
    /// lean re-entry `crate::emit::regex`'s primary portfolio uses for a
    /// bounded class sequence, and the test-only [`EmitContext::for_test`]
    /// fixture.
    ///
    /// [`EmitContext::for_test`]: crate::emit::EmitContext::for_test
    inputs: Option<Inputs>,
    nfa: OnceCell<Attempt<PikeProgram>>,
    onepass: OnceCell<Attempt<OnePassProgram>>,
    operation_dfa: OnceCell<Attempt<CompiledDfa>>,
    lazydfa: OnceCell<Attempt<LazyProgram>>,
    reverse: OnceCell<Attempt<ReversePlan>>,
}

impl BackendPrograms {
    /// The programs available for `root` under these options, none of them
    /// compiled yet.
    pub(crate) fn new(
        root: Node,
        semantics: SemanticProfile,
        push: bool,
        capture_count: u32,
        heuristics: bool,
    ) -> Self {
        Self {
            inputs: Some(Inputs {
                root,
                line_terminator: semantics.line_terminator,
                bytes: semantics.bytes,
                right_to_left: semantics.right_to_left,
                push,
                capture_count,
                heuristics,
                dialect: semantics.dialect,
            }),
            nfa: OnceCell::new(),
            onepass: OnceCell::new(),
            operation_dfa: OnceCell::new(),
            lazydfa: OnceCell::new(),
            reverse: OnceCell::new(),
        }
    }

    /// No alternative backend at all, reported as an absence rather than as a
    /// decline: nothing asked these tiers anything.
    pub(crate) const fn none() -> Self {
        Self {
            inputs: None,
            nfa: OnceCell::new(),
            onepass: OnceCell::new(),
            operation_dfa: OnceCell::new(),
            lazydfa: OnceCell::new(),
            reverse: OnceCell::new(),
        }
    }

    /// The flattened Pike-VM program (P8), compiling it if this is the first
    /// demand.
    ///
    /// A pattern with groups gets the *tagged* program, because the floor has
    /// to serve `captures`, `replace` and `split` too and the one-pass tier
    /// covers only unambiguous patterns (P8). The erased program would compile
    /// just as happily and then report every group as absent.
    ///
    /// Right-to-left and `push` decline before the compile is attempted
    /// (neither is wired into the reversed-tree or windowed form this backend
    /// would need); everything else -- backreferences, lookaround, an oversized
    /// program, and so on -- is decided by `dfa::pike::compile` itself, so its
    /// `Unsupported` is always the precise reason rather than one of these two
    /// catch-alls guessing at it. Unlike the byte-table tiers, Pike evaluates
    /// Unicode word assertions directly and therefore does not apply the
    /// shared non-ASCII refusal.
    fn nfa_attempt(&self) -> &Attempt<PikeProgram> {
        self.nfa.get_or_init(|| {
            let Some(inputs) = self.inputs.as_ref() else {
                return (None, None);
            };
            if let Some(refusal) = inputs.forward_only() {
                return (None, Some(refusal));
            }
            let compiled = if inputs.capture_count > 0 {
                dfa::pike::compile_tagged_in(
                    &inputs.root,
                    inputs.line_terminator,
                    inputs.bytes,
                    inputs.dialect,
                )
            } else {
                dfa::pike::compile(&inputs.root, inputs.line_terminator, inputs.bytes)
            };
            match compiled {
                Ok(program) => (Some(Box::new(program)), None),
                Err(e) => (None, Some(BackendDecline::from(e))),
            }
        })
    }

    /// The compiled one-pass program (P9), compiling it if this is the first
    /// demand.
    ///
    /// Like the Pike floor's tagged form it publishes capture groups directly,
    /// but it needs no thread list to do so: `dfa::onepass::compile` proves the
    /// program has exactly one path through it, so there is never a second live
    /// history for a walk to keep beside the one it is writing.
    fn onepass_attempt(&self) -> &Attempt<OnePassProgram> {
        self.onepass.get_or_init(|| {
            let Some(inputs) = self.inputs.as_ref() else {
                return (None, None);
            };
            if let Some(refusal) = inputs.forward_only() {
                return (None, Some(refusal));
            }

            Inputs::judge(dfa::onepass::compile_in(
                &inputs.root,
                inputs.line_terminator,
                inputs.bytes,
                inputs.dialect,
            ))
        })
    }

    fn operation_dfa_attempt(&self) -> &Attempt<CompiledDfa> {
        self.operation_dfa.get_or_init(|| {
            let Some(inputs) = self.inputs.as_ref() else {
                return (None, None);
            };
            if let Some(refusal) = inputs.forward_only() {
                return (None, Some(refusal));
            }
            match dfa::compile(
                &inputs.root,
                inputs.line_terminator,
                inputs.bytes,
            ) {
                Ok(program) => (Some(Box::new(program)), None),
                Err(reason) => (None, Some(BackendDecline::from(reason))),
            }
        })
    }

    /// The bounded lazy DFA's forward and reverse programs (F2), compiling
    /// them if this is the first demand.
    fn lazydfa_attempt(&self) -> &Attempt<LazyProgram> {
        self.lazydfa.get_or_init(|| {
            let Some(inputs) = self.inputs.as_ref() else {
                return (None, None);
            };
            if let Some(refusal) = inputs.forward_only() {
                return (None, Some(refusal));
            }
            Inputs::judge(dfa::lazy::compile(
                &inputs.root,
                inputs.line_terminator,
                inputs.bytes,
            ))
        })
    }

    /// The reverse backend's (P10) complete lowering plan, compiling it if this
    /// is the first demand.
    ///
    /// A candidate source only for a wholly end-constrained pattern (an exact
    /// `\z` or `\Z`/`$`-outside-multiline anchor every accepting path passes
    /// through); every other pattern reports no attempt at all.
    ///
    /// Where it does apply it is *total* over the regular patterns the
    /// automaton tiers accept, which is the whole of P10's generalization: an
    /// eager mirrored table is preferred where one exists, but a declined
    /// determinization no longer takes the candidate with it -- the
    /// undeterminized mirrored program (already built as the lazy tier's
    /// reverse half, or compiled on its own when that tier declined for a
    /// reason of its *forward* half) is walked instead.
    ///
    /// `dfa` is the forward table when the tier accepted this pattern, which
    /// the backward walk reuses rather than rebuilding. Every caller passes the
    /// one its own [`EmitContext`](crate::emit::EmitContext) holds, so the
    /// memoized answer cannot come from a different table than a later caller's.
    fn reverse_attempt(&self, dfa: Option<&CompiledDfa>) -> &Attempt<ReversePlan> {
        self.reverse.get_or_init(|| {
            let Some(inputs) = self.inputs.as_ref() else {
                return (None, None);
            };
            let Some(anchor) = end_anchor_kind(&inputs.root).filter(|k| {
                matches!(
                    k,
                    AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
                )
            }) else {
                return (None, None);
            };
            // EOF-first search cannot preserve ordering across final-terminator alternatives.
            if anchor != AnchorKind::End {
                return (
                    None,
                    Some(BackendDecline::Other(
                        "final-terminator anchors require forward-ordered search",
                    )),
                );
            }
            if let Some(refusal) = inputs.forward_only() {
                return (None, Some(refusal));
            }
            // `heuristics(false)` promises every position is attempted in
            // order; a backward walk from the end attempts exactly one, so
            // swapping the engine underneath that promise would make the flag
            // mean nothing. This is the same rule `dfa_eligible` applies, minus
            // the `dfa` switch, which turns off one *tier* rather than this
            // backend's whole idea.
            if !inputs.heuristics {
                return (None, Some(BackendDecline::HeuristicsDisabled));
            }
            let engine = match self.reverse_engine(inputs, dfa) {
                Ok(engine) => engine,
                Err(reason) => return (None, Some(reason)),
            };
            let probe = match &engine {
                ReverseEngine::Program(program) => program.probe(),
                ReverseEngine::Dfa(_) => {
                    let rewritten = end_anchor_to_end(&inputs.root);
                    dfa::reverse::compile(&rewritten, inputs.line_terminator, inputs.bytes)
                        .ok()
                        .and_then(|program| program.probe())
                }
            };
            match self.reverse_confirmation(inputs, anchor) {
                Err(reason) => (None, Some(reason)),
                Ok(confirm) => (
                    Some(Box::new(ReversePlan {
                        anchor,
                        engine,
                        confirm,
                        probe,
                        terminator: inputs.line_terminator,
                    })),
                    None,
                ),
            }
        })
    }

    /// The mirrored automaton the reverse backend walks backward from the
    /// pattern's fixed end, preferring one already built.
    ///
    /// A `\Z`/`$`-outside-multiline or dialect `EndZAny` tail anchor is
    /// rewritten to plain `AnchorKind::End` before this compiles: every
    /// automaton tier's byte-level NFA construction declines those anchors
    /// outright (see `crate::dfa::nfa`'s `Unsupported::LineAnchor`), so `dfa`
    /// and [`Self::lazydfa`] were built from the tree as parsed and are never
    /// `Some`/non-quitting for such a pattern -- this is always the reachable
    /// branch for one. The emitted matcher (`crate::emit::reverse`) recovers
    /// the anchor's real semantics by validating each admissible end position
    /// against the real haystack before handing this program a haystack slice
    /// truncated to it, at which point the rewritten `AnchorKind::End` says
    /// exactly what the truncation already proved. The rewrite is the
    /// identity for a plain `\z` pattern, so this is unconditional.
    fn reverse_engine(
        &self,
        inputs: &Inputs,
        dfa: Option<&CompiledDfa>,
    ) -> Result<ReverseEngine, BackendDecline> {
        if let Some(existing) = dfa
            && !existing.quit_non_ascii
        {
            return Ok(ReverseEngine::Dfa(Box::new(existing.clone())));
        }
        let rewritten = end_anchor_to_end(&inputs.root);
        if let Ok(compiled) = dfa::compile(&rewritten, inputs.line_terminator, inputs.bytes)
            && !compiled.quit_non_ascii
        {
            return Ok(ReverseEngine::Dfa(Box::new(compiled)));
        }
        if let Some(lazy) = self.lazydfa()
            && !lazy.quit_non_ascii
        {
            return Ok(ReverseEngine::Program(Box::new(dfa::reverse::from_lazy(
                lazy,
            ))));
        }
        match dfa::reverse::compile(&rewritten, inputs.line_terminator, inputs.bytes) {
            Ok(program) => Ok(ReverseEngine::Program(Box::new(program))),
            Err(e) => Err(BackendDecline::from(e)),
        }
    }

    /// The forward ordered confirmation the reverse backend runs inside the
    /// span its backward walk found, or why the backend must decline.
    ///
    /// `None` for a pattern with no groups: reversal already establishes the
    /// span, and with both of its ends pinned there is no greedy/lazy
    /// preference left for a forward pass to settle. With groups there is --
    /// the backward walk visited the pattern's alternatives in mirror order --
    /// so one of the two capture-publishing machines has to run, and the
    /// backend declines outright rather than reporting groups it did not
    /// establish.
    fn reverse_confirmation(
        &self,
        inputs: &Inputs,
        anchor: AnchorKind,
    ) -> Result<Option<ReverseConfirm>, BackendDecline> {
        if inputs.capture_count == 0 {
            return Ok(None);
        }
        if let Some(program) = self.onepass() {
            return Ok(Some(ReverseConfirm::OnePass(Box::new(program.clone()))));
        }
        // The tagged form is compiled exactly when the pattern declares
        // groups, so a present program here already writes the slots the
        // confirmation reads.
        if let Some(program) = self.nfa().filter(|program| program.group_count > 0) {
            return Ok(Some(ReverseConfirm::Pike(Box::new(program.clone()))));
        }
        // The shared programs above are compiled from the tree as parsed
        // (and memoized for every other caller), so a `\Z`/`EndZAny` tail
        // anchor -- which every automaton tier declines outright -- takes
        // them both down with it even though the reverse backend's own
        // truncation trick has nothing to do with why they declined.
        // Compiling a private, unshared copy from the rewritten tree
        // recovers the same confirmation a plain `\z` pattern already gets.
        // Not memoized: `reverse_attempt` calls this at most once per
        // pattern, so a second `OnceCell` would cost a field for a compile
        // that already happens only on demand.
        if matches!(anchor, AnchorKind::EndZ | AnchorKind::EndZAny(_)) {
            let rewritten = end_anchor_to_end(&inputs.root);
            if let Some(program) =
                dfa::onepass::compile_in(
                    &rewritten,
                    inputs.line_terminator,
                    inputs.bytes,
                    inputs.dialect,
                )
                    .ok()
                    .filter(|program| !program.quit_non_ascii)
            {
                return Ok(Some(ReverseConfirm::OnePass(Box::new(program))));
            }
            if let Some(program) =
                dfa::pike::compile_tagged_in(
                    &rewritten,
                    inputs.line_terminator,
                    inputs.bytes,
                    inputs.dialect,
                )
                    .ok()
                    .filter(|program| program.group_count > 0)
            {
                return Ok(Some(ReverseConfirm::Pike(Box::new(program))));
            }
        }
        Err(BackendDecline::CapturesUnsupported)
    }

    /// The Pike-VM program, compiled on demand.
    pub(crate) fn nfa(&self) -> Option<&PikeProgram> {
        self.nfa_attempt().0.as_deref()
    }

    /// Why [`Self::nfa`] is absent, compiling on demand to find out.
    pub(crate) fn nfa_decline(&self) -> Option<BackendDecline> {
        self.nfa_attempt().1
    }

    /// The one-pass program, compiled on demand.
    pub(crate) fn onepass(&self) -> Option<&OnePassProgram> {
        self.onepass_attempt().0.as_deref()
    }

    /// A small capture-erased table requested only by an independently
    /// emitted operation body.
    pub(crate) fn operation_dfa(&self) -> Option<&CompiledDfa> {
        self.operation_dfa_with_fallback()
            .filter(|program| !program.quit_non_ascii)
    }

    /// An operation table that may quit, for callers preserving a semantic fallback.
    pub(crate) fn operation_dfa_with_fallback(&self) -> Option<&CompiledDfa> {
        self.operation_dfa_attempt().0.as_deref()
    }

    /// Why [`Self::onepass`] is absent, compiling on demand to find out.
    pub(crate) fn onepass_decline(&self) -> Option<BackendDecline> {
        self.onepass_attempt().1
    }

    /// The bounded lazy DFA's programs, compiled on demand.
    pub(crate) fn lazydfa(&self) -> Option<&LazyProgram> {
        self.lazydfa_attempt().0.as_deref()
    }

    /// Why [`Self::lazydfa`] is absent, compiling on demand to find out.
    pub(crate) fn lazydfa_decline(&self) -> Option<BackendDecline> {
        self.lazydfa_attempt().1
    }

    /// The reverse lowering plan, compiled on demand. See
    /// [`Self::reverse_attempt`] for what `dfa` is.
    pub(crate) fn reverse(&self, dfa: Option<&CompiledDfa>) -> Option<&ReversePlan> {
        self.reverse_attempt(dfa).0.as_deref()
    }

    /// Why [`Self::reverse`] is absent, compiling on demand to find out.
    pub(crate) fn reverse_decline(&self, dfa: Option<&CompiledDfa>) -> Option<BackendDecline> {
        self.reverse_attempt(dfa).1
    }

    /// Whether this pattern is even a candidate for the reverse backend, which
    /// is a question about its end anchor alone and costs no compile to ask.
    ///
    /// The cost comparison that decides whether to *take* the backward walk
    /// runs before the plan is built, so it needs the eligibility answer
    /// without paying for the engine behind it.
    pub(crate) fn reverse_eligible(&self) -> bool {
        self.inputs.as_ref().is_some_and(|inputs| {
            end_anchor_kind(&inputs.root).is_some_and(|k| {
                matches!(
                    k,
                    AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_)
                )
            })
        })
    }

    /// The attempt a backend has already made, for a reporting site that must
    /// not cause one.
    ///
    /// [`crate::emit::regex`]'s portfolio names every backend it competed
    /// with, and naming them must not *compile* them: a pattern the eager
    /// table won would otherwise pay for three programs it never emits, which
    /// is the cost this whole module exists to avoid. A backend nothing
    /// demanded is reported as unattempted rather than as declined, which is
    /// what it is.
    pub(crate) fn peek_nfa(&self) -> Option<&Attempt<PikeProgram>> {
        self.nfa.get()
    }

    /// [`Self::peek_nfa`], for the one-pass tier.
    pub(crate) fn peek_onepass(&self) -> Option<&Attempt<OnePassProgram>> {
        self.onepass.get()
    }

    /// [`Self::peek_nfa`], for the bounded lazy DFA.
    pub(crate) fn peek_lazydfa(&self) -> Option<&Attempt<LazyProgram>> {
        self.lazydfa.get()
    }

    /// [`Self::peek_nfa`], for the reverse backend.
    pub(crate) fn peek_reverse(&self) -> Option<&Attempt<ReversePlan>> {
        self.reverse.get()
    }
}

impl Inputs {
    /// The refusal every tier here shares, or `None` when the mode is one they
    /// can all serve.
    ///
    /// Each of these backends is a forward, left-to-right program. A
    /// right-to-left matcher would need a mirrored one walked backward from
    /// each candidate end with leftmost-first priority *and* capture slots, and
    /// a `push` matcher would need one that suspends and resumes mid-haystack
    /// across window refills; neither exists.
    fn forward_only(&self) -> Option<BackendDecline> {
        if self.right_to_left {
            return Some(BackendDecline::RightToLeftUnsupported);
        }
        if self.push {
            return Some(BackendDecline::Other(
                "a push matcher must resume mid-match, which this backend cannot yet",
            ));
        }
        None
    }

    /// A tier's own compile result as an attempt, with the shared
    /// Unicode-word-boundary refusal applied.
    ///
    /// A program that quits on non-ASCII cannot answer the pattern on its own,
    /// so it is a decline rather than a program, uniformly across the three
    /// tiers that build one.
    fn judge<T: QuitsNonAscii, E>(compiled: Result<T, E>) -> Attempt<T>
    where
        BackendDecline: From<E>,
    {
        match compiled {
            Ok(program) if program.quits_non_ascii() => {
                (None, Some(BackendDecline::UnicodeWordBoundary))
            }
            Ok(program) => (Some(Box::new(program)), None),
            Err(e) => (None, Some(BackendDecline::from(e))),
        }
    }
}

/// A compiled program that may have given up on non-ASCII input.
trait QuitsNonAscii {
    /// Whether a Unicode word boundary forced the program to quit.
    fn quits_non_ascii(&self) -> bool;
}

impl QuitsNonAscii for PikeProgram {
    fn quits_non_ascii(&self) -> bool {
        self.quit_non_ascii
    }
}

impl QuitsNonAscii for CompiledDfa {
    fn quits_non_ascii(&self) -> bool {
        self.quit_non_ascii
    }
}

impl QuitsNonAscii for OnePassProgram {
    fn quits_non_ascii(&self) -> bool {
        self.quit_non_ascii
    }
}

impl QuitsNonAscii for LazyProgram {
    fn quits_non_ascii(&self) -> bool {
        self.quit_non_ascii
    }
}
