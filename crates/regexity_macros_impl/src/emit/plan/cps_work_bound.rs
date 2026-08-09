//! A static work bound for the continuation-passing backend (P14).
//!
//! `emit::analysis` already computes exactly the ambiguity-shape questions
//! P14 asks: [`has_unproven_general_loop`] refuses every unbounded general
//! loop whose body is not proven to offer a single answer per position (the
//! catastrophic-backtracking shape, which no chained-point count bounds), and
//! [`unbounded_ambiguity_exponent`] gives the polynomial degree a *bounded*
//! ambiguity shape drives an unmemoized backtracker to -- both derived and
//! justified at length in that module's own doc comments, which this module
//! does not re-argue. Two more close the shapes that reading ambiguity
//! *degree* alone cannot name: [`has_bounded_partition_ambiguity`] and
//! [`has_unproven_bounded_loop`] refuse a *finite* loop, repeated four or more
//! times, whose body can partition the same span combinatorially many ways --
//! by variable width or by a fixed-width choice, nullable ones included --
//! which is a nesting/candidate-count hazard rather than a chained-point one.
//!
//! What did not exist is a name for the *result* of asking those questions
//! together, as one static bound over haystack length, and an evaluator for
//! it. That is [`CpsWorkBound`]: the one place P13's
//! `work_bound(max_haystack_len)` requirement is answered for the CPS
//! backend, built from analysis this module reuses rather than duplicates.
//!
//! # Who consumes this
//!
//! Two callers, in the one direction the dependency runs. The primary
//! matcher's portfolio (`crate::emit::regex::primary_backend_portfolio` and
//! its `bounded_floor` safety net) and the count portfolio both report
//! [`Self::of`]'s answer as a real [`ComplexityBound`](super::ComplexityBound)
//! rather than [`Unspecified`](super::ComplexityBound::Unspecified), and
//! `bounded_floor` additionally gates *admission*, not just reporting, on the
//! same [`super::operation::ComplexityFloor`] the count operation already
//! refuses a bare polynomial degree under. The band planner in
//! [`super::regime`] then calls [`CpsWorkBound::work_bound`] with each
//! generated band's maximum haystack length, and admits a continuation-passing
//! candidate into that band only when the ceiling it returns is no worse than
//! the best proven alternative's worst case there. Nothing here knows a band
//! exists, which is what keeps the dependency one-way.

use super::ComplexityBound;
use crate::ast::{AnchorKind, Node};
use crate::emit::analysis::{
    anchored_to_start, has_bounded_partition_ambiguity, has_unproven_bounded_loop,
    has_unproven_general_loop, unbounded_ambiguity_exponent,
};

pub(crate) const CPS_STEP_LIMIT: u32 = 1_000_000;

/// Whether `root` contains stateful syntax that requires the CPS runtime's
/// explicit execution budget because the Pike floor cannot preserve it.
#[must_use]
pub(crate) fn requires_runtime_budget(root: &Node) -> bool {
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        match node {
            Node::Backreference { .. }
            | Node::SubroutineCall { .. }
            | Node::MatchStartReset
            | Node::BackreferenceConditional { .. }
            | Node::ExpressionConditional { .. }
            | Node::Lookaround { .. } => return true,
            Node::Anchor(AnchorKind::Start) => return true,
            Node::Concatenate(children) | Node::Alternate(children) => {
                pending.extend(children);
            }
            Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
                pending.push(child);
            }
            Node::Empty
            | Node::Nothing
            | Node::One(_)
            | Node::Notone(_)
            | Node::Set(_)
            | Node::Multi(_)
            | Node::SingleLoop { .. }
            | Node::Boundary(_)
            | Node::Anchor(_) => {}
        }
    }
    false
}

