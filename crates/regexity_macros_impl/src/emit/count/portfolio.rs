//! The count operation's lowering: offer, select, then emit (P7/P11/P13).
//!
//! [`super::super::plan::count`](super::super::plan) decides *which* count family answers a
//! pattern. This module is the token-carrying half of that decision: it
//! collects one offer per family, hands the descriptors to that selector, and
//! lowers exactly the winner -- or, when the cost curves cross a haystack-size
//! band boundary, the bounded dispatch [`super::super::plan::regime`](super::super::plan)
//! planned across them.
//!
//! The invariant worth stating is what does *not* happen: no family's tokens
//! are built at all unless selection chose it. Every candidate arrives as a
//! typed descriptor over the analysis it would lower from, a losing family's
//! descriptor is dropped whole without ever becoming tokens, and the reason
//! it lost is reported through
//! [`CodegenFacts::operations`](crate::CodegenFacts) rather than being
//! implicit in the position it was tried at.

use proc_macro2::{Ident, Literal, Span, TokenStream, TokenTree};
use quote::quote;

use super::super::plan::{
    BackendPortfolio, ComplexityBound, CountCandidateSpec, CountPlanSpec, CountSelection,
    CpsWorkBound, MAX_DISPATCH_ARMS, OperationPlan, PlanBackend, PlanCandidate, PlanRequirements,
    PlanScore, RegexOperation, RegimeDispatch, RequiredFact, WorkCalibration, WorkEquation,
    select_count_plan,
};

/// The public count entry point every family emits and every dispatch arm
/// calls.
const COUNT_FN: &str = "count";

/// Every count family offered for one pattern, as owned lowering descriptors.
///
/// Offer order is the tie-break rank: families whose costs tie -- which is
/// every family that scans the same authoritative required candidate -- are
/// selected in the order they were offered. That is what makes replacing the
/// emitter's first-present chain a change of architecture rather than a
/// silent re-selection of the corpus.
pub(in crate::emit) struct CountPortfolio<B> {
    specs: Vec<CountCandidateSpec>,
    bodies: Vec<Option<B>>,
    requirements: PlanRequirements,
    required: RequiredFact,
    cost: PlanScore,
    forced: Option<PlanBackend>,
    /// The pattern's own proof, if it has one, that a single validated
    /// candidate cannot read the whole haystack, as
    /// `super::super::analysis::bounded_match_bytes` computes it; see
    /// [`CountPlanSpec::complexity_bound`].
    max_validation_bytes: Option<u32>,
}

/// A count body's static lowering descriptor.
///
/// The portfolio is generic over this trait so each emitter can use an owned
/// enum whose variants retain analysis plans without boxing closures or
/// borrowing already-produced token streams.
pub(in crate::emit) trait CountLowering<C> {
    /// Whether lowering produces the body expression of `count` rather than a
    /// complete `fn count` item.
    const EXPRESSION: bool = false;

    fn lower(self, context: &mut C) -> TokenStream;
}

impl<B> CountPortfolio<B> {
    /// An empty portfolio for one pattern.
    ///
    /// `cost` is the authoritative required candidate's score with the
    /// capture term removed: counting publishes no groups, so pricing capture
    /// publication into its comparison would let a capture requirement decide
    /// a capture-erased operation -- exactly the contamination P11 forbids.
    ///
    /// `max_validation_bytes` is what keeps a per-position retry from
    /// claiming a per-byte worst case it cannot prove: a family that
    /// validates every candidate is `O(candidates × validation distance)`,
    /// and only a statically bounded pattern width makes the second factor a
    /// constant.
    pub(in crate::emit) fn new(
        requirements: PlanRequirements,
        required: RequiredFact,
        cost: PlanScore,
        forced: Option<PlanBackend>,
        max_validation_bytes: Option<u32>,
    ) -> Self {
        Self {
            specs: Vec::new(),
            bodies: Vec::new(),
            requirements,
            required,
            cost: PlanScore {
                capture_cost: 0,
                ..cost
            },
            forced,
            max_validation_bytes,
        }
    }

    /// Register an applicable family through an owned lowering descriptor.
    pub(in crate::emit) fn offer_deferred(&mut self, spec: CountPlanSpec, body: B) {
        let complexity = spec.complexity_bound(self.max_validation_bytes);
        self.offer_body(spec, complexity, self.cost, None, None, None, body);
    }

