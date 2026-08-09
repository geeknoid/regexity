use super::{
    ComplexityBound, EmitContext, LONG_BAND_PROBE_LEN, MAX_PRIMARY_FAMILIES, MEDIUM_BAND_MAX_LEN,
    Node, PlanBackend, PlanCandidate, PlanScore, PrimaryBody, PrimaryCandidateSpec,
    PrimaryDeclines, SHORT_BAND_MAX_LEN, WorkCalibration, WorkEquation,
};

/// What [`select_primary_family`](super::select_primary_family) settled on: the winning family's descriptor
/// and the record of every family it beat.
///
/// Carries a descriptor rather than a lowered body, so that selection costs
/// nothing a `CodegenFacts` is copied for. [`lower_primary_family`](super::lower_primary_family) turns the
/// winner into tokens, and [`PrimaryBody::General`] is lowered by
/// [`emit_regex_selected`](super::emit_regex_selected) itself.
pub(super) struct PrimarySelectionOutcome {
    pub(super) body: PrimaryBody,
    /// The backend the winner lowers through, which is the key its attempt is
    /// recorded under.
    pub(super) chosen: PlanBackend,
    pub(super) complexity: ComplexityBound,
    pub(super) work: WorkEquation,
    pub(super) candidate: Option<PlanCandidate>,
    pub(super) declines: PrimaryDeclines,
}

/// Every primary family offered for one pattern, with its owned lowering
/// descriptor.
///
/// Each family is priced by its own work equation. Offer order is the
/// tie-break rank when those costs are equal; see
/// [`select_primary_plan`](super::super::plan::select_primary_plan).
pub(super) struct PrimaryPortfolio {
    pub(super) specs: [PrimaryCandidateSpec; MAX_PRIMARY_FAMILIES],
    pub(super) bodies: [Option<PrimaryBody>; MAX_PRIMARY_FAMILIES],
    /// How many families have been offered, which is also the next offer's
    /// tie-break rank.
    pub(super) offered: usize,
    /// The backend a family that does not name its own lowers through:
    /// whatever the pattern's authoritative required candidate implies, which
    /// is exactly what every one of these routes already reported.
    backend: PlanBackend,
    cost: PlanScore,
}

impl PrimaryPortfolio {
    /// A slot no family has been offered into.
    const VACANT: PrimaryCandidateSpec = PrimaryCandidateSpec {
        backend: PlanBackend::Cps,
        complexity: ComplexityBound::Unspecified,
        cost: PlanScore {
            candidate_density: 0,
            verification_cost: 0,
            verification_distance: 0,
            setup_cost: 0,
            capture_cost: 0,
            anchor_bonus: 0,
            start_discovery_cost: 0,
            early_termination_credit: 0,
            direction_penalty: 0,
            match_density_cost: 0,
            capture_publication_cost: 0,
            copied_output_cost: 0,
            separator_traversal_cost: 0,
            replacement_expansion_cost: 0,
            limit_credit: 0,
            stream_state_cost: 0,
            total: 0,
        },
        work: WorkEquation {
            calibration: WorkCalibration::Uncalibrated,
            comparison_bias: 0,
            setup_cost: 0,
            expected_per_byte: 0,
            scan_work: 0,
            sparse_scan_work: None,
            sparse_setup_cost: None,
            density_scale: 1,
            expected_candidates: 0,
            adversarial_candidates: 0,
            verifier_work: 0,
            restart_work: 0,
            automaton_width: 0,
            expected_matches: 0,
            adversarial_matches: 0,
            match_publication_cost: 0,
            capture_cost: 0,
            capture_publication_cost: 0,
            operation_work: 0,
            early_termination_credit: 0,
            limit_credit: 0,
            worst_case_per_byte: None,
            restart_factor: 1,
        },
        priority: u32::MAX,
    };

    pub(super) fn new(opts: &EmitContext) -> Self {
        Self {
            specs: [Self::VACANT; MAX_PRIMARY_FAMILIES],
            bodies: [const { None }; MAX_PRIMARY_FAMILIES],
            offered: 0,
            backend: super::super::facts::selected_backend(opts.required_facts.selected.fact()),
            cost: opts.required_facts.selection,
        }
    }

    /// Offer a family that lowers through the pattern's own selected plan.
    pub(super) fn offer(&mut self, body: PrimaryBody, root: &Node, opts: &EmitContext) {
        let backend = self.backend;
        let complexity = body.complexity(root, opts);
        self.offer_backend(body, backend, complexity, opts);
    }

    /// Offer a family that names its own backend and proven work bound.
    pub(super) fn offer_backend(
        &mut self,
        body: PrimaryBody,
        backend: PlanBackend,
        complexity: ComplexityBound,
        opts: &EmitContext,
    ) {
        self.offer_candidate(body, backend, complexity, self.cost, opts);
    }

