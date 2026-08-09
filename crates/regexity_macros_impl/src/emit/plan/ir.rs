//! Normalized operation-plan vocabulary.

/// How a plan finds positions worth validating.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateSource {
    /// Try positions in semantic search order.
    EveryPosition,
    /// Validate at a caller-supplied position (`run_from`/anchored invocation).
    SuppliedPosition,
    /// Only the beginning of the haystack can match.
    Beginning,
    /// Candidate positions are line starts.
    LineStarts,
    /// Search for one required literal.
    Literal,
    /// Merge searches for several required literals while preserving priority.
    LiteralSet,
    /// One fingerprint traversal merges required needles from every eligible
    /// top-level alternation branch and recovers candidate starts.
    BranchCandidates,
    /// Search for the first character class or class run.
    CharacterClass,
    /// Search backward from a required inner or trailing atom.
    ReverseRequiredAtom,
    /// A deterministic automaton discovers complete match spans.
    Automaton,
    /// A push matcher resumes from the retained cross-block window.
    PushWindow,
    /// A set-wide prefilter supplies candidate member indexes.
    SetPresence,
}

/// Positional constraint attached to a required candidate.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequiredPosition {
    /// No positional constraint beyond the operation's search range.
    Anywhere,
    /// The match can only begin at the start of the haystack.
    Beginning,
    /// The match can only begin at a line start.
    LineStart,
    /// The required atom occurs at a fixed character offset from the match start.
    FixedOffset(u32),
    /// The required atom occurs after a variable-width prefix.
    VariableOffset,
    /// The required literal is the final consuming atom.
    Suffix,
    /// The required atom is constrained by an exact end anchor.
    End,
    /// The required atom is constrained by an EndZ-style anchor.
    EndZ,
}

/// Content carried by a normalized required candidate.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequiredContent {
    /// No selective required content is available.
    None,
    /// One literal, with its byte length.
    Literal {
        /// Encoded literal width.
        bytes: u32,
    },
    /// A preference-ordered literal set.
    LiteralSet {
        /// Number of preference-ordered alternatives.
        alternatives: u32,
        /// Width of the shortest retained alternative.
        min_bytes: u32,
    },
    /// A descriptor-backed wide-alternation candidate machine.
    BranchCandidates {
        /// Number of top-level branches represented.
        branches: u32,
        /// Number of required needles stored in the descriptor.
        needles: u32,
        /// Width of the shortest retained needle.
        min_bytes: u32,
        /// Runtime descriptor bytes estimated before emission.
        descriptor_bytes: u32,
        /// Generated validator/control-flow units estimated before emission.
        generated_units: u32,
    },
    /// One character class or class run.
    Class {
        /// Number of normalized class ranges.
        ranges: u32,
        /// Required consecutive member count.
        run: u32,
    },
    /// Two adjacent character classes.
    ClassPair {
        /// Number of ranges in the first class.
        first_ranges: u32,
        /// Number of ranges in the second class.
        second_ranges: u32,
    },
    /// A generated automaton discovers candidates.
    Automaton,
    /// A generated bit-parallel matcher discovers candidates.
    ShiftAnd,
    /// A caller or push window supplies the position.
    Supplied,
}

/// Folding required while searching for candidate content.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequiredFolding {
    /// Candidate bytes are exact.
    Exact,
    /// ASCII case-insensitive comparison is sufficient.
    Ascii,
    /// Unicode simple folding is required.
    Unicode,
}

/// Whether candidate discovery proves a match or only a necessary condition.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequiredExactness {
    /// The candidate stream reports complete matches.
    Exact,
    /// Every match is represented, but candidates still require validation.
    Superset,
}

/// Direction in which the required atom is searched.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequiredDirection {
    /// Search toward larger byte offsets.
    Forward,
    /// Search from a suffix or inner atom and confirm toward smaller offsets.
    Reverse,
}

/// Progress after rejecting a candidate, independently of accepted-match
/// non-overlap advancement.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CandidateAdvance {
    /// Retry at the next valid haystack position.
    NextPosition,
    /// Resume after the candidate atom.
    AfterCandidate,
    /// The candidate stream contains at most one position.
    Single,
}

