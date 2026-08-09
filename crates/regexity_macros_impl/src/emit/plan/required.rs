//! Normalized required-candidate extraction and selection.

use std::slice;

use std::collections::BTreeSet;

use crate::ast::{AnchorKind, Node};
use crate::char_class::{CharClass, ClassItem};

use super::super::analysis::{
    StartOpt, compute_start_opt, end_anchor_kind, fixed_byte_width, literal_needle,
    nonempty_required_ascii_bytes, required_ascii_bytes, required_character_classes,
};
use super::super::heuristics::{
    detect_reverse_inner, detect_reverse_inner_folded, detect_reverse_inner_set,
    detect_trailing_classpair,
};
use super::super::prefilter::leading_ascii_class_pair;
use super::ir::{
    CandidateAdvance, RequiredContent, RequiredDirection, RequiredExactness, RequiredFact,
    RequiredFolding, RequiredPosition,
};
use super::{best_literal_plan, class_mask_rank, rarest_byte_rank, run_density, total_ascii_rank};
use std::iter;

/// A preference-ordered literal sequence before and after safe minimization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RequiredLiteralSequence {
    pub(crate) original: Vec<String>,
    pub(crate) minimized: Vec<String>,
    /// The capacity-fit scan set chosen by [`best_literal_plan`]: the longest
    /// truncation of the minimized set that still fits a bounded SIMD literal-set
    /// scanner. Retained rather than discarded (P4/req4) so production lowering
    /// searches for exactly the set the cost model scored, instead of re-deriving
    /// a different one. Exact sets leave both normalized vectors empty because
    /// their direct lowering preserves `original` priority order.
    pub(crate) scan: Vec<String>,
    pub(crate) exact: bool,
}

impl RequiredLiteralSequence {
    pub(crate) fn new(original: Vec<String>, exact: bool) -> Option<Self> {
        if original.is_empty() || original.iter().any(String::is_empty) {
            return None;
        }
        let minimized = minimize_by_preference(&original);
        if minimized.is_empty() || poisonous_literals(&minimized) {
            return None;
        }
        let scan = if exact {
            minimized.clone()
        } else {
            best_literal_plan(&minimized, false).literals
        };
        Some(Self {
            original,
            minimized,
            scan,
            exact,
        })
    }

    fn retain_exact(original: Vec<String>) -> Option<Self> {
        if original.is_empty() || original.iter().any(String::is_empty) {
            return None;
        }
        Some(Self {
            original,
            minimized: Vec::new(),
            scan: Vec::new(),
            exact: true,
        })
    }

    fn retain_exact_unplanned(original: Vec<String>) -> Option<Self> {
        if original.is_empty() || original.iter().any(String::is_empty) {
            return None;
        }
        Some(Self {
            original,
            minimized: Vec::new(),
            scan: Vec::new(),
            exact: true,
        })
    }
}

/// A complete, preference-ordered literal-set fact produced by structural
/// analysis before any backend chooses how to lower it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RequiredLiteralSet {
    pub(crate) sequence: RequiredLiteralSequence,
    pub(crate) case_insensitive: bool,
}

impl RequiredLiteralSet {
    pub(crate) fn exact(literals: Vec<String>, case_insensitive: bool) -> Option<Self> {
        Some(Self {
            sequence: RequiredLiteralSequence::retain_exact(literals)?,
            case_insensitive,
        })
    }

    pub(crate) fn inexact(literals: Vec<String>, case_insensitive: bool) -> Option<Self> {
        Some(Self {
            sequence: RequiredLiteralSequence::new(literals, false)?,
            case_insensitive,
        })
    }

    fn exact_unplanned(literals: Vec<String>) -> Option<Self> {
        Some(Self {
            sequence: RequiredLiteralSequence::retain_exact_unplanned(literals)?,
            case_insensitive: false,
        })
    }

    pub(crate) fn into_parts(self) -> (Vec<String>, bool) {
        (self.sequence.original, self.case_insensitive)
    }

    pub(crate) fn fact(&self, bytes_mode: bool) -> RequiredFact {
        RequiredFact {
            position: RequiredPosition::Beginning,
            content: if self.sequence.original.len() == 1 {
                RequiredContent::Literal {
                    bytes: literal_needle(bytes_mode, &self.sequence.original[0]).len() as u32,
                }
            } else {
                RequiredContent::LiteralSet {
                    alternatives: self.sequence.original.len() as u32,
                    min_bytes: self
                        .sequence
                        .original
                        .iter()
                        .map(|literal| literal_needle(bytes_mode, literal).len())
                        .min()
                        .unwrap_or(0) as u32,
                }
            },
            folding: if self.case_insensitive {
                if self
                    .sequence
                    .original
                    .iter()
                    .all(|literal| literal.is_ascii())
                {
                    RequiredFolding::Ascii
                } else {
                    RequiredFolding::Unicode
                }
            } else {
                RequiredFolding::Exact
            },
            exactness: RequiredExactness::Exact,
            estimated_density: 1,
            verification_cost: self.sequence.original.len() as u32,
            ..RequiredFact::UNFILTERED
        }
    }
}

/// Remove only alternatives shadowed by an earlier preferred prefix.
///
/// The original sequence is retained by [`RequiredLiteralSequence`], so callers
/// can reject a minimized sequence without reconstructing semantic order.
pub(crate) fn minimize_by_preference(literals: &[String]) -> Vec<String> {
    minimize_borrowed_by_preference(literals.iter().map(String::as_str))
        .into_iter()
        .map(str::to_owned)
        .collect()
}

pub(super) fn minimize_borrowed_by_preference<'a>(
    literals: impl IntoIterator<Item = &'a str>,
) -> Vec<&'a str> {
    let literals = literals.into_iter();
    let mut kept: Vec<&str> = Vec::with_capacity(literals.size_hint().0);
    for literal in literals {
        if kept.iter().any(|preferred| literal.starts_with(*preferred)) {
            continue;
        }
        kept.push(literal);
    }
    kept
}

fn poisonous_literals(literals: &[String]) -> bool {
    let min_len = literals.iter().map(String::len).min().unwrap_or(0);
    let density = literals
        .iter()
        .map(|literal| rarest_byte_rank(literal.as_bytes()))
        .min()
        .unwrap_or(u32::MAX);
    let shared_long_suffix = literals.len() >= 8
        && min_len >= 4
        && literals.iter().all(|literal| {
            let suffix = &literals[0].as_bytes()[literals[0].len() - 4..];
            literal.as_bytes().ends_with(suffix)
        });
    min_len == 0 || literals.len() > 64 || (min_len == 1 && density >= 900) || shared_long_suffix
}

/// Typed payload consumed directly by candidate lowering.
#[derive(Clone, Debug)]
pub(crate) enum RequiredCandidate {
    Unfiltered(RequiredFact),
    Forward {
        fact: RequiredFact,
        start: StartOpt,
        #[cfg_attr(
            not(test),
            expect(
                dead_code,
                reason = "the required-candidate accessor is exercised by internal tests"
            )
        )]
        literals: Option<RequiredLiteralSequence>,
    },
    ReverseLiteral {
        fact: RequiredFact,
        prefix: Vec<Node>,
        literal: String,
        suffix: Option<Vec<Node>>,
        end_offsets: Option<Vec<u32>>,
        case_insensitive: bool,
    },
    ReverseLiteralSet {
        fact: RequiredFact,
        prefix: Vec<Node>,
        branches: Vec<Node>,
        literals: RequiredLiteralSequence,
        case_insensitive: bool,
    },
    ReverseClassPair {
        fact: RequiredFact,
        prefix: Vec<Node>,
        first: Vec<u8>,
        second: Vec<u8>,
    },
    ForwardClassPair {
        fact: RequiredFact,
        first: Vec<(u8, u8)>,
        second: Vec<(u8, u8)>,
    },
}

/// Candidate-stream contract consumed by both selection proofs and token lowering.
#[derive(Clone, Copy, Debug)]
pub(crate) enum CandidateStream<'a> {
    Unfiltered,
    Forward(&'a StartOpt),
    /// The backward prefix walk yields the left edge of its maximal match.
    /// Interior starts are not separate candidates while that earlier start can
    /// win leftmost-first search; lowering falls back to the invocation start
    /// when the maximal walk crosses it.
    ReverseLiteral {
        prefix: &'a [Node],
        literal: &'a str,
        suffix: Option<&'a [Node]>,
        end_offsets: Option<&'a [u32]>,
        case_insensitive: bool,
    },
    ReverseLiteralSet {
        prefix: &'a [Node],
        branches: &'a [Node],
        literals: &'a RequiredLiteralSequence,
        case_insensitive: bool,
    },
    ReverseClassPair {
        prefix: &'a [Node],
        first: &'a [u8],
        second: &'a [u8],
    },
    ForwardClassPair {
        first: &'a [(u8, u8)],
        second: &'a [(u8, u8)],
    },
}

impl RequiredCandidate {
    pub(crate) const fn fact(&self) -> RequiredFact {
        match self {
            Self::Unfiltered(fact)
            | Self::Forward { fact, .. }
            | Self::ReverseLiteral { fact, .. }
            | Self::ReverseLiteralSet { fact, .. }
            | Self::ReverseClassPair { fact, .. }
            | Self::ForwardClassPair { fact, .. } => *fact,
        }
    }

    pub(crate) fn stream(&self) -> CandidateStream<'_> {
        match self {
            Self::Unfiltered(_) => CandidateStream::Unfiltered,
            Self::Forward { start, .. } => CandidateStream::Forward(start),
            Self::ReverseLiteral {
                prefix,
                literal,
                suffix,
                end_offsets,
                case_insensitive,
                ..
            } => CandidateStream::ReverseLiteral {
                prefix,
                literal,
                suffix: suffix.as_deref(),
                end_offsets: end_offsets.as_deref(),
                case_insensitive: *case_insensitive,
            },
            Self::ReverseLiteralSet {
                prefix,
                branches,
                literals,
                case_insensitive,
                ..
            } => CandidateStream::ReverseLiteralSet {
                prefix,
                branches,
                literals,
                case_insensitive: *case_insensitive,
            },
            Self::ReverseClassPair {
                prefix,
                first,
                second,
                ..
            } => CandidateStream::ReverseClassPair {
                prefix,
                first,
                second,
            },
            Self::ForwardClassPair { first, second, .. } => {
                CandidateStream::ForwardClassPair { first, second }
            }
        }
    }

    /// The authoritative [`PlanScore`](super::PlanScore) for this candidate,
    /// computed from the calibrated fact it already carries and scored under the
    /// context its own search direction implies. Selection orders candidates by
    /// this exact value, and the winner's score is what
    /// [`CodegenFacts`](crate::CodegenFacts) reports — there is no second,
    /// diagnostic-only scoring path that could disagree with the chosen one.
    fn plan_score(&self) -> super::PlanScore {
        let fact = self.fact();
        let ctx = super::ScoreContext {
            reverse: matches!(fact.direction, RequiredDirection::Reverse),
            ..super::ScoreContext::default()
        };
        super::score_ctx(&fact, &ctx)
    }
}