    /// Register one family's lowering, if it applies to this pattern.
    ///
    /// `body` is `None` for a family whose structural precondition failed,
    /// which is not a candidate at all rather than a candidate that lost.
    pub(in crate::emit) fn offer_optional_deferred(
        &mut self,
        spec: CountPlanSpec,
        body: Option<B>,
    ) {
        if let Some(body) = body {
            self.offer_deferred(spec, body);
        }
    }

    /// Register a deferred family with an explicit work bound.
    pub(in crate::emit) fn offer_bounded_deferred(
        &mut self,
        spec: CountPlanSpec,
        complexity: ComplexityBound,
        cps_bound: Option<CpsWorkBound>,
        body: B,
    ) {
        self.offer_body(spec, complexity, self.cost, None, None, cps_bound, body);
    }

    /// Register a family with its own independently calibrated cost.
    pub(in crate::emit) fn offer_candidate_deferred(
        &mut self,
        spec: CountPlanSpec,
        complexity: ComplexityBound,
        cost: PlanScore,
        body: B,
    ) {
        self.offer_body(spec, complexity, cost, None, None, None, body);
    }

    /// Register a family with a lowering-specific calibrated work equation.
    pub(in crate::emit) fn offer_work_deferred(
        &mut self,
        spec: CountPlanSpec,
        complexity: ComplexityBound,
        work: WorkEquation,
        density_probe: Option<u8>,
        body: B,
    ) {
        let mut cost = self.cost;
        cost.setup_cost = work.setup_cost;
        cost.verification_cost = work.verifier_work;
        cost.total = work.expected_total(super::super::plan::LONG_BAND_PROBE_LEN);
        self.offer_body(
            spec,
            complexity,
            cost,
            Some(work),
            density_probe,
            None,
            body,
        );
    }

    /// Whether a family lowering through `backend` has already been offered.
    pub(in crate::emit) fn has_backend(&self, backend: PlanBackend) -> bool {
        self.specs
            .iter()
            .any(|candidate| candidate.spec.backend() == backend)
    }

