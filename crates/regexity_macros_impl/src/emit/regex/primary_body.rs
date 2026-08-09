use super::{
    AlternationCandidatePlan, AnchoredClassSegmentsCount, AnchoredPrefixWord,
    AnchoredSegmentedWord, BoundaryClassRunCount, CapturedCompactLiteralSet, ClassRunCount,
    ClassRunSuffix, ClassSegmentsCount, ComplexityBound, CpsWorkBound, DelimitedPunctuation,
    EmitContext, EndCapturedWordRecord, EndDescriptionRecord, EndPrefixedCapturedClassRun,
    FoldedPrefix, GreedyAny, GreedyAnyLiteralLine, LiteralRun, Node, NumericTokenAlternation,
    OptionalPath, RequiredContent, TemplatePlaceholder, WhitespaceDelimiter, WordEndingLiteral,
    WordPunctuationRuns, WordSpaceLiteral, WorkCalibration, WorkEquation, bounded_match_bytes,
    onepass_plan_candidate, requires_runtime_budget,
};

/// One primary-matcher family's owned lowering descriptor (P7).
///
/// A recognizer produces one of these and nothing else: no `TokenStream` is
/// built until [`emit_primary_portfolio`](super::emit_primary_portfolio) has compared the complete set and
/// selected one, so an unselected family emits no production tokens at all.
/// Where a family's inputs are already memoized on the context -- the eager
/// table, the reverse plan, the pure-literal set -- the variant carries no
/// payload and the lowering re-reads them rather than cloning them into the
/// descriptor.
pub(super) enum PrimaryBody {
    /// Compact CPS selected by a structural dominance proof over a more
    /// expensive whole-machine family.
    StaticCps,
    NumericTokenAlternation(Box<NumericTokenAlternation>),
    CapturedLiteralSet(Box<CapturedCompactLiteralSet>),
    LazyAnySuffix(Box<Node>, u32),
    UnicodeWordRuns {
        width: u32,
        separators: u32,
    },
    UnicodePairRun {
        pairs: u32,
        suffix: u8,
    },
    PositionalClassSpan,
    ClassRun(Box<ClassRunCount>),
    WordPunctuationRuns(Box<WordPunctuationRuns>),
    WordSpaceLiteral(Box<WordSpaceLiteral>),
    TemplatePlaceholder(Box<TemplatePlaceholder>),
    ClassRunSuffix(Box<ClassRunSuffix>),
    DelimitedPunctuation(Box<DelimitedPunctuation>),
    WordEndingLiteral(Box<WordEndingLiteral>),
    GreedyAny(GreedyAny),
    GreedyAnyLiteralLine(GreedyAnyLiteralLine),
    WhitespaceDelimiter(WhitespaceDelimiter),
    FoldedPrefix(Box<FoldedPrefix>),
    LiteralRun(Box<LiteralRun>),
    BoundaryClassRun(Box<BoundaryClassRunCount>),
    EndPrefixedCapturedClassRun(Box<EndPrefixedCapturedClassRun>),
    EndCapturedWordRecord(Box<EndCapturedWordRecord>),
    EndDescriptionRecord(Box<EndDescriptionRecord>),
    OptionalPath(Box<OptionalPath>),
    AnchoredPrefixWord(Box<AnchoredPrefixWord>),
    ClassSegments(Box<ClassSegmentsCount>),
    AnchoredClassSegments(Box<AnchoredClassSegmentsCount>),
    AnchoredSegmentedWord(Box<AnchoredSegmentedWord>),
    /// One required literal, read back from [`RequiredFacts::pure_literals`](super::RequiredFacts::pure_literals).
    /// The payload identifies the calibrated six-byte ASCII miss cohort.
    ExactLiteral(bool),
    /// One ASCII case-insensitive byte literal.
    CiExactLiteral,
    /// Two or more required literals, read back from the same fact. The
    /// payload is `case_insensitive` (mirrors `literal_set.case_insensitive`
    /// at the offer site): case-sensitive sets build a cheap, plain
    /// Aho-Corasick/Teddy/`memmem`-backed scan, while case-insensitive sets
    /// can trigger `expand_case_variants`'s combinatorial prefilter
    /// construction, which is roughly 500x more expensive. One
    /// `work_equation` arm cannot honestly price both profiles with a
    /// single calibration (see that arm's doc comment), so the payload lets
    /// each be calibrated from its own real measurements.
    LiteralSet(bool),
    /// The bit-parallel automaton, with whether it is line-anchored.
    ///
    /// Carries no plan, like the families whose inputs are memoized on the
    /// context: a plan resolves the 128-byte membership of every packed
    /// position and clones each class behind it, while nothing about
    /// *offering* the family needs more than the shape those positions form
    /// (`shift_and::PackedShape`). The winner builds the plan; a loser never
    /// does.
    ShiftAnd(bool),
    /// The eager table already compiled onto [`EmitContext::dfa`].
    EagerDfa,
    /// The P10 backward walk, already planned onto [`EmitContext::programs`].
    Reverse,
    /// The P9 deterministic capture-writing walk, compiled on demand.
    OnePass,
    /// The P8 bounded active-state walk, compared directly with capture-free
    /// one-pass programs instead of appearing only as a post-selection floor.
    Nfa,
    /// The general emitter: every candidate stream, prefilter, span matcher
    /// and count family the rest of this file assembles. The floor of the
    /// portfolio rather than a fallthrough -- a pattern no specialized family
    /// applies to still *selects*, it does not run out of branches.
    General(Option<Box<AlternationCandidatePlan>>),
}