/// Required facts computed once for a reduced pattern.
#[derive(Clone, Debug)]
pub(crate) struct RequiredFacts {
    pub(crate) forward: RequiredCandidate,
    pub(crate) selected: RequiredCandidate,
    pub(crate) pure_literals: Option<RequiredLiteralSet>,
    pub(crate) trailing_literal: Option<String>,
    pub(crate) ascii_bytes: BTreeSet<u8>,
    pub(crate) nonempty_ascii_bytes: BTreeSet<u8>,
    pub(crate) classes: Vec<CharClass>,
    /// Calibrated cost score of the selected candidate, surfaced through
    /// [`CodegenFacts`](crate::CodegenFacts) so the selection is diagnosable.
    pub(crate) selection: super::PlanScore,
    /// The chosen candidate together with every enumerated rejected alternative
    /// and its score components, for F1-ready diagnostics (P4/req5).
    pub(crate) comparison: super::CandidateComparison,
}

impl RequiredFacts {
    pub(crate) fn analyze_for_set(root: &Node, bytes: bool) -> Self {
        fn direct_literals(node: &Node, literals: &mut Vec<String>) -> bool {
            match node {
                Node::One(character) => literals.push(character.to_string()),
                Node::Multi(literal) => literals.push(literal.clone()),
                Node::Alternate(branches) => {
                    return branches
                        .iter()
                        .all(|branch| direct_literals(branch, literals));
                }
                _ => return false,
            }
            true
        }

        let mut literals = Vec::new();
        let pure_literals = if direct_literals(root, &mut literals) {
            RequiredLiteralSet::exact_unplanned(literals)
        } else {
            super::super::regex::as_pure_literal_set(root)
        };
        if pure_literals.is_none() {
            return Self::analyze(root, bytes, true);
        }
        let fact = RequiredFact::UNFILTERED;
        let selected = RequiredCandidate::Unfiltered(fact);
        let selection = selected.plan_score();
        Self {
            forward: selected.clone(),
            selected,
            pure_literals,
            trailing_literal: None,
            ascii_bytes: BTreeSet::new(),
            nonempty_ascii_bytes: BTreeSet::new(),
            classes: Vec::new(),
            selection,
            comparison: super::CandidateComparison::single(selection, fact.content),
        }
    }

    pub(crate) fn analyze(root: &Node, bytes: bool, heuristics: bool) -> Self {
        let pure_literals = super::super::regex::as_pure_literal_set(root);
        if heuristics
            && let Some(literals) = pure_literals.as_ref()
            && pure_literal_route_applies(literals)
        {
            let forward = RequiredCandidate::Forward {
                fact: literals.fact(bytes),
                // A pure literal set usually *is* the matcher:
                // `crate::emit::regex`'s literal routes answer the whole
                // pattern with one scan and never ask for a candidate stream.
                // But several of them decline -- a captured pattern, a
                // right-to-left build, and above all the lean re-entry a
                // bounded class sequence takes, which turns heuristics off for
                // the route selection and lands on the continuation-passing
                // matcher -- and that matcher *does* ask. Naming no stream
                // here left it attempting every position for a pattern whose
                // literals are the one thing worth scanning for:
                // `prefilter/ci-substring-hit` and `-miss` both lost their
                // case-insensitive substring scan and rose 13x to 17x.
                //
                // The stream is the ordinary one, `compute_start_opt`, and
                // not a re-derivation from the retained set: the retained set
                // is the *fold and class expansion* of the pattern, and the
                // scanners want the folded needle it expanded from.
                // `(?i)Sherlock Holmes` expands to four alternatives and one
                // `CiSubstring` needle answers all of them; searching the four
                // spends the prefilter's case-variant budget four times over.
                //
                // `fact` still describes the retained set, because the literal
                // routes in `crate::emit::regex` -- which are what normally
                // answer a pure literal set -- search exactly that set and
                // report exactly that plan. The stream is read only where one
                // of those routes declined and the continuation-passing
                // matcher runs instead, and it is that matcher's `next_start`.
                start: compute_start_opt(root, bytes),
                literals: None,
            };
            let selection = forward.plan_score();
            let comparison = super::CandidateComparison::single(selection, forward.fact().content);
            return Self {
                selected: forward.clone(),
                forward,
                selection,
                pure_literals,
                trailing_literal: None,
                ascii_bytes: BTreeSet::new(),
                nonempty_ascii_bytes: BTreeSet::new(),
                classes: Vec::new(),
                comparison,
            };
        }
        let ascii_bytes = required_ascii_bytes(root);
        let nonempty_ascii_bytes = nonempty_required_ascii_bytes(root);
        let classes = required_character_classes(root);
        let trailing_literal = trailing_literal(root);
        if !heuristics {
            return Self {
                forward: RequiredCandidate::Unfiltered(RequiredFact::UNFILTERED),
                selected: RequiredCandidate::Unfiltered(RequiredFact::UNFILTERED),
                pure_literals,
                trailing_literal,
                ascii_bytes,
                nonempty_ascii_bytes,
                classes,
                selection: super::score_default(&RequiredFact::UNFILTERED),
                comparison: super::CandidateComparison::single(
                    super::score_default(&RequiredFact::UNFILTERED),
                    RequiredContent::None,
                ),
            };
        }

        let forward = forward_candidate(compute_start_opt(root, bytes), bytes, None);
        let mut alternatives = Vec::new();
        if let Some((prefix, literal, suffix, case_insensitive)) = detect_reverse_inner(root)
            .map(|(prefix, literal, suffix)| (prefix, literal, suffix, false))
            .or_else(|| {
                detect_reverse_inner_folded(root)
                    .map(|(prefix, literal, suffix)| (prefix, literal, suffix, true))
            })
        {
            let position = reverse_position(suffix);
            let suffix = suffix.map(<[Node]>::to_vec);
            let end_offsets = end_offsets(position, suffix.as_deref(), literal.len(), bytes);
            alternatives.push(RequiredCandidate::ReverseLiteral {
                fact: literal_fact(&literal, case_insensitive, position, prefix.len(), 0, bytes),
                prefix: prefix.to_vec(),
                literal,
                end_offsets,
                suffix,
                case_insensitive,
            });
        }
        if let Some((prefix, branches, literals, case_insensitive)) = detect_reverse_inner_set(root)
            && let Some(literals) = RequiredLiteralSequence::new(literals, false)
        {
            let fact = literal_set_fact(
                &literals.minimized,
                case_insensitive,
                RequiredPosition::VariableOffset,
                RequiredDirection::Reverse,
                prefix.len(),
                bytes,
            );
            alternatives.push(RequiredCandidate::ReverseLiteralSet {
                fact,
                prefix: prefix.to_vec(),
                branches: branches.to_vec(),
                literals,
                case_insensitive,
            });
        }
        let has_reverse_literal = alternatives
            .iter()
            .any(|candidate| matches!(candidate, RequiredCandidate::ReverseLiteral { .. }));
        if !has_reverse_literal
            && let Some((prefix, first, second)) = detect_trailing_classpair(root)
        {
            alternatives.push(RequiredCandidate::ReverseClassPair {
                fact: RequiredFact {
                    position: RequiredPosition::VariableOffset,
                    content: RequiredContent::ClassPair {
                        first_ranges: first.len() as u32,
                        second_ranges: second.len() as u32,
                    },
                    folding: RequiredFolding::Exact,
                    exactness: RequiredExactness::Superset,
                    preference: 0,
                    direction: RequiredDirection::Reverse,
                    candidate_advance: CandidateAdvance::NextPosition,
                    estimated_density: ascii_pair_density(
                        ascii_bytes_density(&first),
                        ascii_bytes_density(&second),
                    ),
                    verification_distance: prefix.len() as u32,
                    verification_cost: prefix.len() as u32 + 2,
                },
                prefix: prefix.to_vec(),
                first,
                second,
            });
        }
        if let Some((first, second)) = leading_ascii_class_pair(root) {
            alternatives.push(RequiredCandidate::ForwardClassPair {
                fact: RequiredFact {
                    position: RequiredPosition::Beginning,
                    content: RequiredContent::ClassPair {
                        first_ranges: first.len() as u32,
                        second_ranges: second.len() as u32,
                    },
                    folding: RequiredFolding::Exact,
                    exactness: RequiredExactness::Superset,
                    preference: 0,
                    direction: RequiredDirection::Forward,
                    candidate_advance: CandidateAdvance::NextPosition,
                    estimated_density: ascii_pair_density(
                        ascii_ranges_density(&first, false),
                        ascii_ranges_density(&second, false),
                    ),
                    verification_distance: 0,
                    verification_cost: 2,
                },
                first,
                second,
            });
        }

        let (selected, comparison) = Self::select_candidate(forward.clone(), alternatives);
        // Report the authoritative `PlanScore` used for selection, not a recomputed score.
        let selection = selected.plan_score();
        Self {
            forward,
            selected,
            pure_literals,
            trailing_literal,
            ascii_bytes,
            nonempty_ascii_bytes,
            classes,
            selection,
            comparison,
        }
    }

