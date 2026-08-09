//! The primary matcher's candidate portfolio (P7).
//!
//! [`super::count`] is the count operation's version of this; this module is
//! the same shape for the matcher every other public operation shares --
//! `find`, `is_match`, `captures`, `split`, `replace`. Every family
//! `crate::emit::regex` can lower a whole matcher through (the prefilter
//! shapes, the literal and literal-set scanners, the bit-parallel automaton,
//! the eager table, the reverse walk, and the general emitter beneath them
//! all) offers a [`PrimaryCandidateSpec`] -- a plan, a proven work bound, a
//! cost and a tie-break rank -- and [`select_primary_plan`] compares the
//! complete set before anything is lowered.
//!
//! What that replaced is a first-present `if`/`else let` chain over branches
//! that each *emitted their own token body* and returned it: a chain cannot
//! say why a family lost, cannot compare two complete algorithms, and lets
//! the position a recognizer happens to sit at decide the matcher. Here the
//! recognizers only produce descriptors; [`crate::emit::regex`]'s
//! `PrimaryBody` is the owned lowering half, and exactly one of them is
//! lowered.
//!
//! # Why the migrated families tie on cost
//!
//! Every family is offered at the same authoritative required candidate's
//! score, because that is the fact they all scan from --
//! `RequiredFacts::selection`, the score `CodegenFacts::score` reports. Their
//! cost terms are therefore equal by construction and
//! [`PrimaryCandidateSpec::priority`] -- the rank the emitter offers them in
//! -- decides between them, which is what makes replacing the chain
//! behavior-preserving rather than a silent re-selection of the whole corpus.
//! The two families that do *not* take that on faith -- the eager table and
//! the reverse walk -- carry their own comparison in their offer
//! precondition (`dfa_beats_the_alternative` and
//! `PlanCandidate::cost` against the same selection score), so a cheaper
//! candidate still overtakes them; as the remaining families gain
//! individually calibrated costs, the same selector ranks them with no
//! further structural change.
//!
//! # What this selector deliberately does not do
//!
//! It states no complexity floor. The primary matcher's floor is
//! `crate::emit::regex`'s `bounded_floor`, which runs *after* selection on
//! purpose: the chain's whole job is to find something better than the
//! bounded floor, so it has to be allowed to finish before the floor asks
//! whether it did, and the floor's own admissions (a memo table, a bounded
//! match width, a haystack-size band, a content prefilter standing between
//! the haystack and the backtracker) are not visible from a candidate's
//! declared bound alone. Duplicating a weaker version of that test here
//! would let a table walk displace a working prefilter, which is exactly the
//! regression `emitted_cps_is_bounded` documents.

use super::candidate::{
    BackendAttempt, BackendDecline, BackendPortfolio, ComplexityBound, WorkEquation,
};
use super::cost::PlanScore;
use super::ir::PlanBackend;

/// One primary-matcher family's complete offer, before anything is lowered.
///
/// The offer is the backend, the bound, the cost and the rank -- not a whole
/// [`OperationPlan`]. The backend is the key the reported portfolio records
/// this attempt under, and it is the only part of a plan selection reads;
/// deriving every operation's plan for a family that has not won yet is work
/// a loser would pay for and nothing would read. The winner's plans are built
/// once, from its own candidate, by the route that lowers it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PrimaryCandidateSpec {
    /// The backend this family lowers through, which is the key the reported
    /// portfolio records this attempt under.
    pub(crate) backend: PlanBackend,
    /// The structural work bound this family proves, or
    /// [`ComplexityBound::Unspecified`] for one whose bound nothing has
    /// modelled yet.
    pub(crate) complexity: ComplexityBound,
    /// The calibrated cost this family is compared at; see the module docs on
    /// why the migrated families tie.
    pub(crate) cost: PlanScore,
    /// Lowering-derived total-work curve used for family comparison.
    pub(crate) work: WorkEquation,
    /// The emitter's own offer rank; lower wins an exact cost tie.
    pub(crate) priority: u32,
}

/// The most distinct backends [`PrimarySelection`] carries declines for.
///
/// The record is keyed by backend and the offered families name only three
/// distinct plans between them -- the shared plan the pattern's own selected
/// candidate implies, the eager table's, and the reverse walk's -- one of
/// which is the winner's own, so two entries are what a selection can
/// actually produce. An overflow is dropped rather than grown, exactly as
/// [`BackendPortfolio`] truncates, and the record stays small enough to be
/// copied through the `CodegenFacts`-building path it feeds.
const MAX_PRIMARY_DECLINES: usize = 3;