/// `root`'s continuation-passing work bound, derived from its ambiguity shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CpsWorkBound {
    /// No statically provable polynomial degree: `root` contains an unbounded
    /// general loop whose body is not proven to offer one answer per position
    /// -- the shape [`has_unproven_general_loop`] refuses (see that
    /// function's own docs, and note that it deliberately refuses more than
    /// [`has_ambiguous_general_loop`](crate::emit::analysis::has_ambiguous_general_loop)'s
    /// memoization question does: a *fixed-width* body with overlapping
    /// alternatives, such as `(?:(a.)|(.a))+`, re-enters at one position and
    /// still doubles its path count per iteration).
    Unbounded,
    /// Provably `O(haystack_len ^ degree)`. An *unanchored* search costs
    /// `O(n^2)` by walking every start position (degree two, the baseline for
    /// zero chained ambiguity points); a search [`anchored_to_start`] proves
    /// attempts exactly one position instead, so its own zero-ambiguity
    /// baseline is degree one -- genuinely linear, which is why
    /// [`bounded_floor`](crate::emit::regex::bounded_floor) admits it
    /// unconditionally rather than asking [`ComplexityFloor`](super::operation::ComplexityFloor)
    /// about a candidate that was never quadratic. Each additional chained
    /// ambiguity point [`unbounded_ambiguity_exponent`] counts compounds one
    /// further degree on top of either baseline, per that function's own
    /// exponent algebra.
    Polynomial {
        /// The proven degree; see the variant docs.
        degree: u32,
    },
}