    /// Select the winning candidate and, in the same pass, record every
    /// enumerated alternative with its authoritative score so the decision is
    /// inspectable (P4/req5).
    ///
    /// Semantic eligibility is applied first and on its own: a candidate that is
    /// too broad to be worth searching for cannot win, so the cost ranking never
    /// re-decides eligibility (P4). Ineligible candidates are still *reported*
    /// (marked ineligible) rather than silently dropped, so a diagnostic can see
    /// what was rejected and why. The ordering is stable: eligible-before-
    /// ineligible, then the calibrated total, then leftmost-first preference.
    fn select_candidate(
        forward: RequiredCandidate,
        alternatives: Vec<RequiredCandidate>,
    ) -> (RequiredCandidate, super::CandidateComparison) {
        let prefer_forward = (matches!(
            &forward,
            RequiredCandidate::Forward {
                start: StartOpt::FirstSet(_)
                    | StartOpt::ClassRun {
                        min: 1,
                        variable: true,
                        ..
                    },
                ..
            }
        ) && alternatives.iter().any(|candidate| {
            matches!(
                candidate,
                RequiredCandidate::ReverseLiteral {
                    literal,
                    case_insensitive: false,
                    ..
                } if literal.len() == 1 && super::byte_rank(literal.as_bytes()[0]) >= 1_000
            )
        })) || (matches!(
            &forward,
            RequiredCandidate::Forward {
                start: StartOpt::Literals { literals, ci: true },
                ..
            } if !literals.is_empty()
                && literals.len() <= 4
                && literals.iter().all(|lit| lit.len() >= 3)
        ) && alternatives.iter().all(|candidate| {
            matches!(
                candidate,
                RequiredCandidate::ReverseLiteral { literal, .. } if literal.len() == 1
            )
        }));
        let all: Vec<RequiredCandidate> = iter::once(forward).chain(alternatives).collect();
        let mut ranked: Vec<usize> = (0..all.len()).collect();
        ranked.sort_by_key(|&index| {
            (
                !(prefer_forward && index == 0 || candidate_eligible(&all[index])),
                !(prefer_forward && index == 0),
                candidate_score(&all[index]),
            )
        });
        let chosen_index = ranked
            .iter()
            .copied()
            .find(|&index| prefer_forward && index == 0 || candidate_eligible(&all[index]));
        let selected = match chosen_index {
            Some(index) => all[index].clone(),
            None => RequiredCandidate::Unfiltered(RequiredFact::UNFILTERED),
        };
        let chosen = selected.plan_score();

        let mut alternatives = [None; super::MAX_REPORTED_ALTERNATIVES];
        let mut count = 0;
        for &index in &ranked {
            if count >= super::MAX_REPORTED_ALTERNATIVES {
                break;
            }
            let fact = all[index].fact();
            alternatives[count] = Some(super::AlternativeScore {
                content: fact.content,
                direction: fact.direction,
                eligible: prefer_forward && index == 0 || candidate_eligible(&all[index]),
                chosen: chosen_index == Some(index),
                score: all[index].plan_score(),
            });
            count += 1;
        }
        let comparison = super::CandidateComparison {
            chosen,
            alternatives,
            count,
            truncated: ranked.len() > super::MAX_REPORTED_ALTERNATIVES,
        };
        (selected, comparison)
    }

    pub(crate) fn leading_literal(&self) -> Option<String> {
        match &self.forward {
            RequiredCandidate::Forward {
                start: StartOpt::Literal(characters),
                ..
            } => Some(characters.iter().collect()),
            RequiredCandidate::Forward {
                start: StartOpt::Literals { literals, .. },
                ..
            } if literals.len() == 1 => literals.first().cloned(),
            _ => None,
        }
    }
}

fn candidate_eligible(candidate: &RequiredCandidate) -> bool {
    super::eligible(&candidate.fact())
        || matches!(
            candidate,
            RequiredCandidate::Forward {
                start: StartOpt::ClassRun { .. }
                    | StartOpt::CharClassRun { .. }
                    | StartOpt::FirstSet(_),
                ..
            }
        )
}

/// Selection key for one eligible candidate: policy preference first, then the
/// calibrated cost total, then original preference order as the final tiebreak.
///
/// The policy dimension keeps the two forward strategies that are chosen for
/// reasons the cost model does not encode — an anchored start has no candidate
/// to be denser than, and a long leading literal is the shape prefilters exist
/// for — ahead of everything else. Within a policy tier the calibrated
/// [`PlanScore::total`](super::PlanScore::total) orders plans, using the *same*
/// authoritative score [`RequiredCandidate::plan_score`] reports through
/// `CodegenFacts`, so the chosen candidate's reported score is exactly the one
/// selection compared. The final `preference` term is a deterministic,
/// leftmost-first tie-break so equal-cost candidates order stably.
fn candidate_score(candidate: &RequiredCandidate) -> (u32, u64, u32) {
    let fact = candidate.fact();
    (
        u32::from(!is_policy_preferred_forward(candidate)),
        candidate.plan_score().total,
        fact.preference,
    )
}

fn is_policy_preferred_forward(candidate: &RequiredCandidate) -> bool {
    matches!(
        candidate,
        RequiredCandidate::Forward {
            start: StartOpt::AnchoredStart | StartOpt::LineStart,
            ..
        }
    ) || matches!(
        candidate,
        RequiredCandidate::Forward {
            start: StartOpt::Literal(literal),
            fact:
                RequiredFact {
                    folding: RequiredFolding::Exact,
                    ..
                },
            ..
        } if literal.len() >= 3
    )
}

/// Whether one of `crate::emit::regex`'s pure-literal routes would actually
/// answer this set, which is what makes reporting its fact -- and stopping the
/// candidate comparison there -- the right thing to do.
///
/// The short circuit below exists because those routes search the set itself
/// and need no comparison against anything else. A set they decline is a
/// different situation: the matcher is the ordinary one, and it deserves the
/// same enumeration every other pattern gets. `(?i)status=201[ ]` folds down to
/// one literal, so no route takes it, and stopping here hid the reverse inner
/// literal `=201 ` that the log corpus makes 46x more selective than a
/// case-insensitive scan for `status=` (`prefilter/ci-substring-logs`).
///
/// The two conditions mirror the two routes exactly -- a single
/// case-sensitive literal, or a folded set with a scanner behind it -- so the
/// question asked here and the branch taken there cannot drift apart.
pub(crate) fn pure_literal_route_applies(set: &RequiredLiteralSet) -> bool {
    let literals = &set.sequence.original;
    if literals.iter().any(String::is_empty) {
        return false;
    }
    if literals.len() < 2 {
        return !set.case_insensitive && literals.len() == 1;
    }
    if !set.case_insensitive
        && literals.len() > 64
        && literals.iter().all(|literal| literal.len() >= 8)
    {
        return true;
    }
    // The same poison test every other literal candidate passes before it is
    // scanned for. A set this route reaches is not read from the pattern, it is
    // *expanded* from it, so it grows where nothing in the source looks like an
    // alternation: `a?a?...a{16}b` enumerates one alternative per optional `a`
    // and the direct set scan runs 5.3x slower than the reverse inner literal
    // it displaced (`stress optional-chain-failure`). Beyond the scanner's
    // width, or with a one-byte alternative common enough to fire everywhere,
    // there is nothing left for a literal search to skip.
    !poisonous_literals(literals)
        && super::super::regex::folded_literals_have_a_scanner(literals, set.case_insensitive)
}

fn forward_candidate(
    start: StartOpt,
    bytes: bool,
    exact_literals: Option<&[String]>,
) -> RequiredCandidate {
    if let StartOpt::Literals { literals, ci } = &start {
        let exact = exact_literals.is_some_and(|exact| exact == literals);
        let Some(sequence) = RequiredLiteralSequence::new(literals.clone(), exact) else {
            return RequiredCandidate::Unfiltered(RequiredFact::UNFILTERED);
        };
        let fact = RequiredFact {
            exactness: if exact {
                RequiredExactness::Exact
            } else {
                RequiredExactness::Superset
            },
            ..literal_set_fact(
                &sequence.scan,
                *ci,
                RequiredPosition::Beginning,
                RequiredDirection::Forward,
                0,
                bytes,
            )
        };
        return RequiredCandidate::Forward {
            fact,
            // Lowering uses the capacity-fit scan set the cost model scored. If scanner capacity
            // truncates the minimized set, verification still runs behind those retained prefixes.
            start: StartOpt::Literals {
                literals: sequence.scan.clone(),
                ci: *ci,
            },
            literals: Some(sequence),
        };
    }
    let (fact, literals) = match &start {
        StartOpt::AnchoredStart => (
            RequiredFact {
                position: RequiredPosition::Beginning,
                estimated_density: 0,
                verification_cost: 1,
                ..RequiredFact::UNFILTERED
            },
            None,
        ),
        StartOpt::LineStart => (
            RequiredFact {
                position: RequiredPosition::LineStart,
                estimated_density: 20,
                verification_cost: 1,
                ..RequiredFact::UNFILTERED
            },
            None,
        ),
        StartOpt::Literal(literal) => {
            let literal = literal.iter().collect::<String>();
            (
                RequiredFact {
                    exactness: if exact_literals
                        .is_some_and(|exact| exact == slice::from_ref(&literal))
                    {
                        RequiredExactness::Exact
                    } else {
                        RequiredExactness::Superset
                    },
                    ..literal_fact(&literal, false, RequiredPosition::Beginning, 0, 0, bytes)
                },
                None,
            )
        }
        StartOpt::Literals { .. } => unreachable!("literal sets are normalized above"),
        StartOpt::FirstSet(classes) => (
            RequiredFact {
                position: RequiredPosition::Beginning,
                content: RequiredContent::Class {
                    ranges: classes.iter().map(|class| class.items.len() as u32).sum(),
                    run: 1,
                },
                exactness: RequiredExactness::Superset,
                estimated_density: ascii_classes_density(classes),
                verification_cost: 1,
                ..RequiredFact::UNFILTERED
            },
            None,
        ),
        StartOpt::ClassRun {
            ranges,
            include_high,
            min,
            ..
        } => (
            RequiredFact {
                position: RequiredPosition::Beginning,
                content: RequiredContent::Class {
                    ranges: ranges.len() as u32,
                    run: *min,
                },
                exactness: RequiredExactness::Superset,
                estimated_density: run_density(ascii_ranges_density(ranges, *include_high), *min),
                verification_cost: *min,
                ..RequiredFact::UNFILTERED
            },
            None,
        ),
        StartOpt::CharClassRun { class, min } => (
            RequiredFact {
                position: RequiredPosition::Beginning,
                content: RequiredContent::Class {
                    ranges: class.items.len() as u32,
                    run: *min,
                },
                exactness: RequiredExactness::Superset,
                estimated_density: run_density(ascii_class_density(class), *min),
                verification_cost: *min,
                ..RequiredFact::UNFILTERED
            },
            None,
        ),
        StartOpt::None => (RequiredFact::UNFILTERED, None),
    };
    RequiredCandidate::Forward {
        fact,
        start,
        literals,
    }
}