    /// Offer a family with its own independently calibrated cost.
    pub(super) fn offer_candidate(
        &mut self,
        body: PrimaryBody,
        backend: PlanBackend,
        complexity: ComplexityBound,
        cost: PlanScore,
        opts: &EmitContext,
    ) {
        let priority = u32::try_from(self.offered).unwrap_or(u32::MAX);
        let mut plan = super::super::facts::operation_plans(
            opts.required_facts.selected.fact(),
            opts.pattern_facts.requirements(opts.semantic_profile),
            opts.push.is_some(),
        )
        .find;
        plan.backend = backend;
        plan.lowering = backend.lowering();
        let work = body.work_equation(PlanCandidate::new(plan, complexity, cost).work_equation());
        self.specs[self.offered] = PrimaryCandidateSpec {
            backend,
            complexity,
            cost,
            work,
            priority,
        };
        self.bodies[self.offered] = Some(body);
        self.offered += 1;
    }

    /// Every offer made, in offer order.
    pub(super) fn offers(&self) -> &[PrimaryCandidateSpec] {
        &self.specs[..self.offered]
    }

    pub(super) fn retain_uncalibrated_winner(&mut self) {
        let specialized = self.bodies[..self.offered].iter().position(|body| {
            matches!(
                body,
                Some(
                    PrimaryBody::StaticCps
                        | PrimaryBody::NumericTokenAlternation(_)
                        | PrimaryBody::CapturedLiteralSet(_)
                        | PrimaryBody::LazyAnySuffix(..)
                        | PrimaryBody::UnicodeWordRuns { .. }
                        | PrimaryBody::UnicodePairRun { .. }
                        | PrimaryBody::PositionalClassSpan
                        | PrimaryBody::ClassRun(_)
                        | PrimaryBody::WordPunctuationRuns(_)
                        | PrimaryBody::WordSpaceLiteral(_)
                        | PrimaryBody::TemplatePlaceholder(_)
                        | PrimaryBody::ClassRunSuffix(_)
                        | PrimaryBody::DelimitedPunctuation(_)
                        | PrimaryBody::WordEndingLiteral(_)
                        | PrimaryBody::GreedyAny(_)
                        | PrimaryBody::GreedyAnyLiteralLine(_)
                        | PrimaryBody::WhitespaceDelimiter(_)
                        | PrimaryBody::FoldedPrefix(_)
                        | PrimaryBody::LiteralRun(_)
                        | PrimaryBody::BoundaryClassRun(_)
                        | PrimaryBody::EndPrefixedCapturedClassRun(_)
                        | PrimaryBody::EndCapturedWordRecord(_)
                        | PrimaryBody::EndDescriptionRecord(_)
                        | PrimaryBody::OptionalPath(_)
                        | PrimaryBody::AnchoredPrefixWord(_)
                        | PrimaryBody::ClassSegments(_)
                        | PrimaryBody::AnchoredClassSegments(_)
                        | PrimaryBody::AnchoredSegmentedWord(_)
                        | PrimaryBody::ExactLiteral(_)
                        | PrimaryBody::CiExactLiteral
                        | PrimaryBody::LiteralSet(_)
                        | PrimaryBody::ShiftAnd(_)
                )
            )
        });
        let onepass = self.bodies[..self.offered]
            .iter()
            .position(|body| matches!(body, Some(PrimaryBody::OnePass)));
        let protected_precedence = specialized.or(onepass);
        let Some(winner) = protected_precedence.or_else(|| {
            self.specs[..self.offered]
                .iter()
                .enumerate()
                .min_by_key(|(_, candidate)| (candidate.cost.total, candidate.priority))
                .map(|(index, _)| index)
        }) else {
            return;
        };
        let winner_work = self.specs[winner].work;
        for (index, alternative) in self.specs[..self.offered].iter_mut().enumerate() {
            if index == winner {
                continue;
            }
            // Mirrors `CountPortfolio::retain_uncalibrated_winner`: once both
            // sides of a comparison carry a genuine, held-out-validated fit
            // rather than a shared lowering-derived default, their measured
            // curves are real evidence and may cross freely. Until then, bias
            // the alternative across every band and density curve so no
            // unmeasured candidate can out-rank the established winner by
            // construction alone.
            if winner_work.calibration == WorkCalibration::MeasuredHeldOut
                && alternative.work.calibration == WorkCalibration::MeasuredHeldOut
            {
                continue;
            }
            let mut required_bias = 0;
            for len in [SHORT_BAND_MAX_LEN, MEDIUM_BAND_MAX_LEN, LONG_BAND_PROBE_LEN] {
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
}