/// Normalized candidate fact selected for an operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RequiredFact {
    /// Positional relationship between the candidate and match start.
    pub position: RequiredPosition,
    /// Literal, class, pair, or automaton content.
    pub content: RequiredContent,
    /// Candidate folding semantics.
    pub folding: RequiredFolding,
    /// Whether candidate discovery is exact.
    pub exactness: RequiredExactness,
    /// Original leftmost-first alternative position.
    pub preference: u32,
    /// Candidate search direction.
    pub direction: RequiredDirection,
    /// Progress after rejecting a candidate.
    pub candidate_advance: CandidateAdvance,
    /// Relative density estimate; lower is expected to be more selective.
    pub estimated_density: u32,
    /// Maximum known distance from candidate atom to reported match start.
    pub verification_distance: u32,
    /// Relative verifier cost estimate.
    pub verification_cost: u32,
}

impl RequiredFact {
    /// The unfiltered candidate stream.
    pub const UNFILTERED: Self = Self {
        position: RequiredPosition::Anywhere,
        content: RequiredContent::None,
        folding: RequiredFolding::Exact,
        exactness: RequiredExactness::Superset,
        preference: 0,
        direction: RequiredDirection::Forward,
        candidate_advance: CandidateAdvance::NextPosition,
        estimated_density: u32::MAX,
        verification_distance: 0,
        verification_cost: 0,
    };

    pub(crate) const fn from_plan(
        candidate: CandidateSource,
        validator: ValidatorPlan,
        anchor: AnchorPlan,
    ) -> Self {
        let position = match anchor {
            AnchorPlan::Beginning => RequiredPosition::Beginning,
            AnchorPlan::LineStart => RequiredPosition::LineStart,
            AnchorPlan::End => RequiredPosition::End,
            AnchorPlan::EndZ => RequiredPosition::EndZ,
            AnchorPlan::Unanchored | AnchorPlan::SuppliedPosition => RequiredPosition::Anywhere,
        };
        let content = match candidate {
            CandidateSource::Literal => RequiredContent::Literal { bytes: 0 },
            CandidateSource::LiteralSet => RequiredContent::LiteralSet {
                alternatives: 0,
                min_bytes: 0,
            },
            CandidateSource::BranchCandidates => RequiredContent::BranchCandidates {
                branches: 0,
                needles: 0,
                min_bytes: 0,
                descriptor_bytes: 0,
                generated_units: 0,
            },
            CandidateSource::CharacterClass => RequiredContent::Class { ranges: 0, run: 1 },
            CandidateSource::Automaton => RequiredContent::Automaton,
            CandidateSource::SuppliedPosition | CandidateSource::PushWindow => {
                RequiredContent::Supplied
            }
            CandidateSource::EveryPosition
            | CandidateSource::Beginning
            | CandidateSource::LineStarts
            | CandidateSource::ReverseRequiredAtom
            | CandidateSource::SetPresence => RequiredContent::None,
        };
        Self {
            position,
            content,
            folding: RequiredFolding::Exact,
            exactness: if matches!(validator, ValidatorPlan::Exact) {
                RequiredExactness::Exact
            } else {
                RequiredExactness::Superset
            },
            preference: 0,
            direction: if matches!(candidate, CandidateSource::ReverseRequiredAtom) {
                RequiredDirection::Reverse
            } else {
                RequiredDirection::Forward
            },
            candidate_advance: if matches!(
                position,
                RequiredPosition::Beginning | RequiredPosition::End | RequiredPosition::EndZ
            ) {
                CandidateAdvance::Single
            } else {
                CandidateAdvance::NextPosition
            },
            estimated_density: u32::MAX,
            verification_distance: 0,
            verification_cost: 0,
        }
    }
}

/// How a candidate is proved to be a match.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidatorPlan {
    /// Run the normalized CPS matcher.
    Ast,
    /// Candidate discovery proves the whole match.
    Exact,
    /// Run a capture-erased span matcher, then recover captures if requested.
    SpanThenCaptures,
    /// Verify only the suffix after an already-confirmed prefix.
    ConfirmedPrefix,
    /// Verify the prefix backward and the suffix forward.
    Bidirectional,
    /// Verify the selected component of a regex set.
    SetComponent,
}