/// Structural density charged to a class for the *non-ASCII* text it can match.
///
/// The calibrated [`byte_rank`](super::byte_rank) covers the ASCII range from a
/// documented corpus, but the compiler cannot know the encoding of an unseen
/// haystack, so a class's non-ASCII reach is estimated structurally from how
/// wide that reach is rather than from a frequency table. This is deliberately
/// *not* the sparse English proxy P4 removes — it is a width estimate — so it is
/// kept as the non-ASCII term and composed with the calibrated ASCII rank. A
/// class that reaches high bytes it cannot bound (a builtin, negation, or set
/// operation) is charged the full high-reach density so it is treated as broad.
fn non_ascii_class_density(class: &CharClass) -> u32 {
    if class.negated || !class.ops.is_empty() {
        return HIGH_REACH_DENSITY;
    }
    class
        .items
        .iter()
        .try_fold(0u32, |density, item| match item {
            ClassItem::Range(_, hi) if *hi < '\u{80}' => Some(density),
            ClassItem::Range(lo, hi) => {
                let lo = u32::from(*lo).max(0x80);
                Some(density.saturating_add((u32::from(*hi) + 1 - lo).saturating_mul(10)))
            }
            ClassItem::Builtin(_) => None,
        })
        .unwrap_or(HIGH_REACH_DENSITY)
        .min(HIGH_REACH_DENSITY)
}

/// Density charged for an unbounded or unmeasurable high-byte reach. Equal to
/// the eligibility ceiling so such a candidate is treated as too broad to
/// prefilter, matching the pre-calibration behavior for high-reaching classes.
const HIGH_REACH_DENSITY: u32 = 4_000;

fn ascii_bytes_density(bytes: &[u8]) -> u32 {
    let mut mask = 0u128;
    for &b in bytes {
        if b < 0x80 {
            mask |= 1u128 << b;
        }
    }
    class_mask_rank(mask, false)
}

fn ascii_pair_density(first: u32, second: u32) -> u32 {
    first
        .saturating_mul(second)
        .checked_div(total_ascii_rank())
        .unwrap_or(0)
}

fn ascii_ranges_density(ranges: &[(u8, u8)], include_high: bool) -> u32 {
    let mut mask = 0u128;
    for &(lo, hi) in ranges {
        if lo < 0x80 && lo <= hi {
            let hi_ascii = hi.min(0x7F);
            mask |= (u128::MAX << lo) & (u128::MAX >> (127 - hi_ascii));
        }
    }
    let ascii = class_mask_rank(mask, false);
    if include_high {
        ascii.saturating_add(HIGH_REACH_DENSITY)
    } else {
        ascii
    }
}

fn ascii_class_density(class: &CharClass) -> u32 {
    class_mask_rank(class.ascii_mask(), false).saturating_add(non_ascii_class_density(class))
}

pub(crate) fn ascii_classes_density(classes: &[CharClass]) -> u32 {
    let mask = classes
        .iter()
        .fold(0u128, |acc, class| acc | class.ascii_mask());
    let ascii = class_mask_rank(mask, false);
    ascii.saturating_add(
        classes
            .iter()
            .map(non_ascii_class_density)
            .sum::<u32>()
            .min(HIGH_REACH_DENSITY),
    )
}

fn literal_fact(
    literal: &str,
    case_insensitive: bool,
    position: RequiredPosition,
    distance: usize,
    preference: usize,
    bytes_mode: bool,
) -> RequiredFact {
    RequiredFact {
        position,
        content: RequiredContent::Literal {
            bytes: literal_needle(bytes_mode, literal).len() as u32,
        },
        folding: if case_insensitive {
            if literal.is_ascii() {
                RequiredFolding::Ascii
            } else {
                RequiredFolding::Unicode
            }
        } else {
            RequiredFolding::Exact
        },
        exactness: RequiredExactness::Superset,
        preference: preference as u32,
        direction: if matches!(position, RequiredPosition::Beginning) {
            RequiredDirection::Forward
        } else {
            RequiredDirection::Reverse
        },
        candidate_advance: CandidateAdvance::NextPosition,
        estimated_density: best_literal_plan(&[literal.to_string()], case_insensitive).density,
        verification_distance: distance as u32,
        verification_cost: distance as u32 + literal.len() as u32,
    }
}

struct TrailingLiteral {
    literal: String,
    complete: bool,
}

fn trailing_literal_proof(root: &Node) -> TrailingLiteral {
    match root {
        Node::One(character) => TrailingLiteral {
            literal: character.to_string(),
            complete: true,
        },
        Node::Multi(literal) => TrailingLiteral {
            literal: literal.clone(),
            complete: true,
        },
        Node::Anchor(_) | Node::Boundary(_) | Node::Empty => TrailingLiteral {
            literal: String::new(),
            complete: true,
        },
        Node::Atomic(child) | Node::Capture { child, .. } => trailing_literal_proof(child),
        Node::Concatenate(nodes) => {
            let mut literal = String::new();
            let mut complete = true;
            for node in nodes.iter().rev() {
                let suffix = trailing_literal_proof(node);
                literal.insert_str(0, &suffix.literal);
                if !suffix.complete {
                    complete = false;
                    break;
                }
            }
            TrailingLiteral { literal, complete }
        }
        _ => TrailingLiteral {
            literal: String::new(),
            complete: false,
        },
    }
}

fn trailing_literal(root: &Node) -> Option<String> {
    let proof = trailing_literal_proof(root);
    (!proof.literal.is_empty()).then_some(proof.literal)
}

fn literal_set_fact(
    literals: &[String],
    case_insensitive: bool,
    position: RequiredPosition,
    direction: RequiredDirection,
    distance: usize,
    bytes_mode: bool,
) -> RequiredFact {
    RequiredFact {
        position,
        content: RequiredContent::LiteralSet {
            alternatives: literals.len() as u32,
            min_bytes: literals
                .iter()
                .map(|literal| literal_needle(bytes_mode, literal).len())
                .min()
                .unwrap_or(0) as u32,
        },
        folding: if case_insensitive {
            if literals.iter().all(|literal| literal.is_ascii()) {
                RequiredFolding::Ascii
            } else {
                RequiredFolding::Unicode
            }
        } else {
            RequiredFolding::Exact
        },
        exactness: RequiredExactness::Superset,
        preference: 0,
        direction,
        candidate_advance: CandidateAdvance::NextPosition,
        estimated_density: best_literal_plan(literals, case_insensitive).density,
        verification_distance: distance as u32,
        verification_cost: distance as u32 + literals.len() as u32,
    }
}

fn reverse_position(suffix: Option<&[Node]>) -> RequiredPosition {
    let Some(suffix) = suffix else {
        return RequiredPosition::VariableOffset;
    };
    match end_anchor_kind(&Node::Concatenate(suffix.to_vec())) {
        Some(AnchorKind::End) => RequiredPosition::End,
        Some(AnchorKind::EndZ | AnchorKind::EndZAny(_)) => RequiredPosition::EndZ,
        _ if is_literal_sequence(suffix) => RequiredPosition::Suffix,
        _ => RequiredPosition::VariableOffset,
    }
}

fn end_offsets(
    position: RequiredPosition,
    suffix: Option<&[Node]>,
    literal_bytes: usize,
    bytes: bool,
) -> Option<Vec<u32>> {
    if !matches!(position, RequiredPosition::End | RequiredPosition::EndZ) {
        return None;
    }
    let suffix = Node::Concatenate(suffix?.to_vec());
    let width = fixed_byte_width(&suffix, bytes)?.checked_sub(literal_bytes as u32)?;
    let extra = if matches!(position, RequiredPosition::EndZ) {
        4
    } else {
        0
    };
    Some((0..=extra).rev().map(|ending| width + ending).collect())
}

fn is_literal_sequence(nodes: &[Node]) -> bool {
    nodes.iter().all(|node| match node {
        Node::One(_) | Node::Multi(_) => true,
        Node::Atomic(inner) => is_literal_sequence(slice::from_ref(inner)),
        _ => false,
    })
}

#[cfg(test)]
impl CandidateStream<'_> {
    fn next_ascii(self, haystack: &[u8], start: usize) -> Option<usize> {
        match self {
            Self::Unfiltered => (start <= haystack.len()).then_some(start),
            Self::Forward(start_opt) => next_forward_ascii(start_opt, haystack, start),
            Self::ReverseLiteral {
                prefix,
                literal,
                end_offsets,
                case_insensitive,
                ..
            } => {
                let needle = literal.as_bytes();
                if let Some(offsets) = end_offsets {
                    offsets
                        .iter()
                        .filter_map(|offset| {
                            let literal_end = haystack.len().checked_sub(*offset as usize)?;
                            let literal_at = literal_end.checked_sub(needle.len())?;
                            (literal_at >= start
                                && bytes_equal(
                                    haystack.get(literal_at..literal_end)?,
                                    needle,
                                    case_insensitive,
                                ))
                            .then_some(literal_at)
                        })
                        .find_map(|literal_at| {
                            reverse_ascii_prefix_start(prefix, haystack, literal_at)
                        })
                        .map(|candidate| candidate.max(start))
                } else {
                    let mut at = start;
                    loop {
                        let literal_at = next_literal(haystack, at, needle, case_insensitive)?;
                        if let Some(candidate) =
                            reverse_ascii_prefix_start(prefix, haystack, literal_at)
                        {
                            return Some(candidate.max(start));
                        }
                        // A failed backward walk rejects only *this* occurrence,
                        // exactly as the emitted loop does: it resumes the
                        // literal search one byte past it rather than giving up,
                        // which is what keeps a later valid start reachable.
                        at = literal_at + 1;
                    }
                }
            }
            Self::ReverseLiteralSet {
                prefix,
                literals,
                case_insensitive,
                ..
            } => {
                let mut at = start;
                loop {
                    let literal_at = literals
                        .minimized
                        .iter()
                        .filter_map(|literal| {
                            next_literal(haystack, at, literal.as_bytes(), case_insensitive)
                        })
                        .min()?;
                    if let Some(candidate) =
                        reverse_ascii_prefix_start(prefix, haystack, literal_at)
                    {
                        return Some(candidate.max(start));
                    }
                    at = literal_at + 1;
                }
            }
            Self::ReverseClassPair {
                prefix,
                first,
                second,
            } => {
                for second_at in start.max(1)..haystack.len() {
                    if second.contains(&haystack[second_at])
                        && first.contains(&haystack[second_at - 1])
                        && let Some(candidate) =
                            reverse_ascii_prefix_start(prefix, haystack, second_at - 1)
                    {
                        return Some(candidate.max(start));
                    }
                }
                None
            }
            Self::ForwardClassPair { first, second } => (start..haystack.len()).find(|&at| {
                haystack
                    .get(at)
                    .is_some_and(|byte| range_member(first, *byte))
                    && haystack
                        .get(at + 1)
                        .is_some_and(|byte| range_member(second, *byte))
            }),
        }
    }
}