/// One family's refusal: the backend it would have lowered through, why it
/// was not used, and the bound it would have run at.
///
/// Not a [`BackendAttempt`] directly, because an attempt carries a whole
/// [`PlanScore`] for the eligible case that a decline never has, and this
/// record is copied through several `CodegenFacts`-building functions.
#[derive(Clone, Copy, Debug)]
struct PrimaryDecline {
    backend: PlanBackend,
    reason: BackendDecline,
    complexity: ComplexityBound,
}

/// Every family that lost, ready to be recorded against whichever portfolio
/// the winning route builds.
///
/// Carried out of selection rather than recorded into a portfolio here,
/// because the winner's own portfolio is built by the route that lowers it
/// (the cross-backend record `crate::emit::regex`'s
/// `primary_backend_portfolio` produces, which prices the alternative
/// *backends* from their own candidates). Merging the two is what gives one
/// record naming both.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct PrimaryDeclines {
    declines: [Option<PrimaryDecline>; MAX_PRIMARY_DECLINES],
    count: usize,
}

impl PrimaryDeclines {
    pub(crate) fn push_structural(
        &mut self,
        backend: PlanBackend,
        reason: BackendDecline,
        complexity: ComplexityBound,
    ) {
        self.push(PrimaryDecline {
            backend,
            reason,
            complexity,
        });
    }

    /// Record one refusal, unless this backend is already named.
    ///
    /// Several families lower through one backend -- every prefilter-driven
    /// family is a `Cps` validator behind a different candidate stream -- and
    /// one entry per backend is what the portfolio can hold, so the
    /// highest-ranked family to name a backend is the one that speaks for it.
    fn push(&mut self, decline: PrimaryDecline) {
        if self.count == MAX_PRIMARY_DECLINES
            || self.declines[..self.count]
                .iter()
                .flatten()
                .any(|recorded| recorded.backend == decline.backend)
        {
            return;
        }
        self.declines[self.count] = Some(decline);
        self.count += 1;
    }

    /// Record every decline this selection produced against `portfolio`,
    /// leaving any backend the portfolio already describes alone: an attempt
    /// the winning route priced from that backend's own candidate says
    /// strictly more than "a family that would have lowered through it lost".
    pub(crate) fn record_into(&self, portfolio: &mut BackendPortfolio) {
        for decline in self.declines[..self.count].iter().flatten() {
            portfolio.push_if_absent(BackendAttempt {
                backend: decline.backend,
                outcome: Err(decline.reason),
                complexity: decline.complexity,
            });
        }
    }
}

/// The primary matcher's selection: what won, and what lost.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PrimarySelection {
    /// The index of the winner in the offered slice.
    pub(crate) winner: usize,
    /// Every losing family, with a structured reason.
    pub(crate) declines: PrimaryDeclines,
}