/// How the externally reported match span is obtained.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchExtent {
    /// Stop as soon as any accepting state is reached; no span is formed.
    FirstAccept,
    /// The validator reports both boundaries.
    Validator,
    /// Candidate discovery reports the exact span.
    Candidate,
    /// The end is the first valid terminator, preserving lazy extent.
    EarliestTerminator,
    /// The end is the last valid terminator, preserving greedy extent.
    LatestTerminator,
    /// `\K` may move the reported start independently of consumed input.
    ResettableStart,
}

/// How a repeated operation resumes after a match.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdvancePlan {
    /// Resume at the end, with the standard scalar step for an empty match.
    NonOverlappingForward,
    /// Resume before the start, with the standard reverse empty-match step.
    NonOverlappingReverse,
    /// A single anchored result is possible.
    SingleResult,
    /// Push state advances by absolute stream offsets.
    PushAbsolute,
    /// Set presence is accumulated rather than advanced by a match span.
    AccumulateSetBits,
}

/// Anchor contract enforced by a plan.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnchorPlan {
    /// No whole-match anchor.
    Unanchored,
    /// Beginning of the haystack.
    Beginning,
    /// Beginning of a line.
    LineStart,
    /// Exact end of the haystack.
    End,
    /// End or the dialect-specific final-terminator position.
    EndZ,
    /// Position supplied by an anchored invocation.
    SuppliedPosition,
}

/// Semantic fallback retained when a fast backend cannot finish an operation.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallbackPlan {
    /// The selected backend is exact for the complete operation.
    None,
    /// Re-enter the CPS validator at the selected candidate.
    CpsValidator,
    /// Replay the capture-aware matcher inside a capture-erased span.
    CaptureReplay,
}

/// Capture work required by an operation.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapturePlan {
    /// The operation cannot observe captures.
    Erased,
    /// Capture slots are populated during validation.
    Inline,
    /// First find a span without captures, then replay inside that span.
    RecoverFromSpan,
    /// Preserve capture side effects from lookaround, backreferences, and `\K`.
    Semantic,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "these independent semantic switches cannot be represented as exclusive states"
)]
/// Semantic constraints that a candidate backend must satisfy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanRequirements {
    /// Unicode scalar decoding or Unicode character properties are required.
    pub unicode: bool,
    /// Alternative order is observable and must remain leftmost-first.
    pub branch_priority: bool,
    /// The plan must preserve capture side effects, not only capture spans.
    pub capture_side_effects: bool,
    /// Match-start reset (`\K`) is present.
    pub resettable_start: bool,
    /// Matching proceeds right-to-left.
    pub reverse: bool,
}

/// The implementation family chosen for one operation.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlanBackend {
    /// The continuation-passing AST matcher.
    Cps,
    /// A build-time deterministic automaton.
    Dfa,
    /// A generated Pike-VM walk over a flattened Thompson NFA (P8): the
    /// bounded linear-time floor beneath the DFA tier, for patterns whose
    /// determinized table would be too large to emit, and the safety floor
    /// beneath a continuation-passing search with no proven work bound.
    ///
    /// Capture-erased for a pattern with no groups and capture-publishing for
    /// one with them, from the tagged program
    /// [`crate::dfa::pike::compile_tagged`] builds -- which is what makes it
    /// total across the public API, since [`Self::OnePass`] covers only
    /// unambiguous patterns.
    Nfa,
    /// A generated one-pass state machine (P9): a direct `match`/branch walk
    /// below a measured state threshold, or a compact disjoint-transition
    /// table above it, chosen from the same eligibility analysis and
    /// publishing capture groups directly. See [`crate::dfa::onepass`].
    OnePass,
    /// A backward walk over a mirrored pattern's automaton, searching from a
    /// wholly end-constrained pattern's fixed end position rather than
    /// forward from an unknown start (P10).
    ///
    /// The automaton is an eager mirrored table where determinization
    /// succeeded and the undeterminized mirrored program otherwise, so the
    /// candidate exists for every end-constrained pattern the automaton tiers
    /// accept. Capture-publishing for a pattern with groups, through the
    /// forward ordered confirmation run inside the span the backward walk
    /// found; see [`crate::dfa::reverse`].
    Reverse,
    /// A bounded lazy DFA (F2): forward and reverse Thompson programs whose
    /// transitions are determinized on demand, cached per search call up to
    /// an explicit state ceiling, and computed directly (not remembered) past
    /// it. Sits between [`Self::Dfa`] (eager, can blow up at build time) and
    /// [`Self::Nfa`] (never determinizes, pays a per-byte closure every
    /// time). Capture-erased, like the two tiers it sits between; see
    /// [`crate::dfa::lazy`] and `regexity::helpers::lazydfa`.
    LazyDfa,
    /// A direct literal or finite-literal matcher.
    Literal,
    /// A bit-parallel fixed-pattern matcher.
    ShiftAnd,
    /// A shared wide-alternation fingerprint scan followed by generated AST
    /// validation at recovered starts.
    BranchCandidates,
    /// A capture-erased span matcher.
    Span,
    /// A shared deterministic runtime count kernel.
    CountKernel(CountKernel),
    /// A set-wide presence prefilter.
    SetPrefilter,
    /// The operation is not generated for this matcher.
    NotGenerated,
}

