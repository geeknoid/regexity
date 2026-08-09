//! Backend-neutral candidate selection.

use super::candidate::ComplexityBound;
use super::ir::{
    AdvancePlan, AnchorPlan, CandidateSource, CapturePlan, CountKernel, FallbackPlan, MatchExtent,
    OperationPlan, PlanBackend, PlanRequirements, RequiredFact, ValidatorPlan,
};

/// Backend-neutral semantics attached to one authoritative count lowering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CountPlanSpec {
    backend: PlanBackend,
    candidate: CandidateSource,
    validator: ValidatorPlan,
    extent: MatchExtent,
    advance: AdvancePlan,
    anchor: AnchorPlan,
    fallback: FallbackPlan,
    complexity: Option<ComplexityBound>,
    required: Option<RequiredFact>,
}

impl CountPlanSpec {
    pub(crate) const fn backend(self) -> PlanBackend {
        self.backend
    }

    pub(crate) const fn forward(kernel: CountKernel) -> Self {
        Self {
            backend: PlanBackend::CountKernel(kernel),
            candidate: CandidateSource::EveryPosition,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn linear_forward(kernel: CountKernel) -> Self {
        Self {
            complexity: Some(ComplexityBound::LinearBytes),
            ..Self::forward(kernel)
        }
    }

    pub(crate) const fn literal(kernel: CountKernel, set: bool) -> Self {
        Self {
            backend: PlanBackend::CountKernel(kernel),
            candidate: if set {
                CandidateSource::LiteralSet
            } else {
                CandidateSource::Literal
            },
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Candidate,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn literal_validated(kernel: CountKernel, set: bool) -> Self {
        Self {
            extent: MatchExtent::Validator,
            ..Self::literal(kernel, set)
        }
    }

    pub(crate) const fn linear_literal_validated(kernel: CountKernel, set: bool) -> Self {
        Self {
            complexity: Some(ComplexityBound::LinearBytes),
            ..Self::literal_validated(kernel, set)
        }
    }

    pub(crate) const fn linear_literal_confirmed(
        kernel: CountKernel,
        required: RequiredFact,
    ) -> Self {
        Self {
            validator: ValidatorPlan::ConfirmedPrefix,
            required: Some(required),
            ..Self::linear_literal_validated(kernel, false)
        }
    }

    pub(crate) const fn class(kernel: CountKernel) -> Self {
        Self {
            backend: PlanBackend::CountKernel(kernel),
            candidate: CandidateSource::CharacterClass,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn linear_class(kernel: CountKernel) -> Self {
        Self {
            complexity: Some(ComplexityBound::LinearBytes),
            ..Self::class(kernel)
        }
    }

    pub(crate) const fn anchored(kernel: CountKernel) -> Self {
        Self {
            backend: PlanBackend::CountKernel(kernel),
            candidate: CandidateSource::Beginning,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::SingleResult,
            anchor: AnchorPlan::Beginning,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn end_anchored(kernel: CountKernel, anchor: AnchorPlan) -> Self {
        Self {
            backend: PlanBackend::CountKernel(kernel),
            candidate: CandidateSource::ReverseRequiredAtom,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::SingleResult,
            anchor,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn linear_end_anchored(kernel: CountKernel, anchor: AnchorPlan) -> Self {
        Self {
            complexity: Some(ComplexityBound::LinearBytes),
            ..Self::end_anchored(kernel, anchor)
        }
    }

    pub(crate) const fn line_starts(kernel: CountKernel) -> Self {
        Self {
            backend: PlanBackend::CountKernel(kernel),
            candidate: CandidateSource::LineStarts,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::LineStart,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn reverse(kernel: CountKernel) -> Self {
        Self {
            backend: PlanBackend::CountKernel(kernel),
            candidate: CandidateSource::ReverseRequiredAtom,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::NonOverlappingReverse,
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn end_reverse(kernel: CountKernel, anchor: AnchorPlan) -> Self {
        Self {
            backend: PlanBackend::CountKernel(kernel),
            candidate: CandidateSource::ReverseRequiredAtom,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Candidate,
            advance: AdvancePlan::SingleResult,
            anchor,
            fallback: FallbackPlan::None,
            complexity: Some(ComplexityBound::LinearBytes),
            required: None,
        }
    }

    pub(crate) const fn span() -> Self {
        Self {
            backend: PlanBackend::Span,
            candidate: CandidateSource::EveryPosition,
            validator: ValidatorPlan::SpanThenCaptures,
            extent: MatchExtent::Candidate,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn cps(reverse: bool) -> Self {
        Self {
            backend: PlanBackend::Cps,
            candidate: CandidateSource::EveryPosition,
            validator: ValidatorPlan::Ast,
            extent: MatchExtent::Validator,
            advance: if reverse {
                AdvancePlan::NonOverlappingReverse
            } else {
                AdvancePlan::NonOverlappingForward
            },
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn cps_literal(required: RequiredFact) -> Self {
        Self {
            candidate: CandidateSource::Literal,
            required: Some(required),
            ..Self::cps(false)
        }
    }

    pub(crate) const fn branch_candidates() -> Self {
        Self {
            backend: PlanBackend::BranchCandidates,
            candidate: CandidateSource::BranchCandidates,
            validator: ValidatorPlan::Ast,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn dfa() -> Self {
        Self {
            backend: PlanBackend::Dfa,
            candidate: CandidateSource::Automaton,
            validator: ValidatorPlan::Exact,
            extent: MatchExtent::Candidate,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn dfa_validated() -> Self {
        Self {
            fallback: FallbackPlan::CpsValidator,
            ..Self::dfa()
        }
    }

    pub(crate) const fn not_generated() -> Self {
        Self {
            backend: PlanBackend::NotGenerated,
            candidate: CandidateSource::EveryPosition,
            validator: ValidatorPlan::Ast,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            fallback: FallbackPlan::None,
            complexity: None,
            required: None,
        }
    }

    pub(crate) const fn bounded_generic(max_validation_bytes: u32) -> Self {
        Self {
            complexity: Some(ComplexityBound::LinearWithRestart {
                max_validation_bytes: Some(max_validation_bytes),
                max_candidates: None,
            }),
            ..Self::not_generated()
        }
    }

    #[cfg(test)]
    pub(crate) const fn operation(self, requirements: PlanRequirements) -> OperationPlan {
        self.operation_with_required(
            requirements,
            RequiredFact::from_plan(self.candidate, self.validator, self.anchor),
        )
    }

    /// The structural work bound this descriptor proves, independent of the
    /// haystack it is given (P12).
    ///
    /// Derived from the descriptor itself rather than declared per family, so
    /// two families sharing a lowering shape cannot claim different bounds.
    /// The three shapes are: a proven direct single attempt over the haystack,
    /// a scan whose hits *are*
    /// the matches
    /// ([`MatchExtent::Candidate`], no per-hit verification), and a scan whose
    /// hits are retried through a validator -- the restart factor P10 requires
    /// be priced rather than folded into a per-position linear claim.
    /// [`AdvancePlan::SingleResult`] alone is not a work proof: the generic
    /// end-anchored count calls the ordinary runtime matcher once, and that
    /// one call may itself backtrack. Direct end kernels opt into their known
    /// linear bound through [`Self::linear_end_anchored`]; matcher-backed
    /// callers supply the matcher-specific bound to the portfolio.
    /// Repeated DFA searches can reread a failed higher-priority tail after
    /// accepting a short or empty match, so they also carry a restart factor.
    ///
    /// `max_validation_bytes` is the caller's proof, if it has one, that a
    /// single retried attempt cannot read the whole haystack (a statically
    /// bounded pattern width; see `crate::emit::count`'s portfolio, which
    /// derives it once per pattern). The descriptor itself carries no width,
    /// so without that proof the restart shape is the honest quadratic
    /// [`ComplexityBound::LinearWithRestart`] with neither factor bounded --
    /// not a per-byte guarantee it cannot make.
    ///
    /// [`PlanBackend::Cps`] is deliberately the pessimistic answer here: the
    /// real bound needs the pattern's ambiguity shape, which this descriptor
    /// does not carry. A caller holding the tree overrides it with
    /// [`CpsWorkBound`](super::cps_bound::CpsWorkBound)'s answer.
    pub(crate) const fn complexity_bound(
        self,
        max_validation_bytes: Option<u32>,
    ) -> ComplexityBound {
        if let Some(complexity) = self.complexity {
            return complexity;
        }
        match self.backend {
            PlanBackend::Cps => ComplexityBound::Backtracking,
            PlanBackend::Dfa => ComplexityBound::LinearWithRestart {
                max_validation_bytes,
                max_candidates: None,
            },
            PlanBackend::CountKernel(CountKernel::EndAnchored) => ComplexityBound::Unspecified,
            PlanBackend::NotGenerated => ComplexityBound::Unspecified,
            _ => match (self.advance, self.candidate, self.extent) {
                (_, CandidateSource::Automaton | CandidateSource::Beginning, _)
                | (_, _, MatchExtent::Candidate | MatchExtent::FirstAccept) => {
                    ComplexityBound::LinearBytes
                }
                _ => ComplexityBound::LinearWithRestart {
                    max_validation_bytes,
                    max_candidates: None,
                },
            },
        }
    }

    pub(crate) const fn operation_with_required(
        self,
        requirements: PlanRequirements,
        primary: RequiredFact,
    ) -> OperationPlan {
        let synthesized = RequiredFact::from_plan(self.candidate, self.validator, self.anchor);
        let primary = match self.required {
            Some(required) => required,
            None => primary,
        };
        let required = if Self::candidate_fact_compatible(self.candidate, self.anchor, primary) {
            RequiredFact {
                position: synthesized.position,
                exactness: synthesized.exactness,
                direction: synthesized.direction,
                candidate_advance: synthesized.candidate_advance,
                ..primary
            }
        } else {
            synthesized
        };
        OperationPlan {
            candidate: self.candidate,
            validator: self.validator,
            extent: self.extent,
            advance: self.advance,
            anchor: self.anchor,
            captures: CapturePlan::Erased,
            backend: self.backend,
            lowering: self.backend.lowering(),
            required,
            fallback: self.fallback,
            requirements,
        }
    }

    const fn candidate_fact_compatible(
        candidate: CandidateSource,
        anchor: AnchorPlan,
        primary: RequiredFact,
    ) -> bool {
        if !matches!(anchor, AnchorPlan::Unanchored)
            && !matches!(
                (anchor, primary.position),
                (
                    AnchorPlan::Beginning,
                    super::ir::RequiredPosition::Beginning
                ) | (
                    AnchorPlan::LineStart,
                    super::ir::RequiredPosition::LineStart
                ) | (AnchorPlan::End, super::ir::RequiredPosition::End)
                    | (AnchorPlan::EndZ, super::ir::RequiredPosition::EndZ)
            )
        {
            return false;
        }
        matches!(
            (candidate, primary.content),
            (
                CandidateSource::Literal,
                super::ir::RequiredContent::Literal { .. }
            ) | (
                CandidateSource::LiteralSet,
                super::ir::RequiredContent::LiteralSet { .. }
                    | super::ir::RequiredContent::ShiftAnd
            ) | (
                CandidateSource::BranchCandidates,
                super::ir::RequiredContent::BranchCandidates { .. }
            ) | (
                CandidateSource::CharacterClass,
                super::ir::RequiredContent::Class { .. }
                    | super::ir::RequiredContent::ClassPair { .. }
            ) | (
                CandidateSource::Automaton,
                super::ir::RequiredContent::Automaton
            ) | (
                CandidateSource::ReverseRequiredAtom,
                super::ir::RequiredContent::Literal { .. }
                    | super::ir::RequiredContent::LiteralSet { .. }
                    | super::ir::RequiredContent::Class { .. }
                    | super::ir::RequiredContent::ClassPair { .. }
            ) | (CandidateSource::EveryPosition, _)
        )
    }
}

/// Selected presence and component-verification plans for one regex-set member.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SetMemberPlans {
    pub(crate) presence: OperationPlan,
    pub(crate) verification: OperationPlan,
}

/// Structural set-member candidates before backend selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SetSelectionInput {
    pub(crate) pure_literal: bool,
    pub(crate) leading_literal: bool,
    pub(crate) pure_case_compatible: bool,
    pub(crate) required: RequiredFact,
}

pub(crate) fn select_set_member_plans(
    input: SetSelectionInput,
    requirements: PlanRequirements,
) -> SetMemberPlans {
    let fallback = OperationPlan {
        required: input.required,
        ..OperationPlan::cps(requirements, CapturePlan::Erased)
    };
    if input.pure_literal && input.pure_case_compatible {
        let exact = OperationPlan {
            candidate: CandidateSource::SetPresence,
            validator: ValidatorPlan::Exact,
            backend: PlanBackend::SetPrefilter,
            lowering: PlanBackend::SetPrefilter.lowering(),
            ..fallback
        };
        SetMemberPlans {
            presence: exact,
            verification: exact,
        }
    } else if input.leading_literal {
        SetMemberPlans {
            presence: OperationPlan {
                candidate: CandidateSource::SetPresence,
                validator: ValidatorPlan::ConfirmedPrefix,
                backend: PlanBackend::SetPrefilter,
                lowering: PlanBackend::SetPrefilter.lowering(),
                ..fallback
            },
            verification: OperationPlan {
                validator: ValidatorPlan::SetComponent,
                ..fallback
            },
        }
    } else {
        SetMemberPlans {
            presence: fallback,
            verification: OperationPlan {
                validator: ValidatorPlan::SetComponent,
                ..fallback
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emit::plan::LoweringMode;

    #[test]
    fn count_specs_report_truthful_search_and_advance_semantics() {
        let requirements = PlanRequirements::default();
        let anchored = CountPlanSpec::anchored(CountKernel::Anchored).operation(requirements);
        assert_eq!(anchored.candidate, CandidateSource::Beginning);
        assert_eq!(anchored.advance, AdvancePlan::SingleResult);

        let end = CountPlanSpec::end_anchored(CountKernel::EndAnchored, AnchorPlan::EndZ)
            .operation(requirements);
        assert_eq!(end.candidate, CandidateSource::ReverseRequiredAtom);
        assert_eq!(end.advance, AdvancePlan::SingleResult);
        assert_eq!(
            CountPlanSpec::end_anchored(CountKernel::EndAnchored, AnchorPlan::EndZ)
                .complexity_bound(None),
            ComplexityBound::Unspecified
        );
        assert_eq!(
            CountPlanSpec::linear_end_anchored(CountKernel::EndAnchored, AnchorPlan::EndZ)
                .complexity_bound(None),
            ComplexityBound::LinearBytes
        );

        let reverse = CountPlanSpec::reverse(CountKernel::Reverse).operation(PlanRequirements {
            reverse: true,
            ..requirements
        });
        assert_eq!(reverse.advance, AdvancePlan::NonOverlappingReverse);

        let literal =
            CountPlanSpec::literal(CountKernel::ExactLiteral, false).operation(requirements);
        assert_eq!(literal.candidate, CandidateSource::Literal);
        assert_eq!(literal.extent, MatchExtent::Candidate);
        assert_eq!(literal.lowering, LoweringMode::RuntimeKernel);
        assert_eq!(
            CountPlanSpec::linear_literal_validated(CountKernel::Record, false)
                .complexity_bound(None),
            ComplexityBound::LinearBytes
        );

        let class = CountPlanSpec::class(CountKernel::ClassRun).operation(requirements);
        assert_eq!(class.candidate, CandidateSource::CharacterClass);
        assert_eq!(class.lowering, LoweringMode::RuntimeKernel);

        let record = CountPlanSpec::forward(CountKernel::Record).operation(requirements);
        assert_eq!(record.lowering, LoweringMode::RuntimeDescriptor);

        let line = CountPlanSpec::line_starts(CountKernel::Record).operation(requirements);
        assert_eq!(line.candidate, CandidateSource::LineStarts);
        assert_eq!(line.anchor, AnchorPlan::LineStart);

        let span = CountPlanSpec::span().operation(requirements);
        assert_eq!(span.extent, MatchExtent::Candidate);
        assert_eq!(span.backend, PlanBackend::Span);

        let dfa = CountPlanSpec::dfa().operation(requirements);
        assert_eq!(dfa.candidate, CandidateSource::Automaton);
        assert_eq!(dfa.backend, PlanBackend::Dfa);
        assert_eq!(
            CountPlanSpec::dfa().complexity_bound(None),
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: None,
                max_candidates: None,
            }
        );
        assert_eq!(
            CountPlanSpec::dfa().complexity_bound(Some(20)),
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: Some(20),
                max_candidates: None,
            }
        );
        assert_eq!(
            CountPlanSpec::dfa_validated()
                .operation(requirements)
                .fallback,
            FallbackPlan::CpsValidator
        );

        let cps = CountPlanSpec::cps(false).operation(requirements);
        assert_eq!(cps.validator, ValidatorPlan::Ast);
        assert_eq!(cps.backend, PlanBackend::Cps);
    }

    #[test]
    fn count_specs_preserve_compatible_authoritative_required_content() {
        let requirements = PlanRequirements::default();
        let literal_set = RequiredFact {
            content: super::super::RequiredContent::LiteralSet {
                alternatives: 73,
                min_bytes: 3,
            },
            folding: super::super::RequiredFolding::Ascii,
            exactness: super::super::RequiredExactness::Superset,
            estimated_density: 17,
            ..RequiredFact::UNFILTERED
        };
        let selected = CountPlanSpec::literal_validated(CountKernel::CapturedLiteralSet, true)
            .operation_with_required(requirements, literal_set);
        assert_eq!(selected.required.content, literal_set.content);
        assert_eq!(selected.required.folding, literal_set.folding);
        assert_eq!(selected.required.estimated_density, 17);

        let class = RequiredFact {
            content: super::super::RequiredContent::Class { ranges: 6, run: 1 },
            estimated_density: 900,
            ..RequiredFact::UNFILTERED
        };
        let selected = CountPlanSpec::class(CountKernel::NumericToken)
            .operation_with_required(requirements, class);
        assert_eq!(selected.required.content, class.content);
        assert_eq!(selected.required.estimated_density, 900);
    }

    #[test]
    fn cps_literal_count_uses_its_own_required_fact_not_the_primary_suffix() {
        let prefix = RequiredFact {
            position: super::super::RequiredPosition::Beginning,
            content: super::super::RequiredContent::Literal { bytes: 1 },
            estimated_density: 31,
            verification_cost: 1,
            ..RequiredFact::UNFILTERED
        };
        let primary = RequiredFact {
            position: super::super::RequiredPosition::Suffix,
            content: super::super::RequiredContent::LiteralSet {
                alternatives: 2,
                min_bytes: 6,
            },
            folding: super::super::RequiredFolding::Ascii,
            direction: super::super::RequiredDirection::Reverse,
            estimated_density: 7,
            verification_distance: 4,
            verification_cost: 6,
            ..RequiredFact::UNFILTERED
        };
        let spec = CountPlanSpec::cps_literal(prefix);
        let plan = spec.operation_with_required(PlanRequirements::default(), primary);
        assert_eq!(plan.candidate, CandidateSource::Literal);
        assert_eq!(plan.validator, ValidatorPlan::Ast);
        assert_eq!(plan.extent, MatchExtent::Validator);
        assert_eq!(plan.advance, AdvancePlan::NonOverlappingForward);
        assert_eq!(plan.backend, PlanBackend::Cps);
        assert_eq!(
            plan.required,
            RequiredFact {
                position: super::super::RequiredPosition::Anywhere,
                ..prefix
            }
        );
        assert_eq!(
            spec.complexity_bound(Some(64)),
            ComplexityBound::Backtracking
        );
        let generic =
            CountPlanSpec::cps(false).operation_with_required(PlanRequirements::default(), primary);
        assert_eq!(generic.required.content, primary.content);
        assert_eq!(
            generic.required.estimated_density,
            primary.estimated_density
        );
    }

    #[test]
    fn bounded_generic_count_names_its_bound_without_inventing_an_entry_point() {
        let spec = CountPlanSpec::bounded_generic(64);
        let plan = spec.operation(PlanRequirements::default());
        assert_eq!(plan.backend, PlanBackend::NotGenerated);
        assert_eq!(plan.validator, ValidatorPlan::Ast);
        assert_eq!(plan.advance, AdvancePlan::NonOverlappingForward);
        assert_eq!(
            spec.complexity_bound(None),
            ComplexityBound::LinearWithRestart {
                max_validation_bytes: Some(64),
                max_candidates: None,
            }
        );
        assert_eq!(
            CountPlanSpec::not_generated().complexity_bound(Some(64)),
            ComplexityBound::Unspecified
        );
    }

    #[test]
    fn confirmed_literal_count_uses_its_own_necessary_prefix_fact() {
        let prefix = RequiredFact {
            content: super::super::RequiredContent::Literal { bytes: 2 },
            estimated_density: 30,
            verification_cost: 1,
            ..RequiredFact::UNFILTERED
        };
        let primary = RequiredFact {
            content: super::super::RequiredContent::LiteralSet {
                alternatives: 2,
                min_bytes: 6,
            },
            folding: super::super::RequiredFolding::Unicode,
            direction: super::super::RequiredDirection::Reverse,
            ..RequiredFact::UNFILTERED
        };
        let spec = CountPlanSpec::linear_literal_confirmed(CountKernel::Record, prefix);
        let plan = spec.operation_with_required(PlanRequirements::default(), primary);
        assert_eq!(plan.backend, PlanBackend::CountKernel(CountKernel::Record));
        assert_eq!(plan.candidate, CandidateSource::Literal);
        assert_eq!(plan.validator, ValidatorPlan::ConfirmedPrefix);
        assert_eq!(plan.extent, MatchExtent::Validator);
        assert_eq!(plan.advance, AdvancePlan::NonOverlappingForward);
        assert_eq!(plan.required, prefix);
        assert_eq!(
            spec.complexity_bound(Some(64)),
            ComplexityBound::LinearBytes
        );
    }

    #[test]
    fn every_typed_count_kernel_round_trips_through_the_plan() {
        for kernel in [
            CountKernel::Deterministic,
            CountKernel::Anchored,
            CountKernel::EndAnchored,
            CountKernel::Reverse,
            CountKernel::ReverseAutomaton,
            CountKernel::Literal,
            CountKernel::LiteralSet,
            CountKernel::CommonPrefixClassSuffix,
            CountKernel::DisjointSuffixLiterals,
            CountKernel::OptionalPrefixLiterals,
            CountKernel::FoldedLiteralProbe,
            CountKernel::ExactLiteral,
            CountKernel::NumericToken,
            CountKernel::CapturedLiteralSet,
            CountKernel::LazySuffix,
            CountKernel::UnicodeWordRuns,
            CountKernel::UnicodePairRuns,
            CountKernel::ShiftAnd,
            CountKernel::ClassRun,
            CountKernel::Record,
        ] {
            assert_eq!(
                CountPlanSpec::forward(kernel)
                    .operation(PlanRequirements::default())
                    .backend,
                PlanBackend::CountKernel(kernel)
            );
        }
    }

    #[test]
    fn set_presence_and_verification_are_separate_plans() {
        let plans = select_set_member_plans(
            SetSelectionInput {
                pure_literal: false,
                leading_literal: true,
                pure_case_compatible: true,
                required: RequiredFact::UNFILTERED,
            },
            PlanRequirements::default(),
        );
        assert_eq!(plans.presence.backend, PlanBackend::SetPrefilter);
        assert_eq!(plans.verification.backend, PlanBackend::Cps);
    }

    #[test]
    fn set_selection_owns_casefold_demotion() {
        let plans = select_set_member_plans(
            SetSelectionInput {
                pure_literal: true,
                leading_literal: true,
                pure_case_compatible: false,
                required: RequiredFact::UNFILTERED,
            },
            PlanRequirements::default(),
        );
        assert_eq!(plans.presence.backend, PlanBackend::SetPrefilter);
        assert_eq!(plans.verification.backend, PlanBackend::Cps);
    }
}