#[cfg(test)]
fn next_forward_ascii(start_opt: &StartOpt, haystack: &[u8], start: usize) -> Option<usize> {
    match start_opt {
        StartOpt::AnchoredStart => (start == 0).then_some(0),
        StartOpt::LineStart => {
            (start..=haystack.len()).find(|&at| at == 0 || haystack.get(at - 1) == Some(&b'\n'))
        }
        StartOpt::Literal(literal) => {
            let needle = literal.iter().collect::<String>();
            next_literal(haystack, start, needle.as_bytes(), false)
        }
        StartOpt::Literals { literals, ci } => literals
            .iter()
            .filter_map(|literal| next_literal(haystack, start, literal.as_bytes(), *ci))
            .min(),
        StartOpt::FirstSet(classes) => (start..haystack.len()).find(|&at| {
            classes
                .iter()
                .any(|class| class.contains(haystack[at] as char))
        }),
        StartOpt::ClassRun {
            ranges,
            include_high,
            min,
            ..
        } => {
            let min = *min as usize;
            (start..haystack.len()).find(|&at| {
                haystack.get(at..at + min).is_some_and(|window| {
                    window
                        .iter()
                        .all(|byte| (*include_high && *byte >= 0x80) || range_member(ranges, *byte))
                })
            })
        }
        StartOpt::CharClassRun { class, min } => {
            let min = *min as usize;
            (start..haystack.len()).find(|&at| {
                haystack
                    .get(at..at + min)
                    .is_some_and(|window| window.iter().all(|byte| class.contains(*byte as char)))
            })
        }
        StartOpt::None => (start <= haystack.len()).then_some(start),
    }
}

#[cfg(test)]
fn next_literal(haystack: &[u8], start: usize, needle: &[u8], folded: bool) -> Option<usize> {
    (start..=haystack.len().saturating_sub(needle.len())).find(|&at| {
        haystack
            .get(at..at + needle.len())
            .is_some_and(|value| bytes_equal(value, needle, folded))
    })
}

#[cfg(test)]
fn bytes_equal(value: &[u8], expected: &[u8], folded: bool) -> bool {
    if folded {
        value.eq_ignore_ascii_case(expected)
    } else {
        value == expected
    }
}

#[cfg(test)]
fn range_member(ranges: &[(u8, u8)], byte: u8) -> bool {
    ranges.iter().any(|(lo, hi)| byte >= *lo && byte <= *hi)
}

#[cfg(test)]
fn reverse_ascii_prefix_start(prefix: &[Node], haystack: &[u8], end: usize) -> Option<usize> {
    prefix.iter().rev().try_fold(end, |cursor, node| {
        reverse_ascii_node(node, haystack, cursor)
    })
}

#[cfg(test)]
fn reverse_ascii_node(node: &Node, haystack: &[u8], end: usize) -> Option<usize> {
    match node {
        Node::One(character) if character.is_ascii() => {
            (end > 0 && haystack[end - 1] == *character as u8).then_some(end - 1)
        }
        Node::Multi(literal) if literal.is_ascii() => {
            let start = end.checked_sub(literal.len())?;
            (haystack.get(start..end) == Some(literal.as_bytes())).then_some(start)
        }
        Node::Set(class) => {
            (end > 0 && class.contains(haystack[end - 1] as char)).then_some(end - 1)
        }
        Node::SingleLoop { unit, min, max, .. } => {
            let mut cursor = end;
            let mut count = 0;
            while cursor > 0 && count < *max && ascii_unit_member(unit, haystack[cursor - 1]) {
                cursor -= 1;
                count += 1;
            }
            (count >= *min).then_some(cursor)
        }
        Node::Concatenate(children) => children.iter().rev().try_fold(end, |cursor, child| {
            reverse_ascii_node(child, haystack, cursor)
        }),
        Node::Capture { child, .. } | Node::Atomic(child) => {
            reverse_ascii_node(child, haystack, end)
        }
        Node::Anchor(_) | Node::Boundary(_) | Node::Empty => Some(end),
        _ => None,
    }
}

