//! Calibrated cost model for candidate-plan selection (P4).
//!
//! Semantic eligibility and expected cost are separate concerns:
//!
//!   * [`eligible`] answers the *semantic* question — is this candidate stream a
//!     sound superset of match starts that a backend can actually search for? It
//!     never looks at how fast the plan would be.
//!   * [`PlanScore`] answers the *cost* question — among the eligible plans,
//!     which is expected to retire the fewest instructions for the operation? It
//!     never re-decides eligibility.
//!
//! Every coefficient the cost model reads lives in one place ([`ScoreWeights`])
//! and every per-byte selectivity input is derived from a single complete
//! 256-entry rank ([`BYTE_RANK`]). Both are
//! written so they are *regenerated*, not edited: the rank is a pure `const fn`
//! of documented published frequencies, and the weights are named constants a
//! B3 calibration run overwrites wholesale. Nothing here is tuned by hand at a
//! call site.
//!
//! The score a plan received is not a behaviour — two plans with different
//! scores agree on every haystack — so it is surfaced through
//! [`CodegenFacts`](crate::CodegenFacts) rather than being observable from a
//! match result, which is what lets F1 diagnose and a test pin a decision.

use super::calibration::{self, BYTE_RANK};
use super::ir::{
    RequiredContent, RequiredDirection, RequiredExactness, RequiredFact, RequiredFolding,
    RequiredPosition,
};

/// Occurrence rank of a single byte (larger = more common = less selective).
///
/// The complete 256-entry table lives in [`calibration`], derived from the
/// documented training corpus; this crate reads it only through here so there is
/// a single provenance for every selectivity input.
pub(crate) const fn byte_rank(b: u8) -> u16 {
    BYTE_RANK[b as usize]
}

/// A non-ASCII byte's rank, read from the derived table so this file has no
/// numeric copy of a calibration input.
const NON_ASCII_RANK: u16 = byte_rank(0x80);

/// Compile-checked proofs that pin the shape of the rank the model depends on,
/// so a change to the [`calibration`] inputs that breaks an invariant fails the
/// build rather than silently retuning selection.
const _: () = {
    // The table is complete: no byte falls through to zero.
    let mut b = 0usize;
    while b < 256 {
        assert!(BYTE_RANK[b] > 0, "every byte must have a defined rank");
        b += 1;
    }
    // Rare letters outrank common ones, so a needle built from them is more
    // selective; space is the least selective byte in text.
    assert!(byte_rank(b'z') < byte_rank(b'e'));
    assert!(byte_rank(b'q') < byte_rank(b't'));
    assert!(byte_rank(b' ') >= byte_rank(b'e'));
    // Uppercase stays rarer than lowercase, which keeps `[A-Z]`/`\p{Lu}`
    // selective against prose.
    assert!(byte_rank(b'E') < byte_rank(b'e'));
    // The rank is complete rather than English-only: a non-ASCII byte carries a
    // real weight instead of a flat default that would treat it as maximally
    // rare.
    assert!(byte_rank(0x80) == NON_ASCII_RANK);
    assert!(byte_rank(0x80) > byte_rank(b'q'));
};

/// Expected occurrence weight of the rarest byte of a needle, which bounds how
/// often the needle's search can stop. Lower is a more selective prefilter.
pub(crate) fn rarest_byte_rank(needle: &[u8]) -> u32 {
    needle
        .iter()
        .map(|&b| u32::from(byte_rank(b)))
        .min()
        .unwrap_or(u32::MAX)
}

/// Summed occurrence weight of the ASCII bytes in `mask`, plus a fixed
/// contribution for any non-ASCII reach. Iterates only set bits so sparse
/// masks and precomputed `CharClass::ascii_mask()` bitmasks avoid 128 calls.
pub(crate) fn class_mask_rank(mut mask: u128, non_ascii: bool) -> u32 {
    let mut ascii = 0u32;
    while mask != 0 {
        let byte = mask.trailing_zeros() as usize;
        ascii += u32::from(BYTE_RANK[byte]);
        mask &= mask - 1;
    }
    if non_ascii {
        ascii.saturating_add(u32::from(NON_ASCII_RANK).saturating_mul(0x80))
    } else {
        ascii
    }
}