impl PrimaryBody {
    pub(super) fn complexity(&self, root: &Node, opts: &EmitContext) -> ComplexityBound {
        if matches!(opts.cps_bound(root), CpsWorkBound::Unbounded) && requires_runtime_budget(root)
        {
            return opts.cps_complexity(root);
        }
        match self {
            Self::StaticCps
            | Self::LazyAnySuffix(..)
            | Self::UnicodeWordRuns { .. }
            | Self::UnicodePairRun { .. }
            | Self::PositionalClassSpan
            | Self::ClassRun(_)
            | Self::WordPunctuationRuns(_)
            | Self::WordSpaceLiteral(_)
            | Self::TemplatePlaceholder(_)
            | Self::ClassRunSuffix(_)
            | Self::DelimitedPunctuation(_)
            | Self::WordEndingLiteral(_)
            | Self::GreedyAny(_)
            | Self::GreedyAnyLiteralLine(_)
            | Self::WhitespaceDelimiter(_)
            | Self::FoldedPrefix(_)
            | Self::LiteralRun(_)
            | Self::BoundaryClassRun(_)
            | Self::EndPrefixedCapturedClassRun(_)
            | Self::EndCapturedWordRecord(_)
            | Self::EndDescriptionRecord(_)
            | Self::OptionalPath(_)
            | Self::AnchoredPrefixWord(_)
            | Self::ClassSegments(_)
            | Self::AnchoredClassSegments(_)
            | Self::AnchoredSegmentedWord(_)
            | Self::ExactLiteral(_)
            | Self::CiExactLiteral
            | Self::LiteralSet(_)
            | Self::ShiftAnd(_)
            | Self::EagerDfa
            | Self::Reverse
            | Self::Nfa => ComplexityBound::LinearBytes,
            Self::NumericTokenAlternation(_) | Self::CapturedLiteralSet(_) => {
                ComplexityBound::LinearBytes
            }
            Self::OnePass => opts
                .onepass()
                .map_or(ComplexityBound::Unspecified, |program| {
                    onepass_plan_candidate(program, root, opts).complexity
                }),
            Self::General(Some(plan)) => {
                plan.candidate(
                    opts.pattern_facts.requirements(opts.semantic_profile),
                    opts.capture_count > 0,
                    bounded_match_bytes(root),
                )
                .complexity
            }
            Self::General(None)
                if !matches!(
                    opts.required_facts.selected.fact().content,
                    RequiredContent::None
                ) =>
            {
                ComplexityBound::LinearWithRestart {
                    max_validation_bytes: bounded_match_bytes(root),
                    max_candidates: None,
                }
            }
            Self::General(None) => opts.cps_complexity(root),
        }
    }

