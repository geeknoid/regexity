use super::plan::{
    BackendDecline, ComplexityBound, CpsWorkBound, PatternFacts, PlanBackend, RegexOperation,
    RequiredFacts, SemanticProfile,
};
use crate::ast::Node;
use crate::backend_programs::BackendPrograms;
use crate::dfa::{CompiledDfa, LazyProgram, OnePassProgram, PikeProgram, ReversePlan};
use crate::dialect::UnsetBackref;
use crate::fast_hash::FastHashMap;
use proc_macro2::TokenStream;
use quote::quote;
use std::cell::OnceCell;
use std::rc::Rc;

/// Derive the internal macro-helper module path (`<rt>::_private`) from the
/// caller's public runtime crate path (`<rt>`).
pub(crate) fn private_runtime_path(public_runtime_path: &TokenStream) -> TokenStream {
    quote! { #public_runtime_path::_private }
}
/// What a lowering that was never offered a table at all reports for the DFA
/// tier: a nested span/count/suffix matcher, or a test fixture, none of which
/// `RegexBuilder::analyze` compiled a table for. Not a refusal of the
/// *pattern*, which is why it is neither a language nor a cost reason.
pub(super) const NO_TABLE_COMPILED: BackendDecline =
    BackendDecline::Other("no table was compiled for this lowering");

#[expect(
    clippy::struct_excessive_bools,
    reason = "these independent semantic switches cannot be represented as exclusive states"
)]
/// Internal emit context: the caller-settable codegen fields combined with state
/// derived from the parsed pattern (capture metadata and match direction). Built by
/// `RegexBuilder::build` and consumed by the emitter; not part of the public API.
pub(crate) struct EmitContext {
    /// The name of the generated matcher type/struct.
    pub(crate) type_name: String,
    /// The original pattern string (for `Regex::as_str`).
    pub(crate) pattern: String,
    /// Visibility of the generated type.
    pub(crate) visibility: TokenStream,
    /// Outer attributes to place on the generated type.
    pub(crate) attributes: TokenStream,
    /// Path to the internal runtime-helper module (`<public_runtime_path>::_private`).
    pub(crate) runtime_path: TokenStream,
    /// Path to the public runtime crate root (e.g. `::regexity`).
    pub(crate) public_runtime_path: TokenStream,
    /// Number of capture groups (excluding group 0). Derived from the pattern.
    pub(crate) capture_count: u32,
    /// Capture name → 1-based number. Derived from the pattern.
    pub(crate) capture_names: FastHashMap<String, u32>,
    /// Whether matching proceeds right-to-left. Derived from the options.
    pub(crate) right_to_left: bool,
    /// The byte that terminates a line for `^`/`$`/`.` (default `\n`).
    pub(crate) line_terminator: u8,
    /// What a backreference to a non-participating group does; comes from the
    /// dialect profile.
    pub(crate) unset_backref: UnsetBackref,
    /// Whether the matcher searches `[u8]` haystacks rather than `&str`.
    pub(crate) bytes: bool,
    /// Whether the emit stage may choose search heuristics -- prefilters, the
    /// reverse inner-literal walk, the trailing class-pair anchor, start
    /// analysis and leading-run fusion. `false` attempts every candidate
    /// position in order, which must not change any answer.
    pub(crate) heuristics: bool,
    /// Retain structural class/literal admission when CPS disables heuristics.
    pub(crate) bounded_cps_start_admission: bool,
    pub(crate) specialized_count: bool,
    /// Fully resolved dialect and input semantics shared by all operation plans.
    pub(crate) semantic_profile: SemanticProfile,
    /// Normalized facts retained from both the parsed and reduced trees.
    pub(crate) pattern_facts: PatternFacts,
    /// Required candidate facts computed once from the reduced tree.
    pub(crate) required_facts: RequiredFacts,
    /// Retention bounds to publish, when the matcher was built with `push`.
    /// `None` emits nothing, so a non-push matcher is unchanged.
    pub(crate) push: Option<PushBounds>,
    /// The DFA tables, when the tier accepted the pattern.
    ///
    /// Built from the tree *as parsed* rather than from the reduced one, so it
    /// arrives here rather than being computed here: after the atomicity pass a
    /// compiler-derived atomic loop is indistinguishable from one the user
    /// wrote, and only the latter changes the language the pattern describes.
    ///
    /// `Some` means the tables exist, not that they will be used --
    /// [`super::regex::emit_regex_reporting`] still decides whether a table walk beats what
    /// the emitter would otherwise produce.
    pub(crate) dfa: Option<Rc<CompiledDfa>>,
    /// Why `dfa` is absent: mode, language, construction limits, or cost.
    ///
    /// Only cost refusals use [`BackendDecline::NotCompetitive`]. Forcing must
    /// distinguish structural refusals from cost decisions.
    ///
    /// `None` means the table exists; `dfa.is_none() == dfa_decline.is_some()`
    /// for every context `RegexBuilder::analyze` builds.
    pub(crate) dfa_decline: Option<BackendDecline>,
    /// Whether `dfa` was compiled because the continuation-passing matcher
    /// it lost to has no proven per-byte bound and fell to the Pike floor.
    ///
    /// The table's cost gate compares it with that matcher. Once the floor
    /// replaces the matcher, the comparison is answered: a determinized walk
    /// does no more work per byte than the active-state walk it replaces.
    pub(crate) dfa_floor_rescue: bool,
    /// The alternative backends' programs -- the P8 Pike-VM floor, the P9
    /// one-pass floor, the P10 reverse walk and the F2 bounded lazy DFA --
    /// each compiled on first demand rather than up front.
    ///
    /// Built from the same pre-atomicity tree as `dfa`, and for the same
    /// reason. Nothing here is a statement that a backend is *in use*: it is
    /// what is available to be forced, lowered into as a floor, or reported.
    /// See [`BackendPrograms`] for why a program only exists once something
    /// has asked for it.
    ///
    /// Shared rather than cloned, so a re-entry through
    /// [`Self::without_forced_backend`] reuses whatever the outer decision
    /// already compiled instead of building it a second time.
    pub(crate) programs: Rc<BackendPrograms>,
    /// A backend this matcher must use, or refuse with an explanation.
    ///
    /// The P7/T1 test-only forcing interface: every other field here is
    /// derived from the pattern and the builder's options, and every ordinary
    /// caller leaves this `None`. Set only by
    /// [`RegexBuilder::force_backend`](crate::RegexBuilder::force_backend),
    /// which exists so a test can run a specific backend/operation pair
    /// against the differential oracle without guessing a pattern shape that
    /// happens to reach it.
    ///
    /// Two kinds of value reach two different places. A primary-matcher
    /// backend replaces the whole lowering through [`super::regex::emit_forced_backend`]. A
    /// count family ([`PlanBackend::CountKernel`] or [`PlanBackend::Span`])
    /// does not: the count operation selects independently (P11), so the
    /// value is handed to that operation's own portfolio and every other
    /// operation still comes from the ordinary decision.
    pub(crate) forced_backend: Option<PlanBackend>,
    /// True when `forced_backend` was set internally by `capture_erased_fallback`
    /// rather than requested by the user, so the NFA companion may still emit
    /// its specialized ASCII Count DFA.
    pub(crate) internal_span_fallback: bool,
    /// One operation-scoped P7 forcing request. Unlike `forced_backend`, this
    /// pins an independently selected operation without replacing the matcher.
    pub(crate) forced_operation: Option<(RegexOperation, PlanBackend)>,
    /// This pattern's continuation-passing work bound (P14), computed on
    /// first demand.
    ///
    /// A pure function of the tree this context describes, and an expensive
    /// one: its ambiguity analyses reuse complete pattern facts when available. Four
    /// independent reporting sites ask for the same answer -- the primary
    /// portfolio's CPS entry, the count portfolio's end-anchored and
    /// continuation-passing families, and [`super::regex::bounded_floor`]'s admission gate
    /// -- so it is memoized here for the same reason [`BackendPrograms`]
    /// memoizes a compiled program: the second asker should read the first
    /// one's answer rather than recompute it.
    ///
    /// Written and read only through [`Self::cps_bound`], which takes the
    /// tree so that nothing consults this cell without naming what it is a
    /// bound *of*. Constructed empty by every builder; a context derived for
    /// a different tree ([`Self::rooted`], the nested contexts a specialized
    /// lowering builds) starts empty again rather than inheriting an answer.
    pub(crate) cps_bound: OnceCell<CpsWorkBound>,
}