/// Concrete code shape selected to lower an operation plan.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoweringMode {
    /// Emit the complete operation body from the normalized AST.
    Generated,
    /// Emit expression data and call a shared generated kernel.
    SharedGenerated,
    /// Call one direct pre-written runtime kernel.
    RuntimeKernel,
    /// Call a pre-written runtime kernel with a compact expression descriptor.
    RuntimeDescriptor,
    /// The operation has no generated implementation.
    NotGenerated,
}

/// Deterministic pre-emission footprint estimate for one operation plan.
///
/// The units are deliberately structural rather than target-specific machine
/// bytes. They are available before token emission and let build tooling compare
/// generated, shared, and descriptor-backed alternatives without pretending to
/// predict LLVM layout. Isolated `.text` measurements can be joined to these
/// values by [`CodegenFacts`](crate::CodegenFacts) after compilation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlanSizeEstimate {
    /// Functions expected to be emitted or referenced by this operation.
    pub emitted_functions: u32,
    /// Expression-specific generated-code units.
    pub generated_units: u32,
    /// Expression data carried by a runtime descriptor, in bytes.
    pub descriptor_bytes: u32,
}

impl PlanSizeEstimate {
    const fn saturating_add(self, other: Self) -> Self {
        Self {
            emitted_functions: self
                .emitted_functions
                .saturating_add(other.emitted_functions),
            generated_units: self.generated_units.saturating_add(other.generated_units),
            descriptor_bytes: self.descriptor_bytes.saturating_add(other.descriptor_bytes),
        }
    }
}

impl PlanBackend {
    pub(crate) const fn lowering(self) -> LoweringMode {
        match self {
            Self::CountKernel(
                CountKernel::Deterministic
                | CountKernel::Anchored
                | CountKernel::EndAnchored
                | CountKernel::Reverse
                | CountKernel::ReverseAutomaton
                | CountKernel::CommonPrefixClassSuffix
                | CountKernel::DisjointSuffixLiterals
                | CountKernel::OptionalPrefixLiterals
                | CountKernel::FoldedLiteralProbe
                | CountKernel::NumericToken
                | CountKernel::CapturedLiteralSet
                | CountKernel::Record,
            )
            | Self::SetPrefilter => LoweringMode::RuntimeDescriptor,
            Self::CountKernel(_) | Self::Literal => LoweringMode::RuntimeKernel,
            Self::Dfa
            | Self::Nfa
            | Self::OnePass
            | Self::Reverse
            | Self::LazyDfa
            | Self::ShiftAnd
            | Self::BranchCandidates
            | Self::Span => LoweringMode::SharedGenerated,
            Self::Cps => LoweringMode::Generated,
            Self::NotGenerated => LoweringMode::NotGenerated,
        }
    }
}