    pub(super) fn work_equation(&self, mut work: WorkEquation) -> WorkEquation {
        match self {
            Self::ExactLiteral(six_byte_ascii) => {
                // Preserve the existing sparse-match/dense fit. Genuine
                // misses have a separate six-byte ASCII calibration; see
                // PERF-PLAN.md for its training and held-out measurements.
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_626;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                if *six_byte_ascii {
                    work.sparse_setup_cost = Some(2_350);
                    work.sparse_scan_work = Some(3_125);
                }
                work.expected_candidates = 3_110;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::CiExactLiteral => {
                // `primary-ci-exact-literal` measures `(?i)needle` over 256..=8,192 bytes at two densities.
                // Dense early exits cost 1,436 instructions independent of length. Sparse scans grow
                // from 2,395 to 5,983, with an intercept near 2,279 rather than the dense baseline.
                // A separable equation with one shared setup cost cannot fit both intercepts exactly.
                // Setup 1,732 plus 6,600 expected candidates per density scale 10,000 is a minimax
                // fit with about 20.6% maximum error across the twelve cells.
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_732;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 6_600;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::LiteralSet(case_insensitive) => {
                // Case-sensitive alternatives can select `LiteralRun`, so they cannot calibrate this
                // `LiteralSet` arm. Case-folded set construction costs roughly 500 times as much;
                // its `case_insensitive` payload selects a separate calibration.
                if *case_insensitive {
                    // `primary-literal-set-ci` uses `(?i)Sherlock|Holmes|Watson` and confirms this exact
                    // selected branch with `build_reporting`. Enumerating ASCII case variants, capped
                    // at 1,024 per literal, dominates setup: dense cells cost 1,007,410..=1,008,721
                    // instructions and sparse cells 1,007,249..=1,011,944 across 256..=8,192 bytes.
                    // Setup 1,007,935 plus 393 expected candidates per density scale 1,000 fits all
                    // twelve cells within about 0.08%; adversarial candidate cost is zero.
                    work.calibration = WorkCalibration::MeasuredHeldOut;
                    work.comparison_bias = 0;
                    work.setup_cost = 1_007_935;
                    work.expected_per_byte = 0;
                    work.scan_work = 0;
                    work.density_scale = 1_000;
                    work.expected_candidates = 393;
                    work.adversarial_candidates = 0;
                    work.verifier_work = 1;
                    work.restart_work = 0;
                    work.automaton_width = 0;
                    work.expected_matches = 0;
                    work.adversarial_matches = 0;
                    work.match_publication_cost = 0;
                    work.capture_cost = 0;
                    work.capture_publication_cost = 0;
                    work.operation_work = 0;
                    work.early_termination_credit = 0;
                    work.limit_credit = 0;
                } else {
                    // FewLiterals needs fresh measurements before this estimate can be certified.
                    // Its overlap-safe search bounds later needles by the best match start.
                    // The generated short_find path also changes regimes at 512 bytes, which
                    // one linear WorkEquation cannot model exactly. Keep the estimate without
                    // claiming measured calibration.
                    work.calibration = WorkCalibration::LoweringDerived;
                    work.comparison_bias = 0;
                    work.setup_cost = 1_995;
                    work.expected_per_byte = 0;
                    work.scan_work = 0;
                    work.density_scale = 1_000;
                    work.expected_candidates = 1_620;
                    work.adversarial_candidates = 0;
                    work.verifier_work = 1;
                    work.restart_work = 0;
                    work.automaton_width = 0;
                    work.expected_matches = 0;
                    work.adversarial_matches = 0;
                    work.match_publication_cost = 0;
                    work.capture_cost = 0;
                    work.capture_publication_cost = 0;
                    work.operation_work = 0;
                    work.early_termination_credit = 0;
                    work.limit_credit = 0;
                }
            }
            Self::LazyAnySuffix(..) => {
                // Measured via the existing `primary-lazy-suffix` fixture
                // (`(?s:.*?)needle`, sample `"needle"`) across
                // 256/512/1024/2048/4096/8192 bytes, both densities. Same
                // "two different flat baselines" shape as `ExactLiteral`/
                // `CiExactLiteral`: `dense` (lazy suffix matches
                // immediately) measures essentially flat at 1,440-1,443,
                // while `sparse` (no match present, scans to the end)
                // measures a clean affine growth from 2,276 at 256 bytes to
                // 3,522 at 8,192 bytes with an apparent zero-length
                // intercept (~2,236) well above the dense flat value.
                // `setup_cost = 1,734` with `expected_candidates = 3,025`
                // per `density_scale = 10,000` (`adversarial_candidates =
                // 0`) is the minimax fit across all twelve cells, holding
                // ~20.4% max error -- the best this shape admits under the
                // model (see `CiExactLiteral`'s doc comment for why).
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_734;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 3_025;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::UnicodeWordRuns { .. } => {
                // Measured via the existing `primary-unicode-word-runs`
                // fixture (`\b(?:\w{3}\W){2}\w{3}\b`, sample
                // `"abc-def-ghi"`) across 256/512/1024/2048/4096/8192
                // bytes, both densities. `dense` is perfectly flat at 1,697
                // across all six lengths; `sparse` grows affinely from
                // 4,885 at 256 bytes to 108,059 at 8,192 bytes, and its
                // fitted intercept (~1,557) lands close to the dense flat
                // value, so (unlike `LazyAnySuffix`/`ExactLiteral`) a
                // single shared `setup_cost` fits both regimes well despite
                // the much steeper slope. `setup_cost = 1,674` with
                // `expected_candidates = 12,805` per `density_scale =
                // 1,000` (a finer `density_scale` than most other fits, to
                // represent this family's much larger per-byte rate)
                // predicts all twelve measured cells within ~1.39%. The
                // previous `set_density_work(1_500, 13_200, 0, 1_024)`
                // (rate `13_200 / 1_024 ≈ 12.89`/byte) was already close on
                // slope but under-predicted the dense cells by ~12%
                // (predicting 1,500 against a measured 1,697).
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_674;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 1_000;
                work.expected_candidates = 12_805;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::UnicodePairRun { .. } => {
                // Measured via the existing `primary-unicode-pair-runs`
                // fixture (`(?:\p{L}\p{N}){3}!`, sample `"A1B2C3!"`) across
                // 256/512/1024/2048/4096/8192 bytes, both densities.
                // `dense` is perfectly flat at 1,529 across all six
                // lengths; `sparse` grows affinely from 2,925 at 256 bytes
                // to 46,579 at 8,192 bytes, with a fitted intercept
                // (~1,517) very close to the dense flat value. `setup_cost
                // = 1,526` with `expected_candidates = 5,488` per
                // `density_scale = 1,000` (`adversarial_candidates = 0`)
                // predicts all twelve measured cells within ~0.21%, the
                // tightest fit of this entire batch of six formerly stale
                // arms. The previous `set_density_work(1_395, 5_500, 0,
                // 1_024)` (rate `5_500 / 1_024 ≈ 5.37`/byte) had a very
                // similar slope but under-predicted the dense cells by
                // ~9.6% (predicting 1,395 against a measured 1,529).
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_526;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 1_000;
                work.expected_candidates = 5_488;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // The selected `[A-Z][a-z]*` scanner is measured over 256..=8,192 bytes at both
            // densities. Dense early exits cost 1,547 instructions; sparse scans grow by about
            // 8.0 instructions per byte with intercept 1,565.
            // Setup 1,550 plus 80,200 expected candidates per density scale 10,000, zero
            // adversarial candidates, and verifier work 1 fit all twelve cells within 0.21%.
            Self::PositionalClassSpan => {}
            Self::ClassRun(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_550;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 80_200;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // Fitted from six real Callgrind measurements (lengths
            // 256/512/1024/2048/4096/8192 bytes, both densities) of the
            // generated `\w+|[^\w\s]+`-shaped word/punctuation run scanner's
            // own (`selected`) cost, using the same `find_word_or_
            // punctuation_run` `CountKernel::ClassRun` kernel as
            // `PrimaryBody::ClassRun` (see above), and showing the same
            // clean shape: `dense` (word run starting immediately) measures
            // perfectly flat at 1,585 across all six lengths (zero
            // variance); `sparse` (leading word byte rare) grows with an
            // almost noise-free ~8.0 instructions/byte slope whose
            // regression intercept (1,564) lands within 1.3% of the dense
            // flat value. `setup_cost = 1,580` plus `expected_candidates =
            // 79,730` (sparse) per `density_scale = 10,000`,
            // `adversarial_candidates = 0` (dense flat), `verifier_work = 1`
            // predicts all twelve measured `selected` cells within 0.32%
            // (verified directly against the rebuilt release binary's own
            // `--predict` output, which reproduces the hand-fit calculation
            // exactly cell-for-cell). The previous flat
            // `set_density_work(16, 1, 1, 1)` under-predicted the measured
            // 8,192-byte sparse cost (67,105) by over 4,000x.
            Self::WordPunctuationRuns(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_580;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 79_730;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // One equation covers `WordSpaceLiteral`, `TemplatePlaceholder`, `ClassRunSuffix`,
            // and `DelimitedPunctuation`; this grouped arm cannot distinguish their variants.
            // Dense costs are 1,927, 1,891, 1,940, and about 1,584 instructions; sparse slopes
            // range from 0.118 to 0.282 instructions per byte. Setup 1,650 plus 1,950 expected
            // candidates per density scale 10,000, zero adversarial candidates, and verifier
            // work 1 is a minimax compromise with about 24.5% maximum error over 24 cells.
            // See `PERF-PLAN.md` for the per-variant measurements.
            Self::WordSpaceLiteral(_)
            | Self::TemplatePlaceholder(_)
            | Self::ClassRunSuffix(_)
            | Self::DelimitedPunctuation(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_650;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 1_950;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // Fitted from six real Callgrind measurements (lengths
            // 256/512/1024/2048/4096/8192 bytes, both densities) of the
            // generated `\b\w+9\b`-shaped word-ending-literal scanner's own
            // (`selected`) cost. `dense` (word ending in the literal byte
            // starting immediately) measures nearly flat (1,582-1,585
            // across all six lengths); `sparse` (ending byte rare) grows
            // with a shallow ~0.05 instructions/byte slope. `setup_cost =
            // 1,630` plus `expected_candidates = 620` per `density_scale =
            // 10,000`, `adversarial_candidates = 0`, `verifier_work = 1`
            // predicts all twelve measured `selected` cells within 3.0%.
            // The previous flat `set_density_work(12, 1, 1, 1)`
            // under-predicted the measured 8,192-byte sparse cost (2,104)
            // by over 170x.
            Self::WordEndingLiteral(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_630;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 620;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // Fitted from six real Callgrind measurements (lengths
            // 256/512/1024/2048/4096/8192 bytes, both densities) of the
            // generated `.*`-shaped `find`'s own (`selected`) cost, which
            // always succeeds and must scan to its terminator byte (or the
            // haystack end) regardless of where any "match" would be, so
            // density barely changes its shape at all (dense measured only
            // 4-9 instructions below sparse at every length): `setup_cost =
            // 1,377` plus a real ~0.102 instructions/byte scan slope
            // (`expected_candidates`/`adversarial_candidates` = 1,020 per
            // `density_scale` = 10,000, identical for both densities)
            // predicts all twelve measured `selected` cells within 0.8%. The
            // previous flat `set_density_work(4, 1, 1, 1)` predicted
            // essentially a constant ~5 regardless of length,
            // under-predicting the measured 8,192-byte cost (2,211) by over
            // 400x. `selected` and `forced` are measured within 9
            // instructions of each other at every cell, so this family's
            // selection (unlike `FoldedPrefix`'s, see PERF-PLAN.md) carries
            // no dead-band risk. (The generic `Cps` fallback's own
            // `forced`-column prediction is a separate, pre-existing, and
            // much more wildly miscalibrated equation -- see PERF-PLAN.md
            // for the `ratio_error` self-check failure it causes here,
            // which is not a defect in this arm's fit.)
            Self::GreedyAny(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_377;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 1_020;
                work.adversarial_candidates = 1_020;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // The line scanner searches to the terminator after finding its literal.
            // Without a terminator, both dense and sparse inputs scan to the end.
            // The sparse rate is higher because locating the literal also scans a long
            // prefix. Calibrated costs must reflect both regimes so this family does
            // not displace a cheaper CPS fallback on sparse input.
            Self::GreedyAnyLiteralLine(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_702;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 26_075;
                work.adversarial_candidates = 1_026;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // Fitted from six real Callgrind measurements (lengths
            // 256/512/1024/2048/4096/8192 bytes, both densities) of the
            // generated `\s*X\s*`-shaped delimiter scanner's find. The
            // `dense` corpus (delimiter repeated from the very start)
            // measures perfectly flat at 1,379 instructions regardless of
            // length (zero variance across all six lengths), matched by a
            // flat `setup_cost = 1,415` with `adversarial_candidates = 0`
            // (2.6% off the flat baseline). The `sparse` corpus (one
            // delimiter buried in the middle of an otherwise-delimiter-free
            // haystack) grows only mildly with length -- a real but small
            // ~0.0516 instructions/byte scan slope
            // (`expected_candidates = 516` per `density_scale = 10,000`)
            // that predicts all six sparse cells within 2.4%; `setup_cost`
            // is a deliberate compromise between the dense regime's exact
            // flat value (1,379) and the sparse regime's regression
            // intercept (1,449) since both must share one field, and the
            // two are reconciled to within 3% rather than either being
            // fitted exactly. The previous flat
            // `set_density_work(4, 1, 1, 1)` predicted a small constant
            // regardless of length, under-predicting the measured
            // 8,192-byte sparse cost (1,870) by over 15x. `selected`
            // (1,379-1,870) is always dramatically cheaper than `forced`
            // (1,350-103,738, since the generic `Cps` fallback must
            // backtrack through every candidate position in a haystack
            // with no delimiter at the very start) -- the opposite of
            // `EmailValidator`'s finding, and no dead-band risk here.
            Self::WhitespaceDelimiter(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_415;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 516;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // Fitted from six real Callgrind measurements (lengths
            // 256/512/1024/2048/4096/8192 bytes, both densities) of
            // `FoldedPrefixSearcher`'s actual `Find`-shaped scan, not derived
            // from the `candidate_density` shape `set_density_work` assumes
            // (see PERF-PLAN.md's Fifth issue, and the `LiteralRun` fit this
            // mirrors): a dense (first-byte) match is flat, ~3,100
            // instructions regardless of length (measured 3,094-3,145, within
            // 1.5% of this one shared setup term), and a sparse
            // (single mid-haystack) match adds a small, real per-byte scan
            // cost of about 0.453 instructions/byte, not a per-candidate
            // verifier cost scaled 1:1 with the whole haystack.
            // `expected_candidates`/`density_scale` (453/1000) represents
            // that measured sparse slope via the one term the model lets
            // vary by density; `adversarial_candidates = 0` keeps the dense
            // total flat. All twelve measured cells (both densities, six
            // lengths) matched this fit within 0.4% (sparse) or 1.5%
            // (dense), far inside the self-check's 3.25x tolerance; the
            // previous flat `set_density_work(12, 1, 1, 1)` under-predicted
            // every sparse cell by 2.7x-5.7x (e.g. 8,192 bytes: predicted 20,
            // measured 6,815).
            Self::FoldedPrefix(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 3_100;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 1_000;
                work.expected_candidates = 453;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // Fitted from six real Callgrind measurements (lengths
            // 256/512/1024/2048/4096/8192 bytes, both densities) of
            // `LiteralRunSearcher`'s actual `Find`-shaped scan, not derived
            // from the `candidate_density` shape `set_density_work` assumes
            // (see PERF-PLAN.md's Fifth issue): a dense (first-byte) match is
            // flat, O(1) regardless of length, and a sparse (single
            // mid-haystack) match costs a small, real per-byte scan rate, not
            // a per-candidate verifier cost scaled 1:1 with the whole
            // haystack. `setup_cost` represents both densities' shared flat
            // overhead (~1825-1880 measured, matched within 2% by 1852);
            // `expected_candidates`/`density_scale` (147/1000) represents the
            // measured ~0.147 instructions/byte sparse scan slope via the one
            // term the model lets vary by density;
            // `adversarial_candidates = 0` keeps the dense total flat. All
            // twelve measured cells (both densities, six lengths) matched
            // this fit within roughly 2%, far inside the self-check's 3.25x
            // tolerance; the previous flat `verifier_work = 1`
            // under-predicted most of these same cells by up to 7.2x.
            Self::LiteralRun(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_852;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 1_000;
                work.expected_candidates = 147;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            // Fitted from six real Callgrind measurements (lengths
            // 256/512/1024/2048/4096/8192 bytes, both densities) of the
            // generated `\b\w+\b`-shaped boundary-class-run scanner's own
            // (`selected`) cost (this is the only offer of
            // `PlanBackend::CountKernel(CountKernel::ClassRun)` whose
            // detector, `boundary_class_run_count`, genuinely matches a
            // bare `\b CLASS+ \b` pattern -- unlike `ClassRun`/
            // `WordPunctuationRuns`/`ClassSegments`, which require a
            // 2-node or `Alternate`-shaped concatenation that a boundary
            // pair does not produce). Since `\w` without an ASCII-only
            // flag is Unicode-aware, this family's generated code
            // dispatches to `find_unicode_word_run`, not the generic
            // `find_boundary_class_run` helper used when the class is
            // ASCII-only and `tail_all_word` is false. `dense` (word run
            // starting immediately) measures perfectly flat at 1,551
            // across all six lengths (zero variance); `sparse` (word byte
            // rare) grows with a very clean ~8.5 instructions/byte slope
            // whose regression intercept (1,585) lands within 2.2% of the
            // dense flat value. `setup_cost = 1,580` plus
            // `expected_candidates = 85,000` (sparse) per `density_scale =
            // 10,000`, `adversarial_candidates = 0` (dense flat),
            // `verifier_work = 1` predicts all six measured sparse cells
            // within 0.08% (verified directly against the rebuilt release
            // binary's own `--predict` output, which reproduces the
            // hand-fit calculation exactly cell-for-cell). The previous
            // flat `set_density_work(16, 1, 1, 1)` under-predicted the
            // measured 8,192-byte sparse cost (71,224) by over 4,000x.
            Self::BoundaryClassRun(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_580;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 85_000;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::EndPrefixedCapturedClassRun(_) => {
                // Measured via `primary-end-prefixed-captured-class-run`
                // (`ID-([a-z]+)[.!]?$`, sample `"ID-ab!"`) across
                // 256/512/1024/2048/4096/8192 bytes, both densities. The
                // bench's `selected` cost for the *dense* corpus is the one
                // that grows steeply here (not flat, unlike most other
                // `Span`-backend families), because every repeated "ID-..."
                // occurrence in the dense corpus is a real
                // `find_end_prefixed_class_run` candidate that reaches the
                // verifier; the harness's `--predict dense` path reads
                // `adversarial_total`/`adversarial_candidates`
                // (`p12_family_attribution.rs`'s `predicted_total`), so the
                // growth term belongs on `adversarial_candidates`, not
                // `expected_candidates`. The sparse curve is a near-perfect
                // line (slope 0.3125 instr/byte, i.e. `scan_work = 3_125`
                // per `density_scale = 10_000`), shared by both totals. Fit:
                // `adversarial_candidates = 213_500` per `density_scale =
                // 10_000`, `verifier_work = 1`, `expected_candidates = 0`.
                // This combination predicts all twelve measured cells within
                // ~1.2%, a genuine tight fit, confirmed against the release
                // binary's own `--predict` output. The previous flat
                // `set_density_work(12, 1, 1, 1)` under-predicted the
                // measured 8,192-byte dense cost (180,977) by nearly 4,500x.
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 2_000;
                work.expected_per_byte = 0;
                work.scan_work = 3_125;
                work.density_scale = 10_000;
                work.expected_candidates = 0;
                work.adversarial_candidates = 213_500;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::EndCapturedWordRecord(_) => {
                // Measured via `primary-end-captured-word-record`
                // (`(\w+)Controller(?:::(?:\w+)Action)?$`, sample
                // `"FooController::BarAction"`) across
                // 256/512/1024/2048/4096/8192 bytes, both densities. The
                // generated `find_end_captured_word_record` scanner is a
                // direct end-anchored search (it inspects only the tail of
                // the haystack, not the whole buffer), so measured cost is
                // completely flat with length and density: 1,382
                // instructions (sparse) and 1,377 instructions (dense)
                // across all six lengths. `setup_cost = 1_380` predicts all
                // twelve measured cells within ~0.22%. The previous flat
                // `set_density_work(12, 1, 1, 1)` under-predicted this
                // measured cost by roughly 115x.
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_380;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 0;
                work.adversarial_candidates = 0;
                work.verifier_work = 0;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::EndDescriptionRecord(_) | Self::OptionalPath(_) => {
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_400;
                work.expected_per_byte = 1;
                work.scan_work = 1;
                work.density_scale = 10_000;
                work.expected_candidates = 0;
                work.adversarial_candidates = 0;
                work.verifier_work = 0;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::AnchoredPrefixWord(_) => {
                // Measured via `primary-anchored-prefix-word`
                // (`^(?:const |in |out )*(\w+)`, sample
                // `"const in out foo"`) across
                // 256/512/1024/2048/4096/8192 bytes, both densities.
                // Completely flat in both length and density (1,514-1,551
                // sparse, 1,594 dense), consistent with a start-anchored
                // direct scanner that inspects only a fixed prefix of the
                // haystack rather than scanning the whole buffer.
                // `setup_cost = 1_553` alone (all other terms zero) predicts
                // all twelve measured cells within ~2.6%. The previous flat
                // `set_density_work(12, 1, 1, 1)` under-predicted this
                // measured cost by roughly 130x.
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_553;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 0;
                work.adversarial_candidates = 0;
                work.verifier_work = 0;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::ClassSegments(plan) => {
                // `primary-class-segments` measures `[\p{L}\p{N}]+(?:['\x{2019}\-][\p{L}\p{N}]+)*`
                // over 256..=8,192 bytes at both densities. Dense cost is 1,617 instructions;
                // sparse growth is about 7.0 instructions per byte with intercept 1,563.
                // Setup 1,605 plus 69,450 expected candidates per density scale 10,000 and
                // verifier work 1 fit all twelve cells within 0.83%.
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_605;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 69_450;
                work.adversarial_candidates = 0;
                work.verifier_work = 1;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
                if plan.paired {
                    work.calibration = WorkCalibration::LoweringDerived;
                }
            }
            Self::AnchoredClassSegments(_) => {
                // Measured via `primary-anchored-class-segments`
                // (`\A[a-zA-Z_]\w*[!?=]?\z`, sample `"foo_bar!"`) across
                // 256/512/1024/2048/4096/8192 bytes, both densities.
                // Completely flat in both length and density (1,449
                // sparse, 1,581-1,621 dense), consistent with a fully
                // `\A`/`\z`-anchored direct scanner that inspects only a
                // fixed region of the haystack rather than scanning the
                // whole buffer. `setup_cost = 1,530` alone (all other
                // terms zero) predicts all twelve measured cells within
                // ~5.6%. The previous flat `set_density_work(8, 1, 1, 1)`
                // under-predicted this measured cost by roughly 180x.
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_530;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 0;
                work.adversarial_candidates = 0;
                work.verifier_work = 0;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::AnchoredSegmentedWord(_) => {
                // Measured via `primary-anchored-segmented-word`
                // (`\A[a-z]\w*(?:::[a-z]\w*)*\z`, sample `"foo::bar::baz"`)
                // across 256/512/1024/2048/4096/8192 bytes, both
                // densities. Completely flat in both length and density
                // (1,478 sparse, 1,639-1,652 dense), consistent with a
                // fully `\A`/`\z`-anchored direct scanner that inspects
                // only a fixed region of the haystack rather than scanning
                // the whole buffer. `setup_cost = 1,560` alone (all other
                // terms zero) predicts all twelve measured cells within
                // ~5.6%. The previous flat `set_density_work(8, 1, 1, 1)`
                // under-predicted this measured cost by roughly 185x.
                work.calibration = WorkCalibration::MeasuredHeldOut;
                work.comparison_bias = 0;
                work.setup_cost = 1_560;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.density_scale = 10_000;
                work.expected_candidates = 0;
                work.adversarial_candidates = 0;
                work.verifier_work = 0;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::ShiftAnd(line_anchored) => {
                if *line_anchored {
                    // Measured via the existing `primary-shift-and-line`
                    // fixture (`(?m)^[ab][cd]...[CD][EF]$`, sample
                    // `"acegikmoqsuwyACE"`) across
                    // 256/512/1024/2048/4096/8192 bytes, both densities.
                    // Growth was nearly identical in both densities (1,541
                    // to 2,334 sparse, 1,541 to 2,347 dense), consistent
                    // with a per-line bit-parallel scan whose cost is driven
                    // by how many lines the buffer holds rather than by
                    // candidate density -- so the growth belongs on
                    // `scan_work` (density-independent), not
                    // `expected_candidates`/`adversarial_candidates`
                    // (density-gated). `setup_cost = 1,508` plus `scan_work
                    // = 1,016` per `density_scale = 10,000` predicts all
                    // twelve measured cells within ~0.44%. The previous
                    // `set_density_work(11, 0, 1_200, 4_096)` under-predicted
                    // the measured 8,192-byte cost by roughly 100x.
                    work.calibration = WorkCalibration::MeasuredHeldOut;
                    work.comparison_bias = 0;
                    work.setup_cost = 1_508;
                    work.expected_per_byte = 0;
                    work.scan_work = 1_016;
                    work.density_scale = 10_000;
                    work.expected_candidates = 0;
                    work.adversarial_candidates = 0;
                    work.verifier_work = 0;
                    work.restart_work = 0;
                    work.automaton_width = 0;
                    work.expected_matches = 0;
                    work.adversarial_matches = 0;
                    work.match_publication_cost = 0;
                    work.capture_cost = 0;
                    work.capture_publication_cost = 0;
                    work.operation_work = 0;
                    work.early_termination_credit = 0;
                    work.limit_credit = 0;
                } else {
                    // Measured via the existing `primary-shift-and`
                    // fixture (`[ab][cd]...[CD][EF]`, sample
                    // `"acegikmoqsuwyACE"`) across
                    // 256/512/1024/2048/4096/8192 bytes, both densities.
                    // Dense is flat (~1,550-1,560, consistent with finding
                    // the first match quickly and terminating early);
                    // sparse is a clean line (slope ~0.118 instr/byte),
                    // consistent with scanning further before finding, or
                    // failing to find, a candidate. Per the established
                    // `--predict` convention (sparse reads
                    // `expected_total`/`expected_candidates`), the growth
                    // belongs on `expected_candidates`. `setup_cost =
                    // 1,565` plus `expected_candidates = 1,195` per
                    // `density_scale = 10,000` and `verifier_work = 1`
                    // predicts all twelve measured cells within ~0.97%.
                    // The previous `set_density_work(1_370, 120, 0,
                    // 1_024)` under-predicted the measured 8,192-byte
                    // sparse cost (2,547) by roughly 1.7x and did not
                    // capture the flat dense shape at all.
                    work.calibration = WorkCalibration::MeasuredHeldOut;
                    work.comparison_bias = 0;
                    work.setup_cost = 1_565;
                    work.expected_per_byte = 0;
                    work.scan_work = 0;
                    work.density_scale = 10_000;
                    work.expected_candidates = 1_195;
                    work.adversarial_candidates = 0;
                    work.verifier_work = 1;
                    work.restart_work = 0;
                    work.automaton_width = 0;
                    work.expected_matches = 0;
                    work.adversarial_matches = 0;
                    work.match_publication_cost = 0;
                    work.capture_cost = 0;
                    work.capture_publication_cost = 0;
                    work.operation_work = 0;
                    work.early_termination_credit = 0;
                    work.limit_credit = 0;
                }
            }
            Self::NumericTokenAlternation(_) => {
                // Same hand-picked-constant shape as `set_density_work`'s
                // callers (round numbers, no cited Callgrind sweep or
                // held-out check) -- it is written out inline only because it
                // leaves `density_scale` at the generic candidate's value
                // instead of overriding it. `LoweringDerived` is the honest
                // label; see `set_density_work`'s doc comment for why.
                work.calibration = WorkCalibration::LoweringDerived;
                work.comparison_bias = 0;
                work.setup_cost = 34;
                work.expected_per_byte = 0;
                work.scan_work = 0;
                work.expected_candidates = 0;
                work.adversarial_candidates = 0;
                work.verifier_work = 0;
                work.restart_work = 0;
                work.automaton_width = 0;
                work.expected_matches = 0;
                work.adversarial_matches = 0;
                work.match_publication_cost = 0;
                work.capture_cost = 0;
                work.capture_publication_cost = 0;
                work.operation_work = 0;
                work.early_termination_credit = 0;
                work.limit_credit = 0;
            }
            Self::StaticCps
            | Self::CapturedLiteralSet(_)
            | Self::EagerDfa
            | Self::Reverse
            | Self::OnePass
            | Self::Nfa
            | Self::General(_) => {}
        }
        work
    }
}