impl EmitContext {
    /// This context with [`Self::forced_backend`] cleared.
    ///
    /// Used only by [`super::regex::emit_forced_backend`]'s fallback path: forcing a backend
    /// that declines the pattern still has to produce a real matcher (through
    /// whatever the ordinary, unforced decision would choose) rather than
    /// nothing, and recursing with the same context would just reach the
    /// forcing gate again.
    pub(super) fn without_forced_backend(&self) -> Self {
        Self {
            type_name: self.type_name.clone(),
            pattern: self.pattern.clone(),
            visibility: self.visibility.clone(),
            attributes: self.attributes.clone(),
            runtime_path: self.runtime_path.clone(),
            public_runtime_path: self.public_runtime_path.clone(),
            capture_count: self.capture_count,
            capture_names: self.capture_names.clone(),
            right_to_left: self.right_to_left,
            line_terminator: self.line_terminator,
            unset_backref: self.unset_backref,
            bytes: self.bytes,
            heuristics: self.heuristics,
            bounded_cps_start_admission: self.bounded_cps_start_admission,
            specialized_count: self.specialized_count,
            semantic_profile: self.semantic_profile,
            pattern_facts: self.pattern_facts,
            required_facts: self.required_facts.clone(),
            push: self.push,
            dfa: self.dfa.clone(),
            dfa_decline: self.dfa_decline,
            dfa_floor_rescue: self.dfa_floor_rescue,
            programs: Rc::clone(&self.programs),
            forced_backend: None,
            internal_span_fallback: false,
            forced_operation: self.forced_operation,
            cps_bound: self.cps_bound.clone(),
        }
    }