#[cfg(test)]
fn ascii_unit_member(unit: &crate::ast::SingleUnit, byte: u8) -> bool {
    match unit {
        crate::ast::SingleUnit::One(character) => character.is_ascii() && *character as u8 == byte,
        crate::ast::SingleUnit::Notone(character) => {
            !character.is_ascii() || *character as u8 != byte
        }
        crate::ast::SingleUnit::Set(class) => class.contains(byte as char),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::{INFINITE, LoopKind, SingleUnit};

    fn capture(child: Node) -> Node {
        Node::Capture {
            number: 1,
            name: None,
            child: Box::new(child),
        }
    }

    fn variable_a_run() -> Node {
        Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        }
    }

    #[test]
    fn trailing_literal_crosses_wrappers_only_when_the_child_is_fully_literal() {
        let variable_prefix = Node::Concatenate(vec![variable_a_run(), Node::One('b')]);
        for wrapped in [
            capture(variable_prefix.clone()),
            Node::Atomic(Box::new(variable_prefix.clone())),
            capture(Node::Atomic(Box::new(variable_prefix))),
        ] {
            let root = Node::Concatenate(vec![
                Node::One('X'),
                wrapped,
                Node::Anchor(crate::ast::AnchorKind::End),
            ]);
            assert_eq!(trailing_literal(&root).as_deref(), Some("b"));
        }

        let fully_literal = Node::Concatenate(vec![
            Node::One('X'),
            capture(Node::Atomic(Box::new(Node::Multi("ab".into())))),
            Node::Anchor(crate::ast::AnchorKind::End),
        ]);
        assert_eq!(trailing_literal(&fully_literal).as_deref(), Some("Xab"));
    }

    #[test]
    fn trailing_literal_stops_at_nested_alternation_boundaries() {
        let alternatives = Node::Alternate(vec![Node::One('a'), Node::Multi("aa".into())]);
        let wrapped = capture(Node::Atomic(Box::new(Node::Concatenate(vec![
            alternatives,
            Node::Multi("yz".into()),
        ]))));
        let root = Node::Concatenate(vec![
            Node::One('X'),
            wrapped,
            Node::Anchor(crate::ast::AnchorKind::End),
        ]);
        assert_eq!(trailing_literal(&root).as_deref(), Some("yz"));

        let trailing_alternation = Node::Concatenate(vec![
            Node::One('X'),
            capture(Node::Atomic(Box::new(Node::Alternate(vec![
                Node::One('a'),
                Node::One('b'),
            ])))),
            Node::Anchor(crate::ast::AnchorKind::End),
        ]);
        assert_eq!(trailing_literal(&trailing_alternation), None);
    }

    fn broad_run() -> Node {
        let mut class = CharClass::default();
        class.items.push(ClassItem::Range('a', 'z'));
        Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        }
    }

    fn haystacks(alphabet: &[u8], max_len: usize) -> Vec<Vec<u8>> {
        fn extend(output: &mut Vec<Vec<u8>>, alphabet: &[u8], current: &mut Vec<u8>, max: usize) {
            output.push(current.clone());
            if current.len() == max {
                return;
            }
            for &byte in alphabet {
                current.push(byte);
                extend(output, alphabet, current, max);
                current.pop();
            }
        }

        let mut output = Vec::new();
        extend(&mut output, alphabet, &mut Vec::new(), max_len);
        output
    }

    fn class(ranges: &[(char, char)]) -> CharClass {
        let mut class = CharClass::default();
        class
            .items
            .extend(ranges.iter().map(|&(lo, hi)| ClassItem::Range(lo, hi)));
        class
    }

    fn folded(character: char) -> Node {
        Node::Set(class(&[
            (
                character.to_ascii_lowercase(),
                character.to_ascii_lowercase(),
            ),
            (
                character.to_ascii_uppercase(),
                character.to_ascii_uppercase(),
            ),
        ]))
    }

    fn literal_set_match(
        haystack: &[u8],
        start: usize,
        literals: &[&[u8]],
        folded: bool,
        suffix: &[u8],
    ) -> Option<usize> {
        literals.iter().find_map(|literal| {
            let literal_end = start.checked_add(literal.len())?;
            let end = literal_end.checked_add(suffix.len())?;
            let actual = haystack.get(start..literal_end)?;
            (bytes_equal(actual, literal, folded) && haystack.get(literal_end..end) == Some(suffix))
                .then_some(end)
        })
    }

    fn literal_set_class_tail_match(
        haystack: &[u8],
        start: usize,
        literals: &[&[u8]],
        folded: bool,
        tail_members: &[u8],
    ) -> Option<usize> {
        literals.iter().find_map(|literal| {
            let literal_end = start.checked_add(literal.len())?;
            let end = literal_end.checked_add(1)?;
            let actual = haystack.get(start..literal_end)?;
            (bytes_equal(actual, literal, folded)
                && haystack
                    .get(literal_end)
                    .is_some_and(|byte| tail_members.contains(byte)))
            .then_some(end)
        })
    }

    fn greedy_run_tail_match(
        haystack: &[u8],
        start: usize,
        members: &[u8],
        min: usize,
        tails: &[&[u8]],
        folded: bool,
        allowed_end_suffixes: &[&[u8]],
    ) -> Option<usize> {
        let mut tail_at = start;
        while haystack
            .get(tail_at)
            .is_some_and(|byte| members.contains(byte))
        {
            tail_at += 1;
        }
        if tail_at - start < min {
            return None;
        }
        tails.iter().find_map(|tail| {
            let tail_end = tail_at.checked_add(tail.len())?;
            let actual = haystack.get(tail_at..tail_end)?;
            if !bytes_equal(actual, tail, folded) {
                return None;
            }
            (allowed_end_suffixes.is_empty()
                || allowed_end_suffixes
                    .iter()
                    .any(|suffix| haystack.get(tail_end..) == Some(*suffix)))
            .then_some(tail_end)
        })
    }

    fn greedy_run_literal_class_match(
        haystack: &[u8],
        start: usize,
        members: &[u8],
        min: usize,
        literal: &[u8],
        folded: bool,
        tail_members: &[u8],
    ) -> Option<usize> {
        let mut literal_at = start;
        while haystack
            .get(literal_at)
            .is_some_and(|byte| members.contains(byte))
        {
            literal_at += 1;
        }
        if literal_at - start < min {
            return None;
        }
        let literal_end = literal_at.checked_add(literal.len())?;
        let end = literal_end.checked_add(1)?;
        (haystack
            .get(literal_at..literal_end)
            .is_some_and(|actual| bytes_equal(actual, literal, folded))
            && haystack
                .get(literal_end)
                .is_some_and(|byte| tail_members.contains(byte)))
        .then_some(end)
    }

    fn fixed_class_run_match(
        haystack: &[u8],
        start: usize,
        members: &[u8],
        width: usize,
        suffix: &[u8],
    ) -> Option<usize> {
        let run_end = start.checked_add(width)?;
        let end = run_end.checked_add(suffix.len())?;
        (haystack
            .get(start..run_end)
            .is_some_and(|run| run.iter().all(|byte| members.contains(byte)))
            && haystack.get(run_end..end) == Some(suffix))
        .then_some(end)
    }

    fn oracle_find_starts(
        haystack: &[u8],
        matcher: impl Fn(&[u8], usize) -> Option<usize>,
    ) -> Vec<usize> {
        let mut starts = Vec::new();
        let mut search = 0;
        while search <= haystack.len() {
            let Some((start, end)) = (search..=haystack.len())
                .find_map(|start| matcher(haystack, start).map(|end| (start, end)))
            else {
                break;
            };
            starts.push(start);
            search = if end > start { end } else { start + 1 };
        }
        starts
    }

    fn selected_stream_find_starts(
        root: &Node,
        haystack: &[u8],
        matcher: impl Fn(&[u8], usize) -> Option<usize>,
    ) -> (Vec<usize>, Vec<usize>) {
        let facts = RequiredFacts::analyze(root, false, true);
        let stream = facts.selected.stream();
        let mut visited = Vec::new();
        let mut accepted = Vec::new();
        let mut search = 0;
        while search <= haystack.len() {
            let Some(candidate) = stream.next_ascii(haystack, search) else {
                break;
            };
            assert!(candidate >= search);
            visited.push(candidate);
            if let Some(end) = matcher(haystack, candidate) {
                accepted.push(candidate);
                search = if end > candidate { end } else { candidate + 1 };
            } else {
                search = candidate + 1;
            }
        }
        (visited, accepted)
    }

    fn assert_selected_stream_superset(
        family: &str,
        root: &Node,
        haystack: &[u8],
        matcher: impl Copy + Fn(&[u8], usize) -> Option<usize>,
        expected_stream: impl FnOnce(CandidateStream<'_>) -> bool,
    ) {
        let valid = oracle_find_starts(haystack, matcher);
        let facts = RequiredFacts::analyze(root, false, true);
        let stream = facts.selected.stream();
        assert!(expected_stream(stream), "{family} selected {stream:?}");
        let (visited, accepted) = selected_stream_find_starts(root, haystack, matcher);
        assert_eq!(
            accepted, valid,
            "{family} changed leftmost-first non-overlapping matches in {haystack:?}"
        );
        assert!(
            valid.iter().all(|start| visited.contains(start)),
            "{family} missed a valid start in {haystack:?}: valid={valid:?}, visited={visited:?}"
        );
    }

    #[test]
    fn preference_minimization_keeps_original_and_only_drops_shadowed_later_literals() {
        let original = vec!["ab".into(), "abc".into(), "ax".into(), "a".into()];
        let sequence = RequiredLiteralSequence::new(original.clone(), true).unwrap();
        assert_eq!(sequence.original, original);
        assert_eq!(sequence.minimized, vec!["ab", "ax", "a"]);
        assert!(sequence.exact);
    }

    #[test]
    fn preference_minimization_preserves_the_first_matching_branch() {
        let alphabet = ["", "a", "ab", "b", "ba"];
        for first in alphabet {
            for second in alphabet {
                for third in alphabet {
                    let original = vec![first.into(), second.into(), third.into()];
                    if original.iter().any(String::is_empty) {
                        continue;
                    }
                    let minimized = minimize_by_preference(&original);
                    for haystack in alphabet {
                        let expected = original
                            .iter()
                            .position(|literal| haystack.starts_with(literal));
                        let actual = minimized
                            .iter()
                            .filter_map(|literal| {
                                original
                                    .iter()
                                    .position(|candidate| candidate == literal)
                                    .filter(|_| haystack.starts_with(literal))
                            })
                            .min();
                        assert_eq!(actual, expected, "{original:?} on {haystack:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn empty_and_dense_single_byte_sequences_are_rejected() {
        assert!(RequiredLiteralSequence::new(vec![String::new()], false).is_none());
        assert!(RequiredLiteralSequence::new(vec!["e".into(), "t".into()], false).is_none());
    }

    #[test]
    fn analysis_retains_original_literals_but_lowers_the_safe_minimum() {
        let root = Node::Alternate(vec![
            Node::Multi("ab".into()),
            Node::Multi("abc".into()),
            Node::Multi("ax".into()),
        ]);
        let facts = RequiredFacts::analyze(&root, false, true);
        // The stream is the ordinary leading-literal one rather than nothing:
        // a pure literal set is normally answered by `crate::emit::regex`'s
        // literal routes, which read the fact and never a stream, but the
        // routes that decline hand the pattern to the continuation-passing
        // matcher -- and that matcher's `next_start` is exactly this. Naming
        // no stream left those patterns attempting every position.
        let RequiredCandidate::Forward {
            start: StartOpt::Literals { ci: false, .. },
            literals: None,
            ..
        } = facts.selected
        else {
            panic!("expected a normalized literal-set candidate");
        };
        let sequence = &facts.pure_literals.unwrap().sequence;
        assert_eq!(sequence.original, vec!["ab", "abc", "ax"]);
        assert!(sequence.minimized.is_empty());
        assert!(sequence.scan.is_empty());
        assert!(sequence.exact);

        let inexact = Node::Concatenate(vec![
            root,
            Node::SingleLoop {
                unit: SingleUnit::Set(CharClass::single('0')),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
        ]);
        let inexact_facts = RequiredFacts::analyze(&inexact, false, true);
        let RequiredCandidate::Forward {
            literals: Some(sequence),
            ..
        } = inexact_facts.selected
        else {
            panic!("expected an inexact leading literal sequence");
        };
        assert!(!sequence.exact);
    }

    #[test]
    fn best_literal_plan_scan_set_is_retained_and_consumed_by_lowering() {
        // A set within scanner capacity keeps its full minimized set as the scan
        // set, and the forward candidate's lowering stream carries exactly that.
        let small = Node::Concatenate(vec![
            Node::Alternate(vec![
                Node::Multi("alpha".into()),
                Node::Multi("bravo".into()),
                Node::Multi("charlie".into()),
            ]),
            broad_run(),
        ]);
        let facts = RequiredFacts::analyze(&small, false, true);
        let RequiredCandidate::Forward {
            start: StartOpt::Literals { literals, .. },
            literals: Some(sequence),
            ..
        } = facts.selected
        else {
            panic!("expected a normalized literal-set candidate");
        };
        assert_eq!(sequence.scan, sequence.minimized);
        // The stream lowering searches for the retained scan set, not a
        // re-derivation.
        assert_eq!(literals, sequence.scan);
        assert_eq!(
            sequence.scan,
            super::super::best_literal_plan(&sequence.minimized, false).literals
        );

        // An over-capacity shared-prefix set is truncated to fit, and the
        // retained scan set is that truncation — the literals are not discarded,
        // and the lowering stream consumes the retained set.
        let branches: Vec<Node> = (0..12)
            .map(|i| Node::Multi(format!("command_variant_{i:02}")))
            .collect();
        let big = Node::Concatenate(vec![Node::Alternate(branches), broad_run()]);
        let facts = RequiredFacts::analyze(&big, false, true);
        if let RequiredCandidate::Forward {
            start: StartOpt::Literals { literals, .. },
            literals: Some(sequence),
            ..
        } = facts.selected
        {
            assert!(
                sequence.original.len() > sequence.scan.len().max(8) || sequence.scan.len() <= 8
            );
            assert_eq!(
                sequence.scan,
                super::super::best_literal_plan(&sequence.minimized, false).literals
            );
            // The lowering stream is the retained scan set, never the discarded
            // full minimized set when they differ.
            assert_eq!(literals, sequence.scan);
        }
    }

    #[test]
    fn candidate_comparison_reports_chosen_and_rejected_alternatives() {
        // `[a-b]{4}z` enumerates a forward class-run candidate and a reverse
        // literal candidate for the rare `z`. The comparison must list both,
        // mark exactly one chosen, agree with the reported selection score, and
        // order eligible candidates ahead of ineligible ones by calibrated total.
        let root = Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Set(class(&[('a', 'b')])),
                min: 4,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::One('z'),
        ]);
        let facts = RequiredFacts::analyze(&root, false, true);
        let comparison = facts.comparison;

        // At least the forward and the reverse candidate are enumerated.
        assert!(comparison.count >= 2, "{comparison:?}");
        // Exactly one candidate is chosen, and it is the selected one.
        let chosen: Vec<_> = comparison.iter().filter(|alt| alt.chosen).collect();
        assert_eq!(chosen.len(), 1);
        assert_eq!(chosen[0].score, facts.selection);
        assert_eq!(comparison.chosen, facts.selection);
        // The reported chosen score is exactly the selected candidate's score.
        assert_eq!(facts.selection, facts.selected.plan_score());

        // Stable ordering: eligible candidates precede ineligible ones, and
        // within the eligible prefix totals are non-decreasing.
        let eligible_flags: Vec<bool> = comparison.iter().map(|alt| alt.eligible).collect();
        let first_ineligible = eligible_flags.iter().position(|&e| !e);
        if let Some(cut) = first_ineligible {
            assert!(
                eligible_flags[cut..].iter().all(|&e| !e),
                "eligible candidates must sort before ineligible ones",
            );
        }
        let eligible_totals: Vec<u64> = comparison
            .iter()
            .filter(|alt| alt.eligible)
            .map(|alt| alt.score.total)
            .collect();
        assert!(
            eligible_totals.windows(2).all(|w| w[0] <= w[1]),
            "eligible totals must be non-decreasing: {eligible_totals:?}",
        );
    }

    #[test]
    fn dense_literal_sets_fall_back_but_class_streams_remain_available() {
        let root = Node::Alternate(vec![Node::One('e'), Node::One('t')]);
        let facts = RequiredFacts::analyze(&root, false, true);
        assert!(matches!(
            facts.selected,
            RequiredCandidate::Unfiltered(RequiredFact::UNFILTERED)
        ));

        for start in [
            StartOpt::FirstSet(vec![CharClass::default()]),
            StartOpt::ClassRun {
                ranges: vec![(0, 39)],
                include_high: false,
                min: 1,
                variable: false,
            },
        ] {
            let dense = RequiredCandidate::Forward {
                fact: RequiredFact {
                    content: RequiredContent::Class { ranges: 40, run: 1 },
                    estimated_density: 4_000,
                    ..RequiredFact::UNFILTERED
                },
                start,
                literals: None,
            };
            assert!(matches!(
                RequiredFacts::select_candidate(dense, Vec::new()).0,
                RequiredCandidate::Forward { .. }
            ));
        }
    }

    #[test]
    fn class_density_uses_membership_not_range_count() {
        let universal_ascii = class(&[('\0', '\u{7f}')]);
        assert_eq!(universal_ascii.items.len(), 1);
        // Calibrated membership rank over the whole ASCII range (derived from
        // the training corpus), not a range count.
        assert_eq!(ascii_class_density(&universal_ascii), 17_123);

        let facts = RequiredFacts::analyze(&Node::Set(universal_ascii.clone()), false, true);
        assert!(matches!(
            facts.selected,
            RequiredCandidate::Forward {
                start: StartOpt::FirstSet(_),
                ..
            }
        ));

        let run = Node::SingleLoop {
            unit: SingleUnit::Set(universal_ascii),
            min: 4,
            max: INFINITE,
            kind: LoopKind::Greedy,
        };
        let facts = RequiredFacts::analyze(&run, false, true);
        assert!(matches!(
            facts.selected,
            RequiredCandidate::Forward {
                start: StartOpt::ClassRun { .. },
                ..
            }
        ));

        let wide_unicode = class(&[('\u{80}', '\u{10ffff}')]);
        assert_eq!(ascii_class_density(&wide_unicode), 4_000);
        let facts = RequiredFacts::analyze(&Node::Set(wide_unicode), false, true);
        assert!(matches!(
            facts.selected,
            RequiredCandidate::Forward {
                start: StartOpt::FirstSet(_),
                ..
            }
        ));

        let sparse_many_ranges =
            class(&[('A', 'A'), ('C', 'C'), ('E', 'E'), ('G', 'G'), ('I', 'I')]);
        assert_eq!(sparse_many_ranges.items.len(), 5);
        assert!(ascii_class_density(&sparse_many_ranges) < 4_000);
        let facts = RequiredFacts::analyze(&Node::Set(sparse_many_ranges), false, true);
        assert!(matches!(
            facts.selected,
            RequiredCandidate::Forward {
                start: StartOpt::FirstSet(_),
                ..
            }
        ));
    }

    #[test]
    fn reverse_suffix_and_end_candidates_are_distinct_and_bounded() {
        let suffix = Node::Concatenate(vec![broad_run(), Node::Multi("zq".into())]);
        let suffix_facts = RequiredFacts::analyze(&suffix, false, true);
        assert_eq!(
            suffix_facts.selected.fact().position,
            RequiredPosition::Suffix
        );
        assert_eq!(
            suffix_facts.selected.fact().direction,
            RequiredDirection::Reverse
        );
        assert!(suffix_facts.comparison.count >= 2);

        let end = Node::Concatenate(vec![
            broad_run(),
            Node::Multi("zq".into()),
            Node::Anchor(AnchorKind::End),
        ]);
        let end_facts = RequiredFacts::analyze(&end, false, true);
        let RequiredCandidate::ReverseLiteral {
            fact, end_offsets, ..
        } = end_facts.selected
        else {
            panic!("expected an end-anchored reverse literal");
        };
        assert_eq!(fact.position, RequiredPosition::End);
        assert_eq!(end_offsets, Some(vec![0]));

        let end_z = Node::Concatenate(vec![
            broad_run(),
            Node::Multi("zq".into()),
            Node::Anchor(AnchorKind::EndZ),
        ]);
        let end_z_facts = RequiredFacts::analyze(&end_z, false, true);
        let RequiredCandidate::ReverseLiteral {
            fact, end_offsets, ..
        } = end_z_facts.selected
        else {
            panic!("expected an EndZ reverse literal");
        };
        assert_eq!(fact.position, RequiredPosition::EndZ);
        assert_eq!(end_offsets, Some(vec![4, 3, 2, 1, 0]));
    }

    #[test]
    fn normalized_literals_record_byte_mode_and_unicode_folding() {
        let text = forward_candidate(StartOpt::Literal(vec!['\u{89}']), false, None).fact();
        let bytes = forward_candidate(StartOpt::Literal(vec!['\u{89}']), true, None).fact();
        assert_eq!(text.content, RequiredContent::Literal { bytes: 2 });
        assert_eq!(bytes.content, RequiredContent::Literal { bytes: 1 });

        let folded = forward_candidate(
            StartOpt::Literals {
                literals: vec!["Ш".into(), "Ж".into()],
                ci: true,
            },
            false,
            None,
        )
        .fact();
        assert_eq!(folded.folding, RequiredFolding::Unicode);
    }

    #[test]
    fn forward_literal_streams_cover_exact_inexact_set_and_folded_matches() {
        let exact = Node::Multi("ab".into());
        let inexact = Node::Concatenate(vec![
            Node::Multi("ab".into()),
            Node::Set(class(&[('x', 'y')])),
        ]);
        let exact_set = Node::Alternate(vec![Node::Multi("ab".into()), Node::Multi("ba".into())]);
        let inexact_set = Node::Concatenate(vec![
            exact_set.clone(),
            Node::SingleLoop {
                unit: SingleUnit::Set(class(&[('1', '2')])),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
        ]);
        let folded_exact_set = Node::Alternate(vec![
            Node::Concatenate(vec![folded('a'), folded('b')]),
            Node::Concatenate(vec![folded('b'), folded('a')]),
        ]);
        let folded_set = Node::Concatenate(vec![
            folded_exact_set.clone(),
            Node::SingleLoop {
                unit: SingleUnit::Set(class(&[('1', '2')])),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
        ]);
        assert_eq!(
            RequiredFacts::analyze(&exact_set, false, true)
                .selected
                .fact()
                .exactness,
            RequiredExactness::Exact
        );
        assert_eq!(
            RequiredFacts::analyze(&inexact_set, false, true)
                .selected
                .fact()
                .exactness,
            RequiredExactness::Superset
        );
        assert_eq!(
            RequiredFacts::analyze(&folded_exact_set, false, true)
                .selected
                .fact()
                .exactness,
            RequiredExactness::Exact
        );
        assert_eq!(
            RequiredFacts::analyze(&folded_set, false, true)
                .selected
                .fact()
                .folding,
            RequiredFolding::Ascii
        );

        for haystack in haystacks(b"aAbBxy12", 5) {
            assert_selected_stream_superset(
                "forward exact literal",
                &exact,
                &haystack,
                |bytes, at| literal_set_match(bytes, at, &[b"ab"], false, b""),
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::Literal(_))),
            );
            assert_selected_stream_superset(
                "forward inexact literal",
                &inexact,
                &haystack,
                |bytes, at| literal_set_class_tail_match(bytes, at, &[b"ab"], false, b"xy"),
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::Literal(_))),
            );
            assert_selected_stream_superset(
                "forward exact literal set",
                &exact_set,
                &haystack,
                |bytes, at| literal_set_match(bytes, at, &[b"ab", b"ba"], false, b""),
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::Literals { .. })),
            );
            assert_selected_stream_superset(
                "forward inexact literal set",
                &inexact_set,
                &haystack,
                |bytes, at| {
                    let prefix_end = literal_set_match(bytes, at, &[b"ab", b"ba"], false, b"")?;
                    let end = (prefix_end..bytes.len())
                        .take_while(|&i| matches!(bytes[i], b'1' | b'2'))
                        .last()
                        .map_or(prefix_end, |i| i + 1);
                    (end > prefix_end).then_some(end)
                },
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::Literals { .. })),
            );
            assert_selected_stream_superset(
                "forward exact folded literal set",
                &folded_exact_set,
                &haystack,
                |bytes, at| literal_set_match(bytes, at, &[b"ab", b"ba"], true, b""),
                |stream| {
                    matches!(
                        stream,
                        CandidateStream::Forward(StartOpt::Literals { ci: true, .. })
                    )
                },
            );
            assert_selected_stream_superset(
                "forward folded literal set",
                &folded_set,
                &haystack,
                |bytes, at| {
                    let prefix_end = literal_set_match(bytes, at, &[b"ab", b"ba"], true, b"")?;
                    let end = (prefix_end..bytes.len())
                        .take_while(|&i| matches!(bytes[i], b'1' | b'2'))
                        .last()
                        .map_or(prefix_end, |i| i + 1);
                    (end > prefix_end).then_some(end)
                },
                |stream| {
                    matches!(
                        stream,
                        CandidateStream::Forward(StartOpt::Literals { ci: true, .. })
                    )
                },
            );
        }
    }

    #[test]
    fn forward_anchor_class_run_and_unfiltered_streams_use_independent_oracles() {
        let beginning =
            Node::Concatenate(vec![Node::Anchor(AnchorKind::Beginning), Node::One('x')]);
        let line = Node::Concatenate(vec![Node::Anchor(AnchorKind::Bol), Node::One('x')]);
        let first_set = Node::Set(class(&[('A', 'A'), ('C', 'C')]));
        let char_run = Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Set(class(&[('A', 'A'), ('é', 'é')])),
                min: 4,
                max: 4,
                kind: LoopKind::Greedy,
            },
            Node::One('z'),
        ]);
        let universal = Node::Set(class(&[('\0', '\u{7f}')]));

        for haystack in haystacks(b"\nACxz", 5) {
            assert_selected_stream_superset(
                "beginning anchor",
                &beginning,
                &haystack,
                |bytes, at| (at == 0 && bytes.get(at) == Some(&b'x')).then_some(at + 1),
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::AnchoredStart)),
            );
            assert_selected_stream_superset(
                "line anchor",
                &line,
                &haystack,
                |bytes, at| {
                    ((at == 0 || bytes.get(at - 1) == Some(&b'\n')) && bytes.get(at) == Some(&b'x'))
                        .then_some(at + 1)
                },
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::LineStart)),
            );
            assert_selected_stream_superset(
                "forward first set",
                &first_set,
                &haystack,
                |bytes, at| {
                    bytes
                        .get(at)
                        .is_some_and(|byte| matches!(byte, b'A' | b'C'))
                        .then_some(at + 1)
                },
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::FirstSet(_))),
            );
            assert_selected_stream_superset(
                "decoded character class run",
                &char_run,
                &haystack,
                |bytes, at| fixed_class_run_match(bytes, at, b"A", 4, b"z"),
                |stream| {
                    matches!(
                        stream,
                        CandidateStream::Forward(StartOpt::CharClassRun { .. })
                    )
                },
            );
            assert_selected_stream_superset(
                "dense forward class",
                &universal,
                &haystack,
                |bytes, at| (at < bytes.len()).then_some(at + 1),
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::FirstSet(_))),
            );
        }
    }

    #[test]
    fn reverse_inner_suffix_and_literal_set_streams_cover_valid_starts() {
        let run = Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        };
        let inner = Node::Concatenate(vec![
            run.clone(),
            Node::Multi("zq".into()),
            Node::Set(class(&[('!', '!'), ('?', '?')])),
        ]);
        // The trailing class reaches one non-ASCII member so this fixture keeps
        // exercising the folded reverse-literal stream: a wholly ASCII trailing
        // class would form a `[qQ]`-led class pair, and the cost model now
        // prefers that pair (0) to the folded literal (6) because nothing
        // rejects a common C1 locally any more. The member is unreachable over
        // the ASCII haystacks below, so the oracle is unchanged.
        let folded_inner = Node::Concatenate(vec![
            run.clone(),
            folded('z'),
            folded('q'),
            Node::Set(class(&[('!', '!'), ('?', '?'), ('\u{e9}', '\u{e9}')])),
        ]);
        let suffix = Node::Concatenate(vec![run.clone(), Node::Multi("zq".into())]);
        let literal_set = Node::Concatenate(vec![
            run.clone(),
            Node::Alternate(vec![Node::Multi("zq".into()), Node::Multi("xy".into())]),
        ]);
        let folded_literal_set = Node::Concatenate(vec![
            run,
            Node::Alternate(vec![
                Node::Concatenate(vec![folded('z'), folded('q')]),
                Node::Concatenate(vec![folded('x'), folded('y')]),
            ]),
        ]);

        for haystack in haystacks(b"aAZQzqxy!?", 5) {
            assert_selected_stream_superset(
                "reverse inner literal",
                &inner,
                &haystack,
                |bytes, at| greedy_run_literal_class_match(bytes, at, b"a", 1, b"zq", false, b"!?"),
                |stream| {
                    matches!(
                        stream,
                        CandidateStream::ReverseLiteral {
                            end_offsets: None,
                            ..
                        }
                    )
                },
            );
            assert_selected_stream_superset(
                "reverse folded literal",
                &folded_inner,
                &haystack,
                |bytes, at| greedy_run_literal_class_match(bytes, at, b"a", 1, b"zq", true, b"!?"),
                |stream| {
                    matches!(
                        stream,
                        CandidateStream::ReverseLiteral {
                            case_insensitive: true,
                            ..
                        }
                    )
                },
            );
            assert_selected_stream_superset(
                "reverse suffix literal",
                &suffix,
                &haystack,
                |bytes, at| greedy_run_tail_match(bytes, at, b"a", 1, &[b"zq"], false, &[]),
                |stream| matches!(stream, CandidateStream::ReverseLiteral { .. }),
            );
            assert_selected_stream_superset(
                "reverse inner literal set",
                &literal_set,
                &haystack,
                |bytes, at| greedy_run_tail_match(bytes, at, b"a", 1, &[b"zq", b"xy"], false, &[]),
                |stream| matches!(stream, CandidateStream::ReverseLiteralSet { .. }),
            );
            assert_selected_stream_superset(
                "reverse folded literal set",
                &folded_literal_set,
                &haystack,
                |bytes, at| greedy_run_tail_match(bytes, at, b"a", 1, &[b"zq", b"xy"], true, &[]),
                |stream| {
                    matches!(
                        stream,
                        CandidateStream::ReverseLiteralSet {
                            case_insensitive: true,
                            ..
                        }
                    )
                },
            );
        }

        assert_eq!(
            RequiredFacts::analyze(&inner, false, true)
                .selected
                .fact()
                .position,
            RequiredPosition::VariableOffset
        );
        assert_eq!(
            RequiredFacts::analyze(&suffix, false, true)
                .selected
                .fact()
                .position,
            RequiredPosition::Suffix
        );

        // The backward walk intentionally returns the beginning of the maximal
        // run visible at the current search position. Interior starts such as 1
        // in `aazq` are valid under isolated match-at semantics, but they cannot
        // win leftmost-first search because the same greedy match starts at 0.
        let valid = oracle_find_starts(b"aazq", |bytes, at| {
            greedy_run_tail_match(bytes, at, b"a", 1, &[b"zq"], false, &[])
        });
        assert_eq!(valid, vec![0]);
        let (_, accepted) = selected_stream_find_starts(&suffix, b"aazq", |bytes, at| {
            greedy_run_tail_match(bytes, at, b"a", 1, &[b"zq"], false, &[])
        });
        assert_eq!(accepted, valid);
    }

    #[test]
    fn class_run_and_class_pair_streams_cover_valid_starts() {
        let run_class = class(&[('a', 'b')]);
        let run = Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::Set(run_class.clone()),
                min: 4,
                max: 4,
                kind: LoopKind::Greedy,
            },
            Node::One('z'),
        ]);
        // `[xz][01]{1}[ab]`: a set followed by a repeated set, which is the shape
        // `leading_ascii_class_pair` recognizes, and a rare leading pair (score
        // 0) in front of the leading set alone (22). The trailing two nodes are
        // a loop and a set, so no trailing class pair competes for it.
        let forward_pair = Node::Concatenate(vec![
            Node::Set(class(&[('x', 'x'), ('z', 'z')])),
            Node::SingleLoop {
                unit: SingleUnit::Set(class(&[('0', '1')])),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::Set(run_class),
        ]);
        let reverse_pair = Node::Concatenate(vec![
            Node::SingleLoop {
                unit: SingleUnit::One('x'),
                min: 1,
                max: INFINITE,
                kind: LoopKind::Greedy,
            },
            Node::Set(class(&[('A', 'B')])),
            Node::Set(class(&[('0', '1')])),
        ]);

        for haystack in haystacks(b"abAB01xz", 5) {
            assert_selected_stream_superset(
                "class run",
                &run,
                &haystack,
                |bytes, at| fixed_class_run_match(bytes, at, b"ab", 4, b"z"),
                |stream| matches!(stream, CandidateStream::Forward(StartOpt::ClassRun { .. })),
            );
            assert_selected_stream_superset(
                "forward class pair",
                &forward_pair,
                &haystack,
                |bytes, at| {
                    if !bytes.get(at).is_some_and(|byte| b"xz".contains(byte)) {
                        return None;
                    }
                    let mut end = at + 1;
                    while bytes.get(end).is_some_and(|byte| b"01".contains(byte)) {
                        end += 1;
                    }
                    (end > at + 1 && bytes.get(end).is_some_and(|byte| b"ab".contains(byte)))
                        .then_some(end + 1)
                },
                |stream| matches!(stream, CandidateStream::ForwardClassPair { .. }),
            );
            assert_selected_stream_superset(
                "reverse class pair",
                &reverse_pair,
                &haystack,
                |bytes, at| {
                    greedy_run_tail_match(
                        bytes,
                        at,
                        b"x",
                        1,
                        &[b"A0", b"A1", b"B0", b"B1"],
                        false,
                        &[],
                    )
                },
                |stream| matches!(stream, CandidateStream::ReverseClassPair { .. }),
            );
        }

        let valid = oracle_find_starts(b"xxA0", |bytes, at| {
            greedy_run_tail_match(
                bytes,
                at,
                b"x",
                1,
                &[b"A0", b"A1", b"B0", b"B1"],
                false,
                &[],
            )
        });
        // As with `aazq`, start 1 is a match-at start but cannot be the
        // leftmost non-overlapping result while the maximal `xx` run at 0
        // reaches the same pair.
        assert_eq!(valid, vec![0]);
        let (_, accepted) = selected_stream_find_starts(&reverse_pair, b"xxA0", |bytes, at| {
            greedy_run_tail_match(
                bytes,
                at,
                b"x",
                1,
                &[b"A0", b"A1", b"B0", b"B1"],
                false,
                &[],
            )
        });
        assert_eq!(accepted, valid);
    }

    #[test]
    fn reverse_end_and_end_z_streams_cover_all_utf8_terminator_widths() {
        let run = Node::SingleLoop {
            unit: SingleUnit::One('a'),
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy,
        };
        let end = Node::Concatenate(vec![
            run.clone(),
            Node::Multi("zq".into()),
            Node::Anchor(AnchorKind::End),
        ]);
        for haystack in haystacks(b"azq!", 6) {
            assert_selected_stream_superset(
                "reverse End",
                &end,
                &haystack,
                |bytes, at| greedy_run_tail_match(bytes, at, b"a", 1, &[b"zq"], false, &[b""]),
                |stream| {
                    matches!(
                        stream,
                        CandidateStream::ReverseLiteral {
                            end_offsets: Some([0]),
                            ..
                        }
                    )
                },
            );
        }

        for terminators in [&['\n'][..], &['é'][..], &['界'][..], &['💥'][..]] {
            let root = Node::Concatenate(vec![
                run.clone(),
                Node::Multi("zq".into()),
                Node::Anchor(AnchorKind::EndZAny(terminators)),
            ]);
            let suffixes = terminators
                .iter()
                .map(|terminator| terminator.to_string().into_bytes())
                .collect::<Vec<_>>();
            let mut allowed = vec![b"".as_slice()];
            allowed.extend(suffixes.iter().map(Vec::as_slice));
            for haystack in ["azq", "aazq\n", "aazqé", "aazq界", "aazq💥", "baazq!"] {
                assert_selected_stream_superset(
                    "reverse EndZ",
                    &root,
                    haystack.as_bytes(),
                    |bytes, at| {
                        greedy_run_tail_match(bytes, at, b"a", 1, &[b"zq"], false, &allowed)
                    },
                    |stream| {
                        matches!(
                            stream,
                            CandidateStream::ReverseLiteral {
                                end_offsets: Some([4, 3, 2, 1, 0]),
                                ..
                            }
                        )
                    },
                );
            }
        }
    }
}