impl CpsWorkBound {
    /// Failure memoization does not cache a single-unit loop's forward scan.
    pub(crate) fn memoization_bounds_restarts(root: &Node) -> bool {
        fn scans(node: &Node) -> (bool, bool) {
            match node {
                Node::SingleLoop { max, .. } => (*max == crate::ast::INFINITE, false),
                Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
                    scans(child)
                }
                Node::Concatenate(children) => {
                    let (mut contains, mut repeated, mut suffix) = (false, false, false);
                    for child in children.iter().rev() {
                        let (child_contains, child_repeated) = scans(child);
                        repeated |= child_repeated || (child_contains && suffix);
                        contains |= child_contains;
                        suffix |= !matches!(child, Node::Empty);
                    }
                    (contains, repeated)
                }
                Node::Alternate(children) => children.iter().map(scans).fold(
                    (false, false),
                    |(contains, repeated), (child_contains, child_repeated)| {
                        (contains || child_contains, repeated || child_repeated)
                    },
                ),
                _ => (false, false),
            }
        }
        anchored_to_start(root) || !scans(root).1
    }

    /// Derive `root`'s bound from its ambiguity shape.
    ///
    /// `root` should be the tree the CPS matcher actually emits from (after
    /// reduction), exactly as every other backend's eligibility analysis in
    /// this crate reads whichever tree it will lower.
    ///
    /// Three shapes report [`Self::Unbounded`], not one. An unbounded general
    /// loop not proven single-answer-per-position
    /// ([`has_unproven_general_loop`]) is the original catastrophic shape.
    /// P14 adds the two its coarser ambiguity-degree-only reading missed: a
    /// *finite* loop repeated four or more times whose body can partition the
    /// same span combinatorially many ways, whether by varying width
    /// ([`has_bounded_partition_ambiguity`]) or by offering more than one way
    /// to match a *fixed*-width body, nullable ones included
    /// ([`has_unproven_bounded_loop`]). Both are nesting/candidate-count
    /// hazards no polynomial degree can honestly name, so they are refused
    /// exactly like the unbounded shape rather than folded into the exponent.
    #[must_use]
    pub(crate) fn of(root: &Node) -> Self {
        Self::derive(root, None)
    }

    pub(crate) fn of_with_facts(root: &Node, facts: &super::facts::TreeFacts) -> Self {
        Self::derive(root, facts.ambiguity_analyzed.then_some(facts))
    }

    fn derive(root: &Node, facts: Option<&super::facts::TreeFacts>) -> Self {
        if has_unproven_general_loop(root)
            || facts.map_or_else(
                || has_bounded_partition_ambiguity(root),
                |facts| facts.has_bounded_partition_ambiguity,
            )
            || has_unproven_bounded_loop(root)
        {
            return Self::Unbounded;
        }
        let exponent = u32::try_from(facts.map_or_else(
            || unbounded_ambiguity_exponent(root),
            |facts| facts.ambiguity_exponent,
        ))
        .unwrap_or(u32::MAX);
        let baseline = if anchored_to_start(root) { 1 } else { 2 };
        Self::Polynomial {
            degree: exponent.saturating_add(1).max(baseline),
        }
    }

    /// This bound's proven total-work ceiling at haystack length
    /// `max_haystack_len`, or `None` when [`Self::Unbounded`] proves nothing.
    ///
    /// This is P13's `work_bound(max_haystack_len)`: a haystack-size band may
    /// admit CPS only when this is `Some` and the returned ceiling is within
    /// that band's budget, per P13's one-way dependency on this function.
    #[must_use]
    pub(crate) fn work_bound(self, max_haystack_len: u64) -> Option<u64> {
        match self {
            Self::Unbounded => None,
            Self::Polynomial { degree } => Some(max_haystack_len.saturating_pow(degree)),
        }
    }

    /// Publish this CPS ceiling in the shared portfolio vocabulary.
    ///
    /// Degree one is a proven per-byte bound, so it must use
    /// [`ComplexityBound::LinearBytes`] rather than the deliberately
    /// non-per-byte [`ComplexityBound::PolynomialBytes`] family. Keeping this
    /// conversion here lets primary and count selection ask the identical
    /// [`ComplexityFloor`](super::ComplexityFloor) question without a
    /// CPS-specific degree exemption at either call site.
    #[must_use]
    pub(crate) const fn complexity(self) -> ComplexityBound {
        match self {
            Self::Unbounded => ComplexityBound::Backtracking,
            Self::Polynomial { degree: 1 } => ComplexityBound::LinearBytes,
            Self::Polynomial { degree } => ComplexityBound::PolynomialBytes { degree },
        }
    }

    /// Publish the static polynomial bound, or the runtime ceiling that bounds
    /// a non-regular shape whose ambiguity has no polynomial proof.
    #[must_use]
    pub(crate) fn complexity_for(self, root: &Node) -> ComplexityBound {
        if matches!(self, Self::Unbounded) && requires_runtime_budget(root) {
            ComplexityBound::BudgetedSteps {
                max_steps: CPS_STEP_LIMIT,
            }
        } else {
            self.complexity()
        }
    }

    /// Account for a route that proves it will attempt at most one candidate.
    ///
    /// [`Self::of`] includes the unanchored start-position walk in its degree.
    /// A fixed end/start candidate removes that one retry factor, but a
    /// start-anchored AST already omitted it and must not be reduced twice.
    /// [`Self::Unbounded`] is unchanged because limiting attempts cannot bound
    /// the paths explored inside one attempt.
    #[must_use]
    pub(crate) fn with_candidate_bound(self, root: &Node, single_candidate: bool) -> Self {
        match self {
            Self::Polynomial { degree } if single_candidate && !anchored_to_start(root) => {
                Self::Polynomial {
                    degree: degree.saturating_sub(1).max(1),
                }
            }
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(pattern: &str) -> Node {
        crate::parser::parse(pattern, crate::builder::regex_options::RegexOptions::NONE)
            .unwrap_or_else(|e| panic!("`{pattern}` did not parse: {e:?}"))
            .root
    }

    #[test]
    fn cached_intrinsic_facts_preserve_bounds_and_lightweight_facts_fall_back() {
        for pattern in [
            r"\Aa+",
            r"a+a+a+b",
            r"(?:a+|b+)a",
            r"(?:(a.)|(.a))+",
            r"(a?){4}",
            r"(?:(ab)|ab){4}",
            r"(a)\1",
        ] {
            let node = root(pattern);
            let required = super::super::RequiredFacts::analyze(&node, false, true);
            let facts = super::super::PatternFacts::single(&node, &required);
            let separate = node.clone();
            assert_eq!(
                facts,
                super::super::PatternFacts::analyze(&node, &separate, &required),
                "{pattern}",
            );
            let fresh = CpsWorkBound::of(&node);
            assert_eq!(
                CpsWorkBound::of_with_facts(&node, &facts.reduced),
                fresh,
                "{pattern}"
            );
            let lightweight = super::super::PatternFacts::matching(&node, &node);
            assert_eq!(
                CpsWorkBound::of_with_facts(&node, &lightweight.reduced),
                fresh,
                "{pattern}",
            );
        }
        // A finite language gets literal facts, but a capture path still
        // lowers the ambiguous loop, so its bound must come from the tree.
        let node = root(r"(ab|aba){2,5}");
        let literal = super::super::PatternFacts::pure_literal(true, Some(1));
        assert_eq!(CpsWorkBound::of(&node), CpsWorkBound::Unbounded);
        assert_eq!(
            CpsWorkBound::of_with_facts(&node, &literal.reduced),
            CpsWorkBound::Unbounded,
        );
    }

    #[test]
    fn a_single_ambiguous_loop_is_the_quadratic_baseline() {
        let node = root(".*foo");
        assert_eq!(
            CpsWorkBound::of(&node),
            CpsWorkBound::Polynomial { degree: 2 }
        );
        assert_eq!(CpsWorkBound::of(&node).work_bound(100), Some(100u64.pow(2)));
    }

    #[test]
    fn suffix_memoization_does_not_bound_repeated_single_loop_scans() {
        for pattern in ["[A-Za-z]+Error", "(a+|b+)END", "(?:a+END|because)", r"a+\b"] {
            assert!(
                !CpsWorkBound::memoization_bounds_restarts(&root(pattern)),
                "{pattern}"
            );
        }
        for pattern in [r"\Aa+END", "a+", "a{2,8}END", "(?:ab|a)+END"] {
            assert!(
                CpsWorkBound::memoization_bounds_restarts(&root(pattern)),
                "{pattern}"
            );
        }
    }

    #[test]
    fn a_general_loop_that_can_reenter_itself_has_no_polynomial_bound() {
        // The shape `has_ambiguous_general_loop` exists to flag: a group
        // loop whose body can match in more than one way at the same
        // position.
        let node = root(r"(?:(?=([ab]*[bc]?){2}))*q");
        assert_eq!(CpsWorkBound::of(&node), CpsWorkBound::Unbounded);
        assert_eq!(CpsWorkBound::of(&node).work_bound(100), None);
    }

    #[test]
    fn a_previous_match_anchor_requires_the_runtime_budget() {
        let node = root(r"\G(?:a|aa)+b");
        assert!(requires_runtime_budget(&node));
        assert_eq!(CpsWorkBound::of(&node), CpsWorkBound::Unbounded);
        assert_eq!(
            CpsWorkBound::of(&node).complexity_for(&node),
            ComplexityBound::BudgetedSteps {
                max_steps: CPS_STEP_LIMIT,
            }
        );
    }

    /// A fixed-width body is not by itself a proof: `(a.)|(.a)` consumes
    /// exactly two bytes either way, so the loop always re-enters itself at
    /// the same position, while `aa` matches both branches and every
    /// iteration doubles the paths (and the capture histories) a backtracker
    /// must try before the trailing `b` can fail.
    #[test]
    fn a_fixed_width_loop_with_overlapping_branches_is_not_polynomial() {
        let node = root(r"\A(?:(a.)|(.a))+b\z");
        assert_eq!(CpsWorkBound::of(&node), CpsWorkBound::Unbounded);
        assert_eq!(CpsWorkBound::of(&node).work_bound(100), None);
    }

    /// The proof the refusal above is not simply "any general loop": a
    /// fixed-width body whose branches cannot both match at a position has
    /// only its iteration count to vary, which the baseline degree already
    /// prices.
    #[test]
    fn a_fixed_width_loop_with_disjoint_branches_keeps_its_polynomial_bound() {
        let node = root(r"\A(?:ab|cd)+e\z");
        assert!(matches!(
            CpsWorkBound::of(&node),
            CpsWorkBound::Polynomial { .. }
        ));
        assert!(CpsWorkBound::of(&node).work_bound(100).is_some());
    }

    #[test]
    fn a_literal_has_the_same_quadratic_baseline_as_any_unambiguous_pattern() {
        let node = root("needle");
        assert_eq!(
            CpsWorkBound::of(&node),
            CpsWorkBound::Polynomial { degree: 2 }
        );
    }

    /// A *finite* loop repeated four or more times whose body varies in width
    /// and offers more than one way to reach the same partition boundary
    /// (`has_bounded_partition_ambiguity`, P14) is a combinatorial-partition
    /// hazard no polynomial degree can honestly name, so it must report
    /// [`CpsWorkBound::Unbounded`] exactly like an unprovable general loop --
    /// this is the gap the coarser ambiguity-degree-only reading left open,
    /// since neither `max == INFINITE` nor a chained `SingleLoop` applies here.
    #[test]
    fn a_bounded_loop_with_variable_width_partition_ambiguity_has_no_polynomial_bound() {
        let node = root(r"\A(?:a|aa){4,10}b\z");
        assert_eq!(CpsWorkBound::of(&node), CpsWorkBound::Unbounded);
        assert_eq!(CpsWorkBound::of(&node).work_bound(100), None);
    }

    /// The finite-loop counterpart to
    /// [`a_fixed_width_loop_with_overlapping_branches_is_not_polynomial`]: a
    /// loop that cannot repeat unboundedly still doubles its path (and
    /// capture-history) count every one of its `max` iterations when its
    /// fixed-width body offers more than one way to match, so four or more
    /// guaranteed repeats already carry the same explosion its unbounded
    /// cousin does.
    #[test]
    fn a_bounded_loop_with_fixed_width_overlapping_branches_has_no_polynomial_bound() {
        let node = root(r"\A(?:(a.)|(.a)){4,8}b\z");
        assert_eq!(CpsWorkBound::of(&node), CpsWorkBound::Unbounded);
        assert_eq!(CpsWorkBound::of(&node).work_bound(100), None);
    }

    /// The proof the refusal above is not simply "any finite loop with a
    /// choice": fewer than four guaranteed repeats, or disjoint branches, both
    /// keep the ordinary polynomial bound.
    #[test]
    fn a_short_bounded_loop_with_overlapping_branches_keeps_its_polynomial_bound() {
        let node = root(r"\A(?:(a.)|(.a)){1,3}b\z");
        assert!(matches!(
            CpsWorkBound::of(&node),
            CpsWorkBound::Polynomial { .. }
        ));
    }

    #[test]
    fn a_bounded_loop_with_fixed_width_disjoint_branches_keeps_its_polynomial_bound() {
        let node = root(r"\A(?:ab|cd){4,8}e\z");
        assert!(matches!(
            CpsWorkBound::of(&node),
            CpsWorkBound::Polynomial { .. }
        ));
    }

    /// A nullable, choice-bearing body whose width never varies (`lo == hi ==
    /// 0`, two zero-width lookaheads) is invisible to a purely width-based
    /// test; a fixed-width guard alone would miss it.
    #[test]
    fn a_bounded_loop_with_a_nullable_choice_body_has_no_polynomial_bound() {
        let node = root(r"\A(?:(?=a)|(?=b)){4,8}c\z");
        assert_eq!(CpsWorkBound::of(&node), CpsWorkBound::Unbounded);
    }

    /// A search anchored to the start attempts exactly one position, not
    /// every one, so its zero-ambiguity baseline is degree one -- genuinely
    /// linear -- unlike the unanchored `needle` case above, which is degree
    /// two purely because it must walk every start position.
    #[test]
    fn an_anchored_zero_ambiguity_search_is_the_linear_baseline() {
        let node = root(r"^\{[A-Za-z][A-Za-z0-9:._+-]*\}");
        let bound = CpsWorkBound::of(&node);
        assert_eq!(bound, CpsWorkBound::Polynomial { degree: 1 });
        assert_eq!(bound.work_bound(100), Some(100));
        assert_eq!(bound.complexity(), ComplexityBound::LinearBytes);
    }

    /// An anchored search is not exempt from the exponent: one chained
    /// ambiguity point still compounds a further degree on top of the
    /// anchored baseline of one, exactly as it would on top of the
    /// unanchored baseline of two -- `\A.*foo` still has to walk `.*`'s
    /// ambiguous overlap with `foo` even though it only ever starts at one
    /// position.
    #[test]
    fn an_anchored_search_still_pays_its_ambiguity_exponent() {
        let anchored = root(r"\A.*foo");
        let unanchored = root(".*foo");
        assert_eq!(unbounded_ambiguity_exponent(&anchored), 1);
        assert_eq!(
            CpsWorkBound::of(&anchored),
            CpsWorkBound::Polynomial { degree: 2 }
        );
        // Same exponent, but the unanchored baseline is one degree higher.
        assert_eq!(
            CpsWorkBound::of(&unanchored),
            CpsWorkBound::Polynomial { degree: 2 }
        );
    }

    #[test]
    fn a_single_candidate_removes_only_an_unanchored_retry_factor() {
        let end_anchored = root(r"[a-z]*needle\z");
        assert_eq!(
            CpsWorkBound::of(&end_anchored).with_candidate_bound(&end_anchored, true),
            CpsWorkBound::Polynomial { degree: 1 }
        );

        let start_anchored = root(r"\A[a-z]*needle\z");
        assert_eq!(
            CpsWorkBound::of(&start_anchored).with_candidate_bound(&start_anchored, true),
            CpsWorkBound::Polynomial { degree: 2 }
        );

        let catastrophic = root(r"\A(?:a|ab)+\z");
        assert_eq!(
            CpsWorkBound::of(&catastrophic).with_candidate_bound(&catastrophic, true),
            CpsWorkBound::Unbounded
        );
    }
}