/// Summed occurrence weight of every ASCII byte a class admits, plus a fixed
/// contribution for any non-ASCII reach. This is the calibrated replacement for
/// the old `ascii_text_density` sum and is what the extended cost terms read.
pub(crate) fn class_member_rank(admits: impl Fn(u8) -> bool, non_ascii: bool) -> u32 {
    let ascii: u32 = (0u16..0x80)
        .filter(|&b| admits(b as u8))
        .map(|b| u32::from(byte_rank(b as u8)))
        .sum();
    if non_ascii {
        ascii.saturating_add(u32::from(NON_ASCII_RANK).saturating_mul(0x80))
    } else {
        ascii
    }
}

const TOTAL_ASCII_RANK: u32 = {
    let mut sum = 0u32;
    let mut b = 0usize;
    while b < 0x80 {
        sum += BYTE_RANK[b] as u32;
        b += 1;
    }
    if sum == 0 { 1 } else { sum }
};

/// Total calibrated occurrence weight of the whole ASCII range.
///
/// The unit every density in the planner is expressed in: a candidate scoring
/// `d` is expected once every `total_ascii_rank() / d` bytes. Two independent
/// densities are therefore composed by multiplying and dividing by this, which
/// is what [`run_density`] and the class-pair density do.
pub(crate) const fn total_ascii_rank() -> u32 {
    TOTAL_ASCII_RANK
}

/// Joint occurrence weight of `run` consecutive positions each matching a class
/// whose single-position weight is `single`.
///
/// A class-*run* candidate stops only where every position of the run matches,
/// so selectivity compounds with length: charging a run its single-byte weight
/// made `[A-Za-z0-9+/=_-]{32,}` -- one of the most selective candidates a
/// pattern can offer -- score 13,865 and lose to the unfiltered plan, and made
/// `[a-b]{4}` lose to a trailing `z`. Each additional position multiplies by
/// `single / total_ascii_rank()`, the same composition the class-pair density
/// uses, and the result floors at 1 for a class that can match at all: the
/// model never claims a reachable candidate cannot occur.
///
/// The floor is where this scale stops resolving: every run selective enough to
/// reach it compares equal, and a literal of the same selectivity scores higher
/// because [`best_literal_plan`](super::best_literal_plan) charges a literal its
/// rarest byte over its length rather than the joint weight of all of them. Both
/// families would have to move to a logarithmic scale to be ordered against each
/// other below one occurrence per 17,123 bytes; until then a long run wins that
/// comparison, which is why the eligibility ceiling -- not this term -- is what
/// keeps an unprofitable run out.
pub(crate) fn run_density(single: u32, run: u32) -> u32 {
    if single == 0 {
        return 0;
    }
    let total = u64::from(total_ascii_rank());
    let mut density = u64::from(single);
    for _ in 1..run.max(1) {
        density = density * u64::from(single) / total;
        if density <= 1 {
            return 1;
        }
    }
    u32::try_from(density).unwrap_or(u32::MAX)
}

/// Density charged to a stream that yields only true match starts.
///
/// An exact stream has no false candidates by construction, so the verifier it
/// feeds runs once per match rather than once per position. One rather than
/// zero keeps it distinguishable from an anchored plan, which yields a single
/// candidate for the whole haystack.
pub(crate) const EXACT_STREAM_DENSITY: u32 = 1;

/// Density at or above which a candidate stream is treated as too broad to be
/// worth searching for, and the unfiltered plan is retained instead.
///
/// This is an *eligibility* boundary, not a cost coefficient: a plan denser than
/// this is rejected outright rather than ranked, because scanning for it would
/// stop at nearly every position and the verifier would run anyway. Kept
/// separate from [`ScoreWeights`] for exactly that reason.
pub(crate) const ELIGIBILITY_DENSITY_CEILING: u32 = 4_000;

/// Whether a candidate is selective enough to be worth searching for at all.
///
/// Semantic soundness (every match start is represented) is a property of how
/// the candidate was extracted and is guaranteed by the extractors; this gate is
/// the remaining *usefulness* question, and it is intentionally the only place
/// the density ceiling is consulted so that cost ranking never re-litigates it.
pub(crate) fn eligible(fact: &RequiredFact) -> bool {
    match fact.content {
        // The unfiltered stream is always available as the floor plan; it is
        // "eligible" in the sense that selection may fall back to it, and the
        // ceiling only decides whether anything beats it.
        RequiredContent::None => true,
        _ => density_eligible(fact.estimated_density),
    }
}