/// Typed count-kernel families used by both selection and lowering.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CountKernel {
    /// General deterministic structural parser.
    Deterministic,
    /// Whole-haystack or beginning-anchored validator.
    Anchored,
    /// End-anchored validator or suffix parser with at most one result.
    EndAnchored,
    /// Right-to-left deterministic parser.
    Reverse,
    /// General end-constrained reverse automaton.
    ReverseAutomaton,
    /// Literal or finite-literal count implementation.
    Literal,
    /// Ordinary literal-set count implementation.
    LiteralSet,
    /// Common literal prefix, finite separator class, and finite suffixes.
    CommonPrefixClassSuffix,
    /// Two disjoint literals selected by their suffix bytes.
    DisjointSuffixLiterals,
    /// Finite literals with one optional common prefix.
    OptionalPrefixLiterals,
    /// Case-folded literal set narrowed by a byte probe.
    FoldedLiteralProbe,
    /// Exact single-literal substring count.
    ExactLiteral,
    /// Deterministic numeric-token alternation.
    NumericToken,
    /// Literal-set search with static capture recovery.
    CapturedLiteralSet,
    /// Leading lazy wildcard delegated to its suffix matcher.
    LazySuffix,
    /// Exact Unicode word-run parser.
    UnicodeWordRuns,
    /// Exact Unicode letter/number pair parser.
    UnicodePairRuns,
    /// Bit-parallel Shift-And matcher.
    ShiftAnd,
    /// Character-class or maximal-run scanner.
    ClassRun,
    /// Structured numeric or delimited record parser.
    Record,
}

/// A fully selected plan for one public operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationPlan {
    /// Candidate-position source.
    pub candidate: CandidateSource,
    /// Exact validation strategy.
    pub validator: ValidatorPlan,
    /// Reported match-extent strategy.
    pub extent: MatchExtent,
    /// Non-overlap or accumulation behavior.
    pub advance: AdvancePlan,
    /// Whole-match anchor semantics.
    pub anchor: AnchorPlan,
    /// Capture behavior.
    pub captures: CapturePlan,
    /// Selected backend.
    pub backend: PlanBackend,
    /// Concrete implementation shape used to lower the selected backend.
    pub lowering: LoweringMode,
    /// Required candidate selected for this operation.
    pub required: RequiredFact,
    /// Backend used only when the primary plan cannot complete the operation.
    pub fallback: FallbackPlan,
    /// Semantic constraints carried from analysis.
    pub requirements: PlanRequirements,
}

impl OperationPlan {
    /// Conservative plan available for every accepted pattern.
    pub(crate) const fn cps(requirements: PlanRequirements, captures: CapturePlan) -> Self {
        Self {
            candidate: CandidateSource::EveryPosition,
            validator: ValidatorPlan::Ast,
            extent: if requirements.resettable_start {
                MatchExtent::ResettableStart
            } else {
                MatchExtent::Validator
            },
            advance: if requirements.reverse {
                AdvancePlan::NonOverlappingReverse
            } else {
                AdvancePlan::NonOverlappingForward
            },
            anchor: AnchorPlan::Unanchored,
            captures,
            backend: PlanBackend::Cps,
            lowering: PlanBackend::Cps.lowering(),
            required: RequiredFact::UNFILTERED,
            fallback: FallbackPlan::None,
            requirements,
        }
    }

    /// Estimate this plan's expression-specific footprint before Rust emission.
    #[must_use]
    pub const fn size_estimate(self) -> PlanSizeEstimate {
        let descriptor_bytes = match self.required.content {
            RequiredContent::None | RequiredContent::Supplied => 0,
            RequiredContent::Literal { bytes } => bytes,
            RequiredContent::LiteralSet {
                alternatives,
                min_bytes,
            } => alternatives.saturating_mul(min_bytes),
            RequiredContent::BranchCandidates {
                descriptor_bytes, ..
            } => descriptor_bytes,
            RequiredContent::Class { ranges, .. } => ranges.saturating_mul(8),
            RequiredContent::ClassPair {
                first_ranges,
                second_ranges,
            } => first_ranges.saturating_add(second_ranges).saturating_mul(8),
            RequiredContent::Automaton | RequiredContent::ShiftAnd => {
                if self.required.verification_cost == 0 {
                    1
                } else {
                    self.required.verification_cost
                }
            }
        };
        let work_units = self
            .required
            .verification_cost
            .saturating_add(self.required.verification_distance);
        let work_units = if work_units == 0 { 1 } else { work_units };
        let branch_generated_units = match self.required.content {
            RequiredContent::BranchCandidates {
                generated_units, ..
            } => Some(if generated_units == 0 {
                1
            } else {
                generated_units
            }),
            _ => None,
        };
        match self.lowering {
            LoweringMode::Generated => PlanSizeEstimate {
                emitted_functions: work_units,
                generated_units: work_units,
                descriptor_bytes: 0,
            },
            LoweringMode::SharedGenerated => PlanSizeEstimate {
                emitted_functions: 1,
                generated_units: match branch_generated_units {
                    Some(units) => units,
                    None => work_units,
                },
                descriptor_bytes,
            },
            LoweringMode::RuntimeKernel => PlanSizeEstimate {
                emitted_functions: 1,
                generated_units: 0,
                descriptor_bytes: 0,
            },
            LoweringMode::RuntimeDescriptor => PlanSizeEstimate {
                emitted_functions: 1,
                generated_units: 0,
                descriptor_bytes,
            },
            LoweringMode::NotGenerated => PlanSizeEstimate {
                emitted_functions: 0,
                generated_units: 0,
                descriptor_bytes: 0,
            },
        }
    }
}