/// Compare every offered primary family and select the winner.
///
/// Ranked by cost, then by the offer rank an exact tie is broken with. A
/// losing family reports [`BackendDecline::NotCompetitive`], which is what it
/// is: it applied to the pattern (a family whose structural precondition
/// failed is never offered at all) and a candidate that was not more
/// expensive answered it.
///
/// Returns `None` for an empty portfolio, which a caller that always offers
/// the general emitter beneath its specialized families cannot produce.
pub(crate) fn select_primary_plan(candidates: &[PrimaryCandidateSpec]) -> Option<PrimarySelection> {
    let winner = candidates
        .iter()
        .enumerate()
        .min_by_key(|(_, candidate)| {
            (
                candidate
                    .work
                    .expected_total(super::regime::LONG_BAND_PROBE_LEN),
                candidate.priority,
            )
        })
        .map(|(index, _)| index)?;
    let mut declines = PrimaryDeclines::default();
    for (index, candidate) in candidates.iter().enumerate() {
        if index == winner || candidate.backend == candidates[winner].backend {
            continue;
        }
        declines.push(PrimaryDecline {
            backend: candidate.backend,
            reason: BackendDecline::NotCompetitive,
            complexity: candidate.complexity,
        });
    }
    Some(PrimarySelection { winner, declines })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::emit::plan::{CapturePlan, OperationPlan, PlanCandidate, PlanRequirements};

    fn candidate(backend: PlanBackend, total: u64, priority: u32) -> PrimaryCandidateSpec {
        let cost = PlanScore {
            total,
            ..PlanScore::default()
        };
        let mut work = PlanCandidate::new(
            OperationPlan::cps(PlanRequirements::default(), CapturePlan::Erased),
            ComplexityBound::LinearBytes,
            cost,
        )
        .work_equation();
        work.setup_cost = u32::try_from(total).unwrap_or(u32::MAX);
        PrimaryCandidateSpec {
            backend,
            complexity: ComplexityBound::LinearBytes,
            cost,
            work,
            priority,
        }
    }

    #[test]
    fn an_exact_cost_tie_is_decided_by_the_offer_rank_alone() {
        // The property that makes replacing the emitter's first-present chain
        // behavior-preserving: equal-cost families are selected in offer
        // order, which is the order the chain tried them in.
        let selection = select_primary_plan(&[
            candidate(PlanBackend::Literal, 10, 0),
            candidate(PlanBackend::ShiftAnd, 10, 1),
            candidate(PlanBackend::Cps, 10, 2),
        ])
        .expect("a non-empty portfolio always selects");
        assert_eq!(selection.winner, 0);
    }

    #[test]
    fn a_cheaper_candidate_overtakes_an_earlier_offer() {
        let selection = select_primary_plan(&[
            candidate(PlanBackend::Cps, 10, 0),
            candidate(PlanBackend::Reverse, 3, 1),
        ])
        .expect("a non-empty portfolio always selects");
        assert_eq!(selection.winner, 1);
    }

    #[test]
    fn every_losing_family_is_reported_with_a_structured_reason() {
        let selection = select_primary_plan(&[
            candidate(PlanBackend::Literal, 10, 0),
            candidate(PlanBackend::ShiftAnd, 10, 1),
            candidate(PlanBackend::Cps, 10, 2),
        ])
        .expect("a non-empty portfolio always selects");
        let mut portfolio =
            BackendPortfolio::unconditional(PlanBackend::Literal, PlanScore::default());
        selection.declines.record_into(&mut portfolio);
        assert_eq!(
            portfolio.decline_reason(PlanBackend::ShiftAnd),
            Some(BackendDecline::NotCompetitive)
        );
        assert_eq!(
            portfolio.decline_reason(PlanBackend::Cps),
            Some(BackendDecline::NotCompetitive)
        );
        assert_eq!(portfolio.decline_reason(PlanBackend::Literal), None);
    }

    #[test]
    fn a_backend_the_winner_already_names_is_not_declined_beside_it() {
        // Several families lower through one backend -- every prefilter-driven
        // family is a `Cps` validator behind a different candidate stream --
        // and the record is keyed by backend, so a loser must not contradict
        // the winner's own entry.
        let selection = select_primary_plan(&[
            candidate(PlanBackend::Cps, 10, 0),
            candidate(PlanBackend::Cps, 10, 1),
        ])
        .expect("a non-empty portfolio always selects");
        assert_eq!(selection.winner, 0);
        let mut portfolio = BackendPortfolio::unconditional(PlanBackend::Cps, PlanScore::default());
        selection.declines.record_into(&mut portfolio);
        assert_eq!(portfolio.decline_reason(PlanBackend::Cps), None);
        assert_eq!(portfolio.iter().count(), 1);
    }

    #[test]
    fn several_losers_sharing_one_backend_are_recorded_once() {
        // The record is keyed by backend, and a fixed-capacity record that
        // let duplicates in would push the genuinely distinct backends
        // (the eager table, the reverse walk) out of it.
        let selection = select_primary_plan(&[
            candidate(PlanBackend::Literal, 10, 0),
            candidate(PlanBackend::Cps, 10, 1),
            candidate(PlanBackend::Cps, 10, 2),
            candidate(PlanBackend::Reverse, 10, 3),
        ])
        .expect("a non-empty portfolio always selects");
        let mut portfolio =
            BackendPortfolio::unconditional(PlanBackend::Literal, PlanScore::default());
        selection.declines.record_into(&mut portfolio);
        assert_eq!(portfolio.iter().count(), 3);
        assert_eq!(
            portfolio.decline_reason(PlanBackend::Cps),
            Some(BackendDecline::NotCompetitive)
        );
        assert_eq!(
            portfolio.decline_reason(PlanBackend::Reverse),
            Some(BackendDecline::NotCompetitive)
        );
    }

    #[test]
    fn an_empty_portfolio_selects_nothing() {
        assert!(select_primary_plan(&[]).is_none());
    }
}