/// The same eligibility question asked of a bare density, for the lowering-side
/// gates that decide whether a scanner is worth emitting at all before a fact
/// exists to carry the answer. Keeping both readings on one constant is what
/// stops a second, drifting ceiling from appearing at a call site.
pub(crate) fn density_eligible(density: u32) -> bool {
    density < ELIGIBILITY_DENSITY_CEILING
}

/// Named, individually inspectable cost components for one candidate plan.
///
/// Every field is a *decision input*, not a behaviour: two plans that differ in
/// any of them still agree on every haystack. Surfacing them through
/// [`CodegenFacts`](crate::CodegenFacts) is what lets a caller (and F1) see why
/// one plan was chosen over another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanScore {
    /// Expected candidate density; lower is more selective. Clamped to the
    /// eligibility ceiling so an unfiltered plan does not overflow the priority.
    pub candidate_density: u32,
    /// Relative verifier work charged per accepted candidate.
    pub verification_cost: u32,
    /// Distance in bytes from the candidate atom to the reported match start.
    pub verification_distance: u32,
    /// One-time cost of constructing and entering the candidate scanner.
    pub setup_cost: u32,
    /// Extra work to publish captures for this operation.
    pub capture_cost: u32,
    /// Reduction credited for a positional anchor that collapses the candidate
    /// set to one or a few positions.
    pub anchor_bonus: u32,
    /// Work spent discovering a viable start position for this operation.
    ///
    /// Kept separate from candidate density: an anchored invocation has no
    /// discovery loop even when the same backend's ordinary search does.
    pub start_discovery_cost: u32,
    /// Work avoided because the operation may stop at the first accepting
    /// state instead of forming and publishing a complete span.
    pub early_termination_credit: u32,
    /// Overhead charged for scanning right-to-left.
    pub direction_penalty: u32,
    /// Expected matches visited per normalized output-operation workload.
    pub match_density_cost: u32,
    /// Capture slots published across those expected matches.
    pub capture_publication_cost: u32,
    /// Haystack and replacement bytes copied into replacement output.
    pub copied_output_cost: u32,
    /// Separator spans and output pieces traversed by splitting.
    pub separator_traversal_cost: u32,
    /// Replacement-template expansion work across expected matches.
    pub replacement_expansion_cost: u32,
    /// Work saved when a bounded replacement or split limit stops traversal.
    pub limit_credit: u32,
    /// Fixed-window bookkeeping and retained-state work for push operations.
    pub stream_state_cost: u32,
    /// Packed selection priority: lower is preferred. The components are placed
    /// in disjoint magnitude bands — density dominates, then verification cost,
    /// then verification distance, then the layout-sensitive remainder — so the
    /// single scalar orders plans exactly as their priority does while remaining
    /// one comparable number.
    pub total: u64,
}

/// The largest number of scored candidate alternatives surfaced through
/// [`CandidateComparison`]. Enough to hold the forward candidate plus every
/// structural reverse/pair alternative the analyzer enumerates; a rare overflow
/// sets [`CandidateComparison::truncated`] rather than growing the record (which
/// must stay `Copy` for [`CodegenFacts`](crate::CodegenFacts)).
pub(crate) const MAX_REPORTED_ALTERNATIVES: usize = 8;

/// One enumerated candidate's decision inputs, surfaced so a caller — or F1 —
/// can see not only the chosen plan but every alternative the cost model
/// weighed and why it lost. Every field is a decision input, not a behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AlternativeScore {
    /// The candidate's required content family.
    pub content: RequiredContent,
    /// The direction the candidate searches in.
    pub direction: RequiredDirection,
    /// Whether the candidate passed semantic eligibility (a dense candidate is
    /// reported as ineligible rather than silently dropped).
    pub eligible: bool,
    /// Whether this candidate is the one selection chose.
    pub chosen: bool,
    /// The candidate's authoritative [`PlanScore`], identical to the value
    /// selection ordered by.
    pub score: PlanScore,
}

/// The chosen candidate together with every rejected alternative, ordered by the
/// same stable key selection used. This is the F1-ready diagnostic that makes a
/// cost decision inspectable: two matchers differing only here agree on every
/// haystack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CandidateComparison {
    /// The authoritative score of the chosen candidate.
    pub chosen: PlanScore,
    /// Every enumerated candidate (chosen and rejected), in selection order.
    pub alternatives: [Option<AlternativeScore>; MAX_REPORTED_ALTERNATIVES],
    /// How many entries of `alternatives` are populated.
    pub count: usize,
    /// Whether more alternatives existed than the fixed record could hold.
    pub truncated: bool,
}