/// Selected plans for all single-pattern public surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OperationPlans {
    /// Boolean existence test.
    pub is_match: OperationPlan,
    /// Leftmost-first span search.
    pub find: OperationPlan,
    /// Match at an explicitly supplied position without a search loop.
    pub anchored: OperationPlan,
    /// Span search with capture publication.
    pub captures: OperationPlan,
    /// Repeated non-overlapping match count.
    pub count: OperationPlan,
    /// Replacement and replacement-into operations.
    pub replacement: OperationPlan,
    /// Splitting on match spans: every match is visited and output is
    /// traversed, but no capture group is published.
    pub split: OperationPlan,
    /// Streaming match enumeration.
    pub push_find: OperationPlan,
    /// Streaming replacement.
    pub push_replacement: OperationPlan,
    /// Streaming splitting.
    pub push_split: OperationPlan,
}

impl OperationPlans {
    pub(crate) const fn fallback(requirements: PlanRequirements, push: bool) -> Self {
        let erased = OperationPlan::cps(requirements, CapturePlan::Erased);
        let captures = OperationPlan::cps(requirements, CapturePlan::Semantic);
        let anchored = OperationPlan {
            candidate: CandidateSource::SuppliedPosition,
            advance: AdvancePlan::SingleResult,
            anchor: AnchorPlan::SuppliedPosition,
            ..captures
        };
        Self {
            is_match: erased,
            find: erased,
            anchored,
            captures,
            count: erased,
            replacement: captures,
            split: erased,
            push_find: if push {
                OperationPlan {
                    candidate: CandidateSource::PushWindow,
                    advance: AdvancePlan::PushAbsolute,
                    ..erased
                }
            } else {
                OperationPlan {
                    backend: PlanBackend::NotGenerated,
                    ..erased
                }
            },
            push_replacement: if push {
                OperationPlan {
                    candidate: CandidateSource::PushWindow,
                    advance: AdvancePlan::PushAbsolute,
                    ..captures
                }
            } else {
                OperationPlan {
                    backend: PlanBackend::NotGenerated,
                    ..captures
                }
            },
            push_split: if push {
                OperationPlan {
                    candidate: CandidateSource::PushWindow,
                    advance: AdvancePlan::PushAbsolute,
                    ..erased
                }
            } else {
                OperationPlan {
                    backend: PlanBackend::NotGenerated,
                    ..erased
                }
            },
        }
    }

    /// Aggregate the pre-emission footprint of every public operation.
    ///
    /// This intentionally does not deduplicate equal plans: it is the
    /// conservative single-pattern budget. A batch adds these up and reports
    /// what its commoning passes took off the total as
    /// [`BatchSizeBudget`](crate::BatchSizeBudget).
    #[must_use]
    pub const fn size_estimate(self) -> PlanSizeEstimate {
        self.is_match
            .size_estimate()
            .saturating_add(self.find.size_estimate())
            .saturating_add(self.anchored.size_estimate())
            .saturating_add(self.captures.size_estimate())
            .saturating_add(self.count.size_estimate())
            .saturating_add(self.replacement.size_estimate())
            .saturating_add(self.split.size_estimate())
            .saturating_add(self.push_find.size_estimate())
            .saturating_add(self.push_replacement.size_estimate())
            .saturating_add(self.push_split.size_estimate())
    }
}