    pub(in crate::emit) fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }

    /// Keep the pre-calibration family-order winner for lowering-derived estimates.
    ///
    /// The explicit terms make every curve inspectable, but until two
    /// competing families have forced-family measurements they are not
    /// evidence for changing the established lowering. Bias each unmeasured
    /// alternative just enough to keep the first admissible family ahead
    /// at every size and density probe. Measured pairs remain free to cross,
    /// and the complexity floor still excludes an unsafe reference before
    /// any cost is compared.
    pub(in crate::emit) fn retain_uncalibrated_winner(&mut self) {
        let floor = RegexOperation::Count.complexity_floor();
        let floor_met = self
            .specs
            .iter()
            .any(|candidate| floor.admits(candidate.complexity));
        let Some(winner) = self
            .specs
            .iter()
            .position(|candidate| !floor_met || floor.admits(candidate.complexity))
        else {
            return;
        };
        let winner_work = self.specs[winner].work;
        for (index, alternative) in self.specs.iter_mut().enumerate() {
            if index == winner {
                continue;
            }
            if winner_work.calibration == WorkCalibration::MeasuredHeldOut
                && alternative.work.calibration == WorkCalibration::MeasuredHeldOut
            {
                continue;
            }
            let mut required_bias = 0;
            for len in [
                super::super::plan::SHORT_BAND_MAX_LEN,
                super::super::plan::MEDIUM_BAND_MAX_LEN,
                super::super::plan::LONG_BAND_PROBE_LEN,
            ] {
                for (winner_cost, alternative_cost) in [
                    (
                        winner_work.expected_total(len),
                        alternative.work.expected_total(len),
                    ),
                    (
                        winner_work.sparse_total(len),
                        alternative.work.sparse_total(len),
                    ),
                    (
                        winner_work.adversarial_total(len),
                        alternative.work.adversarial_total(len),
                    ),
                ] {
                    required_bias = required_bias.max(
                        winner_cost
                            .saturating_sub(alternative_cost)
                            .saturating_add(1),
                    );
                }
            }
            alternative.work.comparison_bias = alternative
                .work
                .comparison_bias
                .saturating_add(required_bias);
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
    )]
    fn offer_body(
        &mut self,
        spec: CountPlanSpec,
        complexity: ComplexityBound,
        cost: PlanScore,
        work: Option<WorkEquation>,
        density_probe: Option<u8>,
        cps_bound: Option<CpsWorkBound>,
        body: B,
    ) {
        let priority = u32::try_from(self.specs.len()).unwrap_or(u32::MAX);
        self.specs.push(CountCandidateSpec {
            spec,
            complexity,
            cost,
            work: work.unwrap_or_else(|| {
                PlanCandidate::new(
                    spec.operation_with_required(self.requirements, self.required),
                    complexity,
                    cost,
                )
                .work_equation()
            }),
            density_probe,
            priority,
            cps_bound,
        });
        self.bodies.push(Some(body));
    }

    /// Compare every offer and lower only what won.
    ///
    /// `None` when nothing was offered, which means the pattern generates no
    /// `count` at all.
    pub(in crate::emit) fn lower<C>(self, context: &mut C) -> Option<LoweredCount>
    where
        B: CountLowering<C>,
    {
        let selection =
            select_count_plan(&self.specs, self.requirements, self.required, self.forced)?;
        let (tokens, dispatch, portable_across_primary_reroute) =
            self.lower_selection(&selection, context);
        Some(LoweredCount {
            plan: selection.plan,
            work: selection.work,
            tokens,
            backends: selection.backends,
            dispatch,
            portable_across_primary_reroute,
        })
    }

    fn lower_selection<C>(
        mut self,
        selection: &CountSelection,
        context: &mut C,
    ) -> (TokenStream, RegimeDispatch, bool)
    where
        B: CountLowering<C>,
    {
        if selection.dispatch.banded {
            let mut lowered = Vec::new();
            for (slot, _) in selection.dispatch.iter().enumerate() {
                for winner in [
                    Some(selection.arm_winners[slot]),
                    selection.arm_alternates[slot],
                ]
                .into_iter()
                .flatten()
                {
                    if lowered
                        .iter()
                        .all(|(lowered_winner, _)| *lowered_winner != winner)
                    {
                        lowered.push((winner, self.lower_body(winner, context)));
                    }
                }
            }
            if B::EXPRESSION {
                let portable = lowered.iter().all(|(winner, _)| self.is_portable(*winner));
                return (
                    emit_banded_count_expression(
                        &selection.dispatch,
                        &selection.arm_winners,
                        &selection.arm_alternates,
                        |index| {
                            lowered
                                .iter()
                                .find(|(winner, _)| *winner == index)
                                .map(|(_, tokens)| tokens.clone())
                                .expect("every expression band winner was lowered")
                        },
                    ),
                    selection.dispatch,
                    portable,
                );
            }
            if lowered
                .iter()
                .all(|(_, tokens)| declares_count_entry(tokens))
            {
                let dispatch_is_portable =
                    lowered.iter().all(|(winner, _)| self.is_portable(*winner));
                return (
                    emit_banded_count(&selection.dispatch, &selection.arm_winners, |index| {
                        lowered
                            .iter()
                            .find(|(winner, _)| *winner == index)
                            .map(|(_, tokens)| tokens.clone())
                            .expect("every band winner was lowered")
                    }),
                    selection.dispatch,
                    dispatch_is_portable,
                );
            }
            if let Some((_, tokens)) = lowered
                .into_iter()
                .find(|(winner, _)| *winner == selection.winner)
            {
                let portable = self.is_portable(selection.winner);
                return (
                    tokens,
                    RegimeDispatch::single(
                        selection.plan.backend,
                        self.specs[selection.winner].complexity,
                    ),
                    portable,
                );
            }
        }
        // A crossing the arms cannot express is not a crossing: the reported
        // dispatch is downgraded with the tokens rather than describing a
        // branch that was not emitted.
        let portable = self.is_portable(selection.winner);
        let tokens = self.lower_body(selection.winner, context);
        (tokens, selection.dispatch, portable)
    }

    /// Whether the family selected at `index` could survive a re-lowering of
    /// the primary matcher into another backend module (see `bounded_floor`).
    ///
    /// Half of the answer. A span or continuation-passing candidate *is* the
    /// primary route, whatever it spells, and that is decided here. Whether
    /// the tokens it lowered to *call* that route is
    /// [`references_route_local`], which is deliberately not asked here:
    /// reading it off the lowered body rather than declaring it per family is
    /// what makes it right (several bodies choose between a self-contained
    /// scan and a confirmation that re-enters the route depending on the plan
    /// they were lowered from, which neither the family nor its
    /// `PlanBackend` can express), but it is a walk over a whole emitted
    /// matcher, and the reroute it guards runs for a small minority of
    /// patterns. `bounded_floor` asks it there, where the answer is used.
    fn is_portable(&self, index: usize) -> bool {
        !matches!(
            self.specs[index].spec.backend(),
            PlanBackend::Cps | PlanBackend::Span
        )
    }

    fn lower_body<C>(&mut self, index: usize, context: &mut C) -> TokenStream
    where
        B: CountLowering<C>,
    {
        self.bodies[index]
            .take()
            .expect("count body is lowered once")
            .lower(context)
    }
}