impl CandidateComparison {
    /// A comparison with a single chosen candidate and no alternatives, for the
    /// heuristics-disabled and unfiltered floors.
    pub(crate) fn single(chosen: PlanScore, content: RequiredContent) -> Self {
        let mut alternatives = [None; MAX_REPORTED_ALTERNATIVES];
        alternatives[0] = Some(AlternativeScore {
            content,
            direction: RequiredDirection::Forward,
            eligible: true,
            chosen: true,
            score: chosen,
        });
        Self {
            chosen,
            alternatives,
            count: 1,
            truncated: false,
        }
    }

    /// Iterate the populated alternatives in selection order.
    pub fn iter(&self) -> impl Iterator<Item = &AlternativeScore> {
        self.alternatives[..self.count]
            .iter()
            .filter_map(Option::as_ref)
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ScoreContext {
    /// Whether the operation must publish capture groups.
    pub(crate) captures: bool,
    /// Whether the operation searches right-to-left.
    pub(crate) reverse: bool,
    /// Maximum haystack length in bytes when statically known, which bounds how
    /// far a per-call scanner setup can amortize. `None` at compile time is the
    /// common case; the term is charged only when a bound is available.
    pub(crate) haystack_max: Option<u32>,
}

/// The single place cost coefficients live. A B3 calibration run overwrites this
/// whole struct; no coefficient is edited at a call site.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ScoreWeights {
    /// Magnitude band assigned to clamped candidate density (dominant term).
    density_band: u64,
    /// Magnitude band assigned to verification cost.
    verification_cost_band: u64,
    /// Magnitude band assigned to verification distance.
    verification_distance_band: u64,
    /// Setup cost of a bare byte or single-literal scan.
    setup_scalar: u32,
    /// Setup cost of a multi-needle literal-set scanner (Teddy/Aho-Corasick).
    setup_literal_set: u32,
    /// Setup cost of a class or class-run scanner.
    setup_class: u32,
    /// Setup cost of a generated automaton.
    setup_automaton: u32,
    /// Extra per-operation capture publication cost.
    capture_scalar: u32,
    /// Credit for collapsing candidates to a bounded positional anchor.
    anchor_bonus: u32,
    /// Overhead of a reverse scan.
    direction_penalty: u32,
}

/// Calibration point of record.
///
/// The bands are *derived* from the field clamp limits in
/// [`calibration::bands`], not written by hand, so the packed
/// [`PlanScore::total`] orders plans identically to a lexicographic
/// `(density, verification_cost, verification_distance)` comparison with the
/// remaining layout-sensitive terms breaking only the ties that comparison left
/// to arbitrary preference order. The scalar cost coefficients are the model's
/// documented relative costs; a B3 calibration run overwrites this whole struct.
pub(crate) const WEIGHTS: ScoreWeights = ScoreWeights {
    density_band: calibration::bands::DENSITY,
    verification_cost_band: calibration::bands::COST,
    verification_distance_band: calibration::bands::DISTANCE,
    setup_scalar: 1,
    setup_literal_set: 8,
    setup_class: 4,
    setup_automaton: 40,
    capture_scalar: 6,
    anchor_bonus: 64,
    direction_penalty: 2,
};

/// Compile-checked proof that the magnitude bands are strictly separated and
/// wide enough to hold the clamped ranges the packer feeds them. This is the
/// invariant that makes [`PlanScore::total`] reproduce the previous
/// lexicographic order exactly: each band must dominate the next by more than
/// the maximum value the lower field can contribute. The clamp constants here
/// are the same ones the bands are derived from, so the two cannot drift.
const _: () = {
    // Each density unit must outweigh everything below it combined, so density
    // strictly dominates the packed order.
    assert!(
        WEIGHTS.density_band
            > 999 * WEIGHTS.verification_cost_band
                + 9_999 * WEIGHTS.verification_distance_band
                + 99_999
    );
    // Verification cost must in turn outweigh the distance and remainder below.
    assert!(WEIGHTS.verification_cost_band > 9_999 * WEIGHTS.verification_distance_band + 99_999);
    // And verification distance must outweigh the whole layout-sensitive
    // remainder (clamped to 0..=99_999).
    assert!(WEIGHTS.verification_distance_band > 99_999);
};

impl ScoreWeights {
    /// Setup cost implied by the content a candidate searches for.
    fn setup_for(&self, content: RequiredContent, folding: RequiredFolding) -> u32 {
        let base = match content {
            RequiredContent::None | RequiredContent::Supplied => 0,
            RequiredContent::Literal { .. } => self.setup_scalar,
            RequiredContent::LiteralSet { .. }
            | RequiredContent::BranchCandidates { .. }
            | RequiredContent::ShiftAnd => self.setup_literal_set,
            RequiredContent::Class { .. } | RequiredContent::ClassPair { .. } => self.setup_class,
            RequiredContent::Automaton => self.setup_automaton,
        };
        // Case folding widens the scanner it lowers to, so charge the folded
        // form the next tier up.
        match folding {
            RequiredFolding::Exact => base,
            RequiredFolding::Ascii => base.saturating_add(self.setup_scalar),
            RequiredFolding::Unicode => base.saturating_add(self.setup_class),
        }
    }