    /// This context under a different generated type name and forced
    /// backend, for a matcher nested alongside the one this context itself
    /// describes.
    ///
    /// Used by [`banded_primary_dispatch`] to lower the same pattern twice --
    /// once forced through the continuation-passing backend, once through
    /// whatever `emit_nfa` builds from `programs` -- under two distinct type
    /// names, so neither nested `struct`/`impl Regex` collides with the outer
    /// matcher's own. `programs`/`dfa` are shared rather than recompiled,
    /// exactly as [`Self::without_forced_backend`] shares them, since the
    /// pattern and its analysis are identical; only the name and the forced
    /// backend differ.
    pub(super) fn nested(&self, type_name: String, forced_backend: Option<PlanBackend>) -> Self {
        Self {
            type_name,
            pattern: self.pattern.clone(),
            visibility: self.visibility.clone(),
            attributes: self.attributes.clone(),
            runtime_path: self.runtime_path.clone(),
            public_runtime_path: self.public_runtime_path.clone(),
            capture_count: self.capture_count,
            capture_names: self.capture_names.clone(),
            right_to_left: self.right_to_left,
            line_terminator: self.line_terminator,
            unset_backref: self.unset_backref,
            bytes: self.bytes,
            heuristics: self.heuristics,
            bounded_cps_start_admission: false,
            specialized_count: self.specialized_count,
            semantic_profile: self.semantic_profile,
            pattern_facts: self.pattern_facts,
            required_facts: self.required_facts.clone(),
            push: self.push,
            dfa: self.dfa.clone(),
            dfa_decline: self.dfa_decline,
            dfa_floor_rescue: self.dfa_floor_rescue,
            programs: Rc::clone(&self.programs),
            forced_backend,
            internal_span_fallback: false,
            forced_operation: self.forced_operation,
            cps_bound: self.cps_bound.clone(),
        }
    }

    pub(super) fn forced_for(&self, operation: RegexOperation) -> Option<PlanBackend> {
        self.forced_operation
            .filter(|(forced, _)| *forced == operation)
            .map(|(_, backend)| backend)
    }

    /// The Pike-VM program (P8), compiled on first demand.
    pub(crate) fn nfa(&self) -> Option<&PikeProgram> {
        self.programs.nfa()
    }

    /// The one-pass program (P9), compiled on first demand.
    pub(crate) fn onepass(&self) -> Option<&OnePassProgram> {
        self.programs.onepass()
    }

    pub(crate) fn operation_dfa(&self) -> Option<&CompiledDfa> {
        self.operation_dfa_program(false)
    }