/// Emit an expression-level size-band dispatch for early routes whose module
/// supplies the surrounding `fn count`.
fn emit_banded_count_expression(
    dispatch: &RegimeDispatch,
    winners: &[usize; MAX_DISPATCH_ARMS],
    alternates: &[Option<usize>; MAX_DISPATCH_ARMS],
    body: impl Fn(usize) -> TokenStream,
) -> TokenStream {
    let arms: Vec<_> = dispatch.iter().zip(winners).zip(alternates).collect();
    let arm_expression = |winner: usize, alternate: Option<usize>| {
        let selected = body(winner);
        let Some(alternate) = alternate else {
            return selected;
        };
        let alternate = body(alternate);
        let probe = Literal::u8_unsuffixed(
            dispatch
                .density_probe
                .expect("an alternate arm has a density probe"),
        );
        quote! {{
            let sample_len = bytes.len();
            let sampled_dense =
                bytes.first() == Some(&#probe)
                || bytes.get(sample_len / 4) == Some(&#probe)
                || bytes.get(sample_len / 2) == Some(&#probe)
                || bytes.get(sample_len.saturating_mul(3) / 4) == Some(&#probe);
            if sampled_dense {
                #alternate
            } else {
                #selected
            }
        }}
    };
    let ((_, &last_winner), &last_alternate) =
        *arms.last().expect("banded dispatch has a final arm");
    let mut expression = arm_expression(last_winner, last_alternate);
    for &((arm, &winner), &alternate) in arms[..arms.len() - 1].iter().rev() {
        let max = Literal::u64_unsuffixed(
            arm.max_len
                .expect("every non-final dispatch arm has an upper bound"),
        );
        let selected = arm_expression(winner, alternate);
        expression = quote! {
            if bytes.len() as u64 <= #max {
                #selected
            } else {
                #expression
            }
        };
    }
    expression
}

fn dispatch_arms<'a>(
    dispatch: &'a RegimeDispatch,
    winners: &'a [usize; MAX_DISPATCH_ARMS],
) -> impl Iterator<Item = (usize, Option<u64>)> + 'a {
    dispatch
        .iter()
        .zip(winners)
        .map(|(arm, &winner)| (winner, arm.max_len))
}

/// Whether `tokens` names one of the primary route's own entry points.
///
/// `entry` and `next_start` are emitted beside the matcher this count body
/// was planned for; a re-lowering onto another backend replaces them, so a
/// body that calls either has to be re-planned rather than carried over.
/// Asked by `bounded_floor` alone, at the point the answer is used; see
/// [`CountPortfolio::is_portable`] for why it is not folded into the
/// portfolio's own half of the question.
pub(in crate::emit) fn references_route_local(tokens: &TokenStream) -> bool {
    references_route_local_in(tokens, &mut Vec::new())
}

fn references_route_local_in(tokens: &TokenStream, locals: &mut Vec<Ident>) -> bool {
    let tokens = tokens.clone().into_iter().collect::<Vec<_>>();
    let inherited = locals.len();
    locals.extend(tokens.windows(2).filter_map(|pair| match pair {
        [TokenTree::Ident(declaration), TokenTree::Ident(name)]
            if declaration == "fn"
                || declaration == "type"
                || declaration == "struct"
                || declaration == "const" =>
        {
            Some(name.clone())
        }
        _ => None,
    }));
    let result = tokens.iter().enumerate().any(|(index, token)| match token {
        // Compared as an identifier rather than through `to_string`, which
        // allocates once per token of an emitted matcher.
        TokenTree::Ident(ident) => {
            let qualified = index >= 2
                && matches!(&tokens[index - 1], TokenTree::Punct(punct) if punct.as_char() == ':')
                && matches!(&tokens[index - 2], TokenTree::Punct(punct) if punct.as_char() == ':');
            if !qualified && locals.contains(ident) {
                return false;
            }
            if ident == "entry"
                || ident == "Ctx"
                || ident == "Caps"
                || ident == "NCAPS"
                || (ident == "next_start"
                    && matches!(
                        tokens.get(index + 1),
                        Some(TokenTree::Group(group))
                            if group.delimiter() == proc_macro2::Delimiter::Parenthesis
                    ))
            {
                return true;
            }
            let name = ident.to_string();
            name.rsplit_once('_').is_some_and(|(prefix, ordinal)| {
                ordinal.parse::<usize>().is_ok()
                    && matches!(
                        prefix,
                        "accept"
                            | "aloop"
                            | "alt"
                            | "altsw"
                            | "anchor"
                            | "atomic"
                            | "backref"
                            | "bcond"
                            | "boundary"
                            | "capclose"
                            | "capopen"
                            | "econd"
                            | "floop"
                            | "guard"
                            | "iloop"
                            | "kreset"
                            | "ldecide"
                            | "memo"
                            | "multi"
                            | "nosubr"
                            | "notone"
                            | "nth"
                            | "nothing"
                            | "one"
                            | "opt"
                            | "rep"
                            | "rep_entry"
                            | "scanner"
                            | "set"
                            | "sloop"
                            | "sloop_run"
                            | "star"
                            | "subcall"
                            | "subr"
                            | "vloop"
                    )
            })
        }
        TokenTree::Group(group) => {
            let module = index >= 2
                && matches!(&tokens[index - 2], TokenTree::Ident(ident) if ident == "mod");
            if module {
                references_route_local_in(&group.stream(), &mut Vec::new())
            } else {
                references_route_local_in(&group.stream(), locals)
            }
        }
        TokenTree::Literal(_) | TokenTree::Punct(_) => false,
    });
    locals.truncate(inherited);
    result
}

/// One selected count operation: the plan it came from, the tokens it lowered
/// to, and the comparison that chose it.
pub(in crate::emit) struct LoweredCount {
    /// The winner's plan, reported as `CodegenFacts::plans.count`.
    pub(in crate::emit) plan: OperationPlan,
    /// The selected count family's total-work equation.
    pub(in crate::emit) work: WorkEquation,
    /// The emitted `count` function, dispatch included when one was
    /// generated.
    pub(in crate::emit) tokens: TokenStream,
    /// Every family attempted, with a structured reason for each decline.
    pub(in crate::emit) backends: BackendPortfolio,
    /// The generated size-band dispatch.
    pub(in crate::emit) dispatch: RegimeDispatch,
    /// Whether the lowered body only references definitions available after
    /// the primary matcher is re-lowered into another backend module.
    pub(in crate::emit) portable_across_primary_reroute: bool,
}

/// Emit a length-banded `count` over the per-band winners.
///
/// Each distinct winner is lowered once under a generated name, and the public
/// `count` becomes a chain of compile-time length compares over them. Renaming
/// the declared entry point -- rather than wrapping each body in its own inner
/// module -- is what keeps the arms in the same module they were written
/// against: several of these bodies resolve `super::` paths to a *sibling* of
/// the matcher module, and one more level of nesting would silently retarget
/// them.
///
/// Adjacent bands that chose the same family collapse into one arm, and the
/// final arm is unconditional: bands are monotonic and the last one is
/// unbounded, so every haystack length reaches exactly one arm.
fn emit_banded_count(
    regime: &RegimeDispatch,
    winners: &[usize; MAX_DISPATCH_ARMS],
    body: impl Fn(usize) -> TokenStream,
) -> TokenStream {
    let arms: Vec<(usize, Option<u64>)> = dispatch_arms(regime, winners).collect();
    let mut lowered = TokenStream::new();
    let mut named: Vec<(usize, Ident)> = Vec::new();
    for (ordinal, (winner, _)) in arms.iter().enumerate() {
        if named.iter().any(|(index, _)| index == winner) {
            continue;
        }
        let name = Ident::new(&format!("count_band_{ordinal}"), Span::call_site());
        lowered.extend(renamed_count_entry(body(*winner), &name));
        named.push((*winner, name));
    }
    let last = arms.len().saturating_sub(1);
    let mut dispatch = TokenStream::new();
    for (ordinal, (winner, max_len)) in arms.iter().enumerate() {
        let arm = named
            .iter()
            .find(|(index, _)| index == winner)
            .map(|(_, name)| name.clone())
            .expect("every arm names a body lowered above it");
        match max_len {
            Some(max) if ordinal < last => {
                let max = Literal::u64_unsuffixed(*max);
                dispatch.extend(quote! {
                    if bytes.len() <= #max {
                        return #arm(bytes);
                    }
                });
            }
            _ => dispatch.extend(quote! {
                return #arm(bytes);
            }),
        }
    }
    quote! {
        #lowered

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #dispatch
        }
    }
}