    /// Credit for a positional anchor, which turns an unbounded scan into a
    /// bounded number of attempts.
    fn anchor_credit(&self, position: RequiredPosition) -> u32 {
        match position {
            RequiredPosition::Beginning
            | RequiredPosition::End
            | RequiredPosition::EndZ
            | RequiredPosition::LineStart
            | RequiredPosition::FixedOffset(_) => self.anchor_bonus,
            RequiredPosition::Anywhere
            | RequiredPosition::VariableOffset
            | RequiredPosition::Suffix => 0,
        }
    }
}

/// Score one eligible candidate fact for one operation context.
///
/// The returned [`PlanScore`] carries every component for diagnosis and a packed
/// `total` for selection; `total` is *lower* for a cheaper plan.
pub(crate) fn score(fact: &RequiredFact, ctx: &ScoreContext, weights: &ScoreWeights) -> PlanScore {
    let candidate_density = fact.estimated_density.min(ELIGIBILITY_DENSITY_CEILING);
    let verification_cost = fact.verification_cost;
    let verification_distance = fact.verification_distance;
    let setup_cost = weights.setup_for(fact.content, fact.folding);
    let capture_cost = if ctx.captures && !matches!(fact.exactness, RequiredExactness::Exact) {
        weights.capture_scalar
    } else {
        0
    };
    let anchor_bonus = weights.anchor_credit(fact.position);
    let direction_penalty = if ctx.reverse || matches!(fact.direction, RequiredDirection::Reverse) {
        weights.direction_penalty
    } else {
        0
    };

    // A statically small haystack cannot amortize a heavy per-call scanner
    // setup, so any known bound below the setup cost lifts the setup term toward
    // the unfiltered floor. Only charged when a bound is actually available.
    let effective_setup = match ctx.haystack_max {
        Some(max) if max < setup_cost => setup_cost.saturating_add(setup_cost - max),
        _ => setup_cost,
    };

    // Layout-sensitive remainder, kept strictly below the verification-distance
    // band so it only orders plans the primary proxies tie.
    let remainder = effective_setup
        .saturating_add(capture_cost)
        .saturating_add(direction_penalty)
        .saturating_sub(anchor_bonus.min(effective_setup));

    let total = u64::from(candidate_density)
        .saturating_mul(weights.density_band)
        .saturating_add(
            u64::from(verification_cost.min(999)).saturating_mul(weights.verification_cost_band),
        )
        .saturating_add(
            u64::from(verification_distance.min(9_999))
                .saturating_mul(weights.verification_distance_band),
        )
        .saturating_add(u64::from(remainder.min(99_999)));

    PlanScore {
        candidate_density,
        verification_cost,
        verification_distance,
        setup_cost: effective_setup,
        capture_cost,
        anchor_bonus,
        start_discovery_cost: 0,
        early_termination_credit: 0,
        direction_penalty,
        match_density_cost: 0,
        capture_publication_cost: 0,
        copied_output_cost: 0,
        separator_traversal_cost: 0,
        replacement_expansion_cost: 0,
        limit_credit: 0,
        stream_state_cost: 0,
        total,
    }
}

/// Score a fact with the calibrated weights and a caller-supplied context.
pub(crate) fn score_ctx(fact: &RequiredFact, ctx: &ScoreContext) -> PlanScore {
    score(fact, ctx, &WEIGHTS)
}

/// Score a fact with the calibrated weights and a default (capture-free,
/// forward, unbounded) context — the shape most selection sites need.
pub(crate) fn score_default(fact: &RequiredFact) -> PlanScore {
    score(fact, &ScoreContext::default(), &WEIGHTS)
}

/// One literal-set truncation/grouping plan chosen during enumeration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LiteralPlan {
    /// The (possibly truncated) preference-minimized literal set that a scanner
    /// would be built from.
    pub(crate) literals: Vec<String>,
    /// Calibrated density of the set (lower is more selective).
    pub(crate) density: u32,
}