    pub(super) fn operation_dfa_program(&self, with_fallback: bool) -> Option<&CompiledDfa> {
        if !self.heuristics
            || matches!(
                self.dfa_decline,
                Some(BackendDecline::Other(
                    "the DFA tier is disabled for this build"
                ))
            )
        {
            return None;
        }
        if with_fallback {
            self.programs.operation_dfa_with_fallback()
        } else {
            self.programs.operation_dfa()
        }
    }

    /// The bounded lazy DFA's programs (F2), compiled on first demand.
    pub(crate) fn lazydfa(&self) -> Option<&LazyProgram> {
        self.programs.lazydfa()
    }

    /// The reverse backend's lowering plan (P10), compiled on first demand.
    ///
    /// The forward table this context already holds is offered to the backward
    /// walk rather than a second one being built for it, which is the same
    /// reuse the eager form performed.
    pub(crate) fn reverse(&self) -> Option<&ReversePlan> {
        self.programs.reverse(self.dfa.as_ref())
    }

    /// `root`'s continuation-passing work bound (P14), computed on first
    /// demand and then reused.
    ///
    /// `root` must be the tree this context was built to emit -- every
    /// production entry point threads one tree and one context together, and
    /// the constructors that change either ([`Self::rooted`], the nested
    /// contexts a specialized lowering builds) start from an empty cell. The
    /// debug assertion below states that rather than leaving it to a comment.
    pub(crate) fn cps_bound(&self, root: &Node) -> CpsWorkBound {
        let bound = *self
            .cps_bound
            .get_or_init(|| CpsWorkBound::of_with_facts(root, &self.pattern_facts.reduced));
        debug_assert_eq!(
            bound,
            CpsWorkBound::of(root),
            "a context's memoized work bound describes a different tree than the one asked about",
        );
        bound
    }

    pub(crate) fn cps_complexity(&self, root: &Node) -> ComplexityBound {
        self.cps_bound(root).complexity_for(root)
    }
}

#[cfg(test)]
impl EmitContext {
    /// A context with the fields no test cares about already filled in, so a
    /// test that varies one of them says so with struct-update syntax rather
    /// than restating the other eleven.
    ///
    /// Test-only on purpose: the production builders derive every field from the
    /// pattern and the options, and a default would let a future one silently
    /// skip a field it was supposed to compute.
    pub(crate) fn for_test(type_name: &str, pattern: &str) -> Self {
        let root = Node::Empty;
        let required_facts = RequiredFacts::analyze(&root, false, true);
        Self {
            type_name: type_name.into(),
            pattern: pattern.into(),
            visibility: quote! { pub },
            attributes: TokenStream::new(),
            runtime_path: quote! { ::regexity::_private },
            public_runtime_path: quote! { ::regexity },
            capture_count: 0,
            capture_names: FastHashMap::default(),
            right_to_left: false,
            line_terminator: b'\n',
            unset_backref: UnsetBackref::Fail,
            bytes: false,
            heuristics: true,
            bounded_cps_start_admission: false,
            specialized_count: true,
            semantic_profile: SemanticProfile {
                dialect: crate::dialect::Dialect::Rust,
                dialect_profile: crate::dialect::Dialect::Rust.profile(),
                bytes: false,
                right_to_left: false,
                unicode_word: true,
                line_terminator: b'\n',
                unset_backref: UnsetBackref::Fail,
            },
            pattern_facts: PatternFacts::single(&root, &required_facts),
            required_facts,
            push: None,
            dfa: None,
            dfa_decline: Some(NO_TABLE_COMPILED),
            dfa_floor_rescue: false,
            programs: Rc::new(BackendPrograms::none()),
            forced_backend: None,
            internal_span_fallback: false,
            forced_operation: None,
            cps_bound: OnceCell::new(),
        }
    }