/// `tokens` with the `count` item it declares renamed to `name`.
///
/// Only the *declared* name is rewritten: the scan runs at token-tree depth
/// zero, so anything inside the body's own braces -- an `Iterator::count`
/// call, a nested item, a macro invocation -- is passed through untouched.
pub(in crate::emit) fn renamed_count_entry(tokens: TokenStream, name: &Ident) -> TokenStream {
    let mut out = Vec::new();
    let mut after_fn = false;
    for tree in tokens {
        let renamed = match &tree {
            TokenTree::Ident(ident) if after_fn && *ident == COUNT_FN => {
                let mut renamed = name.clone();
                renamed.set_span(ident.span());
                Some(TokenTree::Ident(renamed))
            }
            _ => None,
        };
        after_fn = matches!(&tree, TokenTree::Ident(ident) if *ident == "fn");
        out.push(renamed.unwrap_or(tree));
    }
    out.into_iter().collect()
}

/// Whether `tokens` declares exactly the one public `count` function a
/// dispatch arm renames and calls.
///
/// The precondition [`emit_banded_count`] relies on: a body that declared its
/// entry point under another name, or declared several items with `fn`, would
/// produce arms the dispatch cannot call.
fn declares_count_entry(tokens: &TokenStream) -> bool {
    let mut trees = tokens.clone().into_iter().peekable();
    let mut found = false;
    while let Some(tree) = trees.next() {
        if let TokenTree::Ident(ident) = &tree
            && *ident == "fn"
        {
            match trees.peek() {
                Some(TokenTree::Ident(name)) if *name == COUNT_FN => found = true,
                _ => return false,
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emit::plan::{BackendDecline, CountKernel, SizeBand};
    use std::cell::Cell;

    struct TestBody<'a> {
        lowered: &'a Cell<bool>,
        marker: &'static str,
    }

    /// A descriptor whose lowering nothing observes, for the offers a test
    /// only needs to have *lost*.
    fn descriptor(marker: &'static str) -> TestBody<'static> {
        // Leaking one cell per call keeps the helper usable from a `'static`
        // portfolio without every caller declaring a witness it never reads.
        TestBody {
            lowered: Box::leak(Box::new(Cell::new(false))),
            marker,
        }
    }

    impl CountLowering<()> for TestBody<'_> {
        fn lower(self, (): &mut ()) -> TokenStream {
            self.lowered.set(true);
            body(self.marker)
        }
    }

    fn body(marker: &str) -> TokenStream {
        let marker = Ident::new(marker, Span::call_site());
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #marker(bytes)
            }
        }
    }

    fn portfolio() -> CountPortfolio<TestBody<'static>> {
        CountPortfolio::new(
            PlanRequirements::default(),
            RequiredFact::UNFILTERED,
            PlanScore::default(),
            None,
            None,
        )
    }

    #[test]
    fn only_the_winning_family_reaches_the_emitted_matcher() {
        let mut portfolio = portfolio();
        portfolio.offer_deferred(
            CountPlanSpec::literal(CountKernel::ExactLiteral, false),
            descriptor("winner"),
        );
        portfolio.offer_deferred(CountPlanSpec::span(), descriptor("loser"));
        let lowered = portfolio
            .lower(&mut ())
            .expect("a non-empty portfolio lowers");
        let tokens = lowered.tokens.to_string();
        assert!(tokens.contains("winner"), "{tokens}");
        assert!(!tokens.contains("loser"), "{tokens}");
        assert_eq!(
            lowered.plan.backend,
            PlanBackend::CountKernel(CountKernel::ExactLiteral)
        );
        assert_eq!(
            lowered.backends.decline_reason(PlanBackend::Span),
            Some(BackendDecline::NotCompetitive)
        );
        assert!(!lowered.dispatch.banded);
    }

    #[test]
    fn losing_specialized_descriptor_is_not_lowered() {
        let lowered_loser = Cell::new(false);
        let mut portfolio = portfolio();
        portfolio.offer_deferred(
            CountPlanSpec::literal(CountKernel::ExactLiteral, false),
            descriptor("winner"),
        );
        portfolio.offer_optional_deferred(
            CountPlanSpec::span(),
            Some(TestBody {
                lowered: &lowered_loser,
                marker: "loser",
            }),
        );

        let lowered = portfolio
            .lower(&mut ())
            .expect("a non-empty portfolio lowers");
        assert!(!lowered_loser.get());
        assert!(lowered.tokens.to_string().contains("winner"));
    }

    #[test]
    fn the_selected_descriptor_lowers_exactly_the_body_it_describes() {
        let lowered = Cell::new(false);
        let mut portfolio = portfolio();
        portfolio.offer_optional_deferred(
            CountPlanSpec::literal(CountKernel::ExactLiteral, false),
            Some(TestBody {
                lowered: &lowered,
                marker: "selected",
            }),
        );
        let tokens = portfolio
            .lower(&mut ())
            .expect("deferred body lowers")
            .tokens;

        assert!(lowered.get());
        assert_eq!(tokens.to_string(), body("selected").to_string());
    }

    #[test]
    fn forcing_a_lazy_backend_lowers_only_the_forced_family() {
        let ordinary_lowered = Cell::new(false);
        let forced_lowered = Cell::new(false);
        let mut portfolio = CountPortfolio::new(
            PlanRequirements::default(),
            RequiredFact::UNFILTERED,
            PlanScore::default(),
            Some(PlanBackend::Span),
            None,
        );
        portfolio.offer_optional_deferred(
            CountPlanSpec::literal(CountKernel::ExactLiteral, false),
            Some(TestBody {
                lowered: &ordinary_lowered,
                marker: "ordinary",
            }),
        );
        portfolio.offer_optional_deferred(
            CountPlanSpec::span(),
            Some(TestBody {
                lowered: &forced_lowered,
                marker: "forced",
            }),
        );

        let lowered = portfolio.lower(&mut ()).expect("the forced family applies");
        assert!(!ordinary_lowered.get());
        assert!(forced_lowered.get());
        assert!(lowered.tokens.to_string().contains("forced"));
        assert_eq!(lowered.plan.backend, PlanBackend::Span);
    }

    #[test]
    fn a_family_whose_precondition_failed_is_not_a_candidate_at_all() {
        let mut portfolio = portfolio();
        portfolio.offer_optional_deferred(CountPlanSpec::span(), None);
        portfolio.offer_deferred(
            CountPlanSpec::class(CountKernel::ClassRun),
            descriptor("only"),
        );
        let lowered = portfolio.lower(&mut ()).expect("one family applied");
        assert_eq!(lowered.backends.iter().count(), 1);
        assert_eq!(
            lowered.plan.backend,
            PlanBackend::CountKernel(CountKernel::ClassRun)
        );
    }

    #[test]
    fn an_empty_portfolio_lowers_nothing() {
        assert!(portfolio().lower(&mut ()).is_none());
    }

    #[test]
    fn rerouting_rejects_count_bodies_that_reference_generated_cps_state() {
        assert!(references_route_local(&quote! {
            {
                let mut context = Ctx { caps, memo };
                anchor_15(bytes, &mut context, bytes.len())
            }
        }));
        assert!(!references_route_local(&quote! {
            runtime_count(bytes, MIN_LEN)
        }));
    }

    #[test]
    fn rerouting_retains_owned_helpers_but_rejects_cross_scope_dependencies() {
        assert!(!references_route_local(&quote! {
            mod owned {
                type Caps = ();
                fn accept_0() {}
                fn multi_1() { accept_0(); }
                pub fn is_match() { multi_1(); }
            }
            pub fn count() { owned::is_match(); }
        }));
        assert!(references_route_local(&quote! {
            fn accept_0() {}
            mod dependent {
                pub fn is_match() { accept_0(); }
            }
        }));
        assert!(references_route_local(&quote! {
            mod dependent {
                fn accept_0() {}
                pub fn is_match() { super::super::accept_0(); }
            }
        }));
        assert!(references_route_local(&quote! {
            mod owned {
                fn accept_0() {}
            }
            pub fn count() { accept_0(); }
        }));
        assert!(references_route_local(&quote! {
            pub fn count() {
                { fn accept_0() {} }
                accept_0();
            }
        }));
        assert!(references_route_local(&quote! {
            mod incomplete {
                fn accept_0(caps: &mut Caps) {}
                pub fn is_match() {
                    let mut caps = [None; NCAPS];
                    accept_0(&mut caps);
                }
            }
        }));
    }

    #[test]
    fn a_banded_dispatch_lowers_one_arm_per_distinct_winner_and_branches_on_length() {
        let dispatch =
            RegimeDispatch::test(&[(SizeBand::Short, Some(256)), (SizeBand::Long, None)]);
        let tokens = emit_banded_count(&dispatch, &[0, 1, 1], |index| {
            body(["small", "large"][index])
        });
        let text = tokens.to_string();
        assert!(text.contains("fn count_band_0"), "{text}");
        assert!(text.contains("fn count_band_1"), "{text}");
        assert!(text.contains("small"), "{text}");
        assert!(text.contains("large"), "{text}");
        // Exactly one `count` remains: the public entry point the arms are
        // reached through.
        assert_eq!(text.matches("fn count (").count(), 1, "{text}");
        assert!(
            text.contains(&format!(
                "bytes . len () <= {}",
                SizeBand::Short.max_len().unwrap()
            )),
            "{text}"
        );
        // The final arm is unconditional: no length can fall past it.
        assert_eq!(text.matches("if bytes . len ()").count(), 1, "{text}");
    }

    #[test]
    fn a_banded_dispatch_reuses_one_arm_when_two_bands_share_a_winner() {
        // Short and medium both chose family 0, so the boundary between them
        // is not a branch: the emitted threshold is the medium band's.
        let dispatch =
            RegimeDispatch::test(&[(SizeBand::Medium, Some(4_096)), (SizeBand::Long, None)]);
        let tokens = emit_banded_count(&dispatch, &[0, 1, 1], |index| {
            body(["small", "large"][index])
        });
        let text = tokens.to_string();
        assert_eq!(text.matches("fn count_band_").count(), 2, "{text}");
        assert!(
            text.contains(&format!(
                "bytes . len () <= {}",
                SizeBand::Medium.max_len().unwrap()
            )),
            "{text}"
        );
        assert_eq!(text.matches("if bytes . len ()").count(), 1, "{text}");
    }

    #[test]
    fn a_band_that_wins_twice_is_lowered_once_and_called_from_both_arms() {
        let dispatch = RegimeDispatch::test(&[
            (SizeBand::Short, Some(256)),
            (SizeBand::Medium, Some(4_096)),
            (SizeBand::Long, None),
        ]);
        let tokens = emit_banded_count(&dispatch, &[0, 1, 0], |index| {
            body(["cheap", "wide"][index])
        });
        let text = tokens.to_string();
        assert_eq!(text.matches("fn count_band_").count(), 2, "{text}");
        assert_eq!(text.matches("count_band_0 (bytes)").count(), 2, "{text}");
        assert_eq!(text.matches("if bytes . len ()").count(), 2, "{text}");
    }

    #[test]
    fn renaming_an_entry_point_leaves_the_body_untouched() {
        let renamed = renamed_count_entry(
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    bytes.iter().filter(|&&b| b == b'x').count()
                }
            },
            &Ident::new("count_band_0", Span::call_site()),
        )
        .to_string();
        assert!(renamed.contains("fn count_band_0"), "{renamed}");
        // The `Iterator::count` call inside the body is not a declaration.
        assert!(renamed.contains(". count ()"), "{renamed}");
        assert!(!renamed.contains("fn count ("), "{renamed}");
    }

    #[test]
    fn every_arm_body_declares_the_entry_point_the_dispatch_calls() {
        assert!(declares_count_entry(&body("kernel")));
        assert!(!declares_count_entry(&quote! {
            pub fn tally(bytes: &[u8]) -> usize { 0 }
        }));
        assert!(!declares_count_entry(&quote! {
            fn helper(bytes: &[u8]) -> usize { 0 }
            pub fn count(bytes: &[u8]) -> usize { helper(bytes) }
        }));
        assert!(!declares_count_entry(&TokenStream::new()));
    }
}