/// The number of needles a literal-set scanner can match in one SIMD pass; past
/// this the scanner degrades and a truncation that widens the set stops paying.
/// This is the backend's *actual* capacity, the ceiling P4 enumerates up to
/// rather than copying a fixed five-attempt ladder.
pub(crate) const LITERAL_SET_CAPACITY: usize = 8;

/// Enumerate literal-set plans across every truncation length and return the one
/// the cost model prefers for lowering to a bounded-capacity scanner.
///
/// This is the deliberate departure from the comparison engine's fixed
/// five-attempt ladder. The trade a literal-set prefilter actually turns on is
/// capacity: a SIMD set scanner matches at most [`LITERAL_SET_CAPACITY`] needles
/// in one pass, so a set larger than that cannot use the fast path at all until
/// truncation to a shared prefix collapses it. The most selective plan is the
/// *longest* truncation that still fits, because a longer needle stops the scan
/// more often. Rather than trying a handful of preset lengths, this walks the
/// full truncation space from the longest literal down and returns the first
/// (hence longest) truncation that fits — a length the fixed ladder would only
/// reach by luck.
///
/// When the untruncated set already fits, it is returned unchanged, so the
/// result is never less selective than not truncating. When nothing fits, the
/// untruncated set is returned as an over-capacity fallback the caller can
/// reject in favour of a different backend.
pub(crate) fn best_literal_plan(original: &[String], case_insensitive: bool) -> LiteralPlan {
    let untruncated = literal_plan(original, case_insensitive);
    if untruncated.literals.len() <= LITERAL_SET_CAPACITY {
        return untruncated;
    }
    // The untruncated set overflows the scanner. Walk truncation lengths from the
    // longest literal down to two bytes and take the first that collapses within
    // capacity: walking downward, that is the longest — and so most selective —
    // truncation that fits.
    let longest = original.iter().map(String::len).max().unwrap_or(0);
    let mut length = longest.saturating_sub(1);
    while length >= 2 {
        let minimized = super::required::minimize_borrowed_by_preference(
            original
                .iter()
                .map(|literal| truncate_bytes(literal, length)),
        );
        if minimized.len() <= LITERAL_SET_CAPACITY {
            let literals: Vec<String> = minimized.into_iter().map(str::to_owned).collect();
            let density = literal_set_density(&literals, case_insensitive);
            return LiteralPlan { literals, density };
        }
        length -= 1;
    }
    untruncated
}

fn literal_plan(literals: &[String], case_insensitive: bool) -> LiteralPlan {
    let minimized = super::required::minimize_by_preference(literals);
    let density = literal_set_density(&minimized, case_insensitive);
    LiteralPlan {
        literals: minimized,
        density,
    }
}

/// Truncate a literal to at most `max` bytes without splitting a UTF-8 scalar.
fn truncate_bytes(literal: &str, max: usize) -> &str {
    let mut end = max.min(literal.len());
    while end > 0 && !literal.is_char_boundary(end) {
        end -= 1;
    }
    &literal[..end]
}

/// Calibrated density of a literal set: each member contributes candidates to
/// the merged stream, and a folded set is charged for both ASCII cases.
fn literal_set_density(literals: &[String], case_insensitive: bool) -> u32 {
    literals
        .iter()
        .map(|literal| {
            let rarest = rarest_byte_rank(literal.as_bytes());
            let per_byte = rarest.saturating_div(literal.len().max(1) as u32);
            if case_insensitive {
                per_byte.saturating_mul(4)
            } else {
                per_byte
            }
        })
        .fold(0, u32::saturating_add)
}