    /// The same context with its required and pattern facts re-derived from
    /// `root`.
    ///
    /// Every production builder analyzes the reduced tree it then emits, so
    /// `required_facts` always describes the node passed to [`emit_regex`]. A
    /// fixture built by [`for_test`](Self::for_test) cannot know its tree yet,
    /// so it analyzes `Node::Empty` and a test that emits anything else breaks
    /// that invariant: the context reports no pure literal set, no leading
    /// literal, and an unfiltered candidate stream, and the emitter then skips
    /// exactly the routes the test meant to exercise. Restoring the invariant
    /// per emission is what lets the tests below assert on the strategy the
    /// production path would really choose.
    pub(crate) fn rooted(&self, root: &Node) -> Self {
        let required_facts = RequiredFacts::analyze(root, self.bytes, self.heuristics);
        let capture_count = root
            .static_capture_count()
            .unwrap_or(self.capture_count)
            .max(self.capture_count);
        Self {
            pattern_facts: PatternFacts::single(root, &required_facts),
            required_facts,
            type_name: self.type_name.clone(),
            pattern: self.pattern.clone(),
            visibility: self.visibility.clone(),
            attributes: self.attributes.clone(),
            runtime_path: self.runtime_path.clone(),
            public_runtime_path: self.public_runtime_path.clone(),
            capture_count,
            capture_names: self.capture_names.clone(),
            right_to_left: self.right_to_left,
            line_terminator: self.line_terminator,
            unset_backref: self.unset_backref,
            bytes: self.bytes,
            heuristics: self.heuristics,
            bounded_cps_start_admission: self.bounded_cps_start_admission,
            specialized_count: self.specialized_count,
            semantic_profile: self.semantic_profile,
            push: self.push,
            dfa: self.dfa.clone(),
            dfa_decline: self.dfa_decline,
            dfa_floor_rescue: self.dfa_floor_rescue,
            programs: Rc::clone(&self.programs),
            forced_backend: self.forced_backend,
            internal_span_fallback: self.internal_span_fallback,
            forced_operation: self.forced_operation,
            cps_bound: OnceCell::new(),
        }
    }
}

/// How much input a push caller has to retain, in bytes.
///
/// Both are hard compile-time constants: `push` rejects any pattern whose
/// widths are not statically known, so there is no approximation here and no
/// runtime growth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PushBounds {
    /// Maximum bytes a single match can span.
    pub(crate) max_match_len: usize,
    /// Maximum bytes before a match start that assertions can still read.
    pub(crate) max_lookbehind: usize,
}

/// Working room the window keeps on top of what it must retain, expressed as a
/// multiple of the retention.
///
/// A trim leaves `retention` bytes behind, and the next scan re-examines all of
/// them, so a window of `retention * (1 + REUSE)` re-scans each byte about
/// `1 + 1/REUSE` times. At `REUSE = 1` — which is what a headroom equal to the
/// retention amounts to — that is *two* scans of every byte pushed, and it
/// showed up as the whole of the streaming-versus-whole-buffer gap.
const PUSH_REUSE: usize = 16;

/// Floor on the working room, so that tiny patterns still get a window worth
/// filling rather than one sized in tens of bytes.
const PUSH_MIN_HEADROOM: usize = 1024;

/// Ceiling on the whole window, because it is an inline field of the pusher and
/// a pattern with a large bounded repeat would otherwise make that type
/// enormous. Above this the re-scan tax comes back, but a match that long is
/// rare and the memory bound matters more.
const PUSH_MAX_WINDOW: usize = 16 * 1024;

impl PushBounds {
    /// Bytes that must survive a trim: the match window plus its leading context.
    pub(crate) const fn retention(self) -> usize {
        self.max_match_len + self.max_lookbehind
    }

    /// Size of the inline window.
    ///
    /// A trim leaves at most `retention` bytes, plus up to three more when the
    /// cut is walked back to a character boundary. Everything above that is
    /// room for new input, and the more of it there is the fewer times each
    /// pushed byte is scanned — see [`PUSH_REUSE`].
    pub(crate) const fn window(self) -> usize {
        let r = self.retention();
        let scaled = r * PUSH_REUSE;
        let headroom = if scaled > PUSH_MIN_HEADROOM {
            scaled
        } else {
            PUSH_MIN_HEADROOM
        };
        let want = r + 3 + headroom;
        if want > PUSH_MAX_WINDOW {
            // Still leave room for at least one full retention of new input, so
            // a push always makes progress however large the retention is.
            let floor = 2 * r + 3;
            if floor > PUSH_MAX_WINDOW {
                floor
            } else {
                PUSH_MAX_WINDOW
            }
        } else {
            want
        }
    }
}