#[cfg(test)]
mod tests {
    use std::str;

    use super::*;

    fn fact(density: u32, vcost: u32, vdist: u32) -> RequiredFact {
        RequiredFact {
            estimated_density: density,
            verification_cost: vcost,
            verification_distance: vdist,
            ..RequiredFact::UNFILTERED
        }
    }

    fn literal_fact(density: u32, vcost: u32, vdist: u32) -> RequiredFact {
        RequiredFact {
            content: RequiredContent::Literal { bytes: 4 },
            ..fact(density, vcost, vdist)
        }
    }

    #[test]
    fn byte_rank_is_complete_and_orders_rare_below_common() {
        // Every one of the 256 entries is defined and non-zero.
        assert!(BYTE_RANK.iter().all(|&r| r > 0));
        // A rare letter outranks a common one, digits sit between, space is the
        // least selective, and an uppercase letter stays rarer than its
        // lowercase form.
        assert!(byte_rank(b'z') < byte_rank(b'e'));
        assert!(byte_rank(b'q') < byte_rank(b'5'));
        assert!(byte_rank(b' ') > byte_rank(b'e'));
        assert!(byte_rank(b'E') < byte_rank(b'e'));
        // The table is complete rather than English-only: a non-ASCII byte has a
        // real, non-trivial weight instead of falling through to a flat default.
        assert_eq!(byte_rank(0x80), NON_ASCII_RANK);
        assert!(byte_rank(0x80) > byte_rank(b'q'));
    }

    #[test]
    fn eligibility_is_independent_of_cost() {
        // A candidate with concrete content is judged only on density: dense is
        // ineligible however cheap its other components are, and selective is
        // eligible however expensive they are.
        assert!(!eligible(&literal_fact(ELIGIBILITY_DENSITY_CEILING, 0, 0)));
        assert!(eligible(&literal_fact(
            ELIGIBILITY_DENSITY_CEILING - 1,
            9_999,
            9_999
        )));
        // The unfiltered floor is always available to fall back to.
        assert!(eligible(&RequiredFact::UNFILTERED));
    }

    #[test]
    fn packed_total_reproduces_the_prior_lexicographic_order() {
        // The previous model ordered by (density, verification_cost,
        // verification_distance). The packed total must reproduce that exactly on
        // realistic ranges: each earlier field dominates the next.
        let cases = [
            (fact(10, 5, 5), fact(11, 0, 0)), // density dominates
            (fact(10, 5, 9), fact(10, 6, 0)), // then verification cost
            (fact(10, 5, 5), fact(10, 5, 6)), // then verification distance
        ];
        for (lower, higher) in cases {
            assert!(
                score_default(&lower).total < score_default(&higher).total,
                "{lower:?} should rank before {higher:?}",
            );
        }
    }

    #[test]
    fn extended_terms_only_break_primary_ties() {
        // Two literal-set facts equal on density/verification differ only by the
        // extended remainder: the anchored one spends its anchor credit against
        // the scanner setup, lowering the total without ever crossing the
        // verification-distance band.
        let set = RequiredContent::LiteralSet {
            alternatives: 4,
            min_bytes: 3,
        };
        let anchored = RequiredFact {
            content: set,
            position: RequiredPosition::Beginning,
            ..fact(10, 5, 5)
        };
        let unanchored = RequiredFact {
            content: set,
            ..fact(10, 5, 5)
        };
        assert!(score_default(&anchored).total < score_default(&unanchored).total);
        assert!(
            score_default(&unanchored).total - score_default(&anchored).total
                < WEIGHTS.verification_distance_band,
        );
    }

    #[test]
    fn captures_and_direction_enter_only_through_context() {
        let base = fact(10, 5, 5);
        let plain = score(&base, &ScoreContext::default(), &WEIGHTS);
        let with_captures = score(
            &base,
            &ScoreContext {
                captures: true,
                ..ScoreContext::default()
            },
            &WEIGHTS,
        );
        let reverse = score(
            &base,
            &ScoreContext {
                reverse: true,
                ..ScoreContext::default()
            },
            &WEIGHTS,
        );
        assert!(with_captures.capture_cost > 0);
        assert!(with_captures.total > plain.total);
        assert!(reverse.direction_penalty > 0);
        assert!(reverse.total > plain.total);
    }

    #[test]
    fn small_haystack_bound_lifts_scanner_setup() {
        let literal_set = RequiredFact {
            content: RequiredContent::LiteralSet {
                alternatives: 4,
                min_bytes: 3,
            },
            ..fact(10, 5, 5)
        };
        let unbounded = score(&literal_set, &ScoreContext::default(), &WEIGHTS);
        let tiny = score(
            &literal_set,
            &ScoreContext {
                haystack_max: Some(1),
                ..ScoreContext::default()
            },
            &WEIGHTS,
        );
        assert!(tiny.setup_cost > unbounded.setup_cost);
    }

    #[test]
    fn literal_plan_enumeration_explores_beyond_a_fixed_ladder() {
        // A set of ten shared-prefix literals overflows the scanner's needle
        // capacity, so it cannot use the fast path untruncated. The enumerator
        // must walk the truncation space and return a truncation that collapses
        // the set within capacity, with shorter (hence lossy) needles.
        let literals: Vec<String> = (0..10).map(|i| format!("command_variant_{i:02}")).collect();
        assert!(literals.len() > LITERAL_SET_CAPACITY);
        let original_longest = literals.iter().map(String::len).max().unwrap();
        let plan = best_literal_plan(&literals, false);
        assert!(plan.literals.len() <= LITERAL_SET_CAPACITY);
        assert!(
            plan.literals.iter().all(|l| l.len() < original_longest),
            "an over-capacity set must be truncated to fit",
        );
    }

    #[test]
    fn a_set_within_capacity_is_never_truncated() {
        // Distinct, unshared literals that already fit are returned as-is: the
        // most selective plan is the untruncated one.
        let literals = vec![
            "alpha".to_string(),
            "bravo".to_string(),
            "charlie".to_string(),
        ];
        let plan = best_literal_plan(&literals, false);
        assert_eq!(plan.literals, literals);
    }

    #[test]
    fn truncation_respects_utf8_boundaries() {
        // Enough shared-prefix literals to force truncation, with a multibyte
        // scalar straddling plausible cut points.
        let literals: Vec<String> = (0..12).map(|i| format!("café-variante-{i:02}")).collect();
        let plan = best_literal_plan(&literals, false);
        for literal in &plan.literals {
            str::from_utf8(literal.as_bytes()).expect("truncation keeps valid UTF-8");
        }
    }

    #[test]
    fn borrowed_truncations_match_exhaustive_owned_preference_search() {
        fn reference(original: &[String], folded: bool) -> LiteralPlan {
            fn owned_plan(literals: &[String], folded: bool) -> LiteralPlan {
                let mut kept: Vec<String> = Vec::new();
                for literal in literals {
                    if !kept.iter().any(|prefix| literal.starts_with(prefix)) {
                        kept.push(literal.clone());
                    }
                }
                LiteralPlan {
                    density: literal_set_density(&kept, folded),
                    literals: kept,
                }
            }
            let fallback = owned_plan(original, folded);
            if fallback.literals.len() <= LITERAL_SET_CAPACITY {
                return fallback;
            }
            let longest = original.iter().map(String::len).max().unwrap_or(0);
            for length in (2..longest).rev() {
                let truncated: Vec<String> = original
                    .iter()
                    .map(|literal| {
                        literal
                            .chars()
                            .scan(0, |bytes, character| {
                                *bytes += character.len_utf8();
                                Some((*bytes, character))
                            })
                            .take_while(|(bytes, _)| *bytes <= length)
                            .map(|(_, character)| character)
                            .collect()
                    })
                    .collect();
                let plan = owned_plan(&truncated, folded);
                if plan.literals.len() <= LITERAL_SET_CAPACITY {
                    return plan;
                }
            }
            fallback
        }

        for prefix in ["", "shared-long-prefix-", "é", "aé", "🦀é"] {
            for suffix in ["", "-long-tail"] {
                let mut literals: Vec<_> = (0..12)
                    .map(|index| format!("{prefix}{index:02}{suffix}"))
                    .collect();
                literals.insert(2, format!("{prefix}02"));
                for _ in 0..2 {
                    for folded in [false, true] {
                        assert_eq!(
                            best_literal_plan(&literals, folded),
                            reference(&literals, folded),
                            "{literals:?}, folded={folded}",
                        );
                    }
                    literals.reverse();
                }
            }
        }
    }
}
