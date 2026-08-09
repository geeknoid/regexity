//! Execution-plan selection and public reporting checks.

use regexity_macros_impl::dialect::Dialect;
use regexity_macros_impl::{
    AdvancePlan, AnchorPlan, BackendDecline, CandidateAdvance, CandidateSource, CapturePlan,
    CodegenFacts, ComplexityBound, CountKernel, DispatchDecision, FallbackPlan, LoweringMode,
    MAX_DISPATCH_ARMS, MAX_DISPATCH_BRANCH_DEPTH, MEDIUM_BAND_MAX_LEN, OperationSelectionKind,
    PlanBackend, RegexBuilder, RegexOperation, RequiredContent, RequiredDirection,
    RequiredPosition, SHORT_BAND_MAX_LEN, SingleEligibility, ValidatorPlan, WorkCalibration,
};

#[path = "../support/selected_count.rs"]
mod selected_count;

fn reporting(name: &str, pattern: &str, dialect: Dialect) -> (String, CodegenFacts) {
    let (tokens, facts) = RegexBuilder::new(name, pattern)
        .dialect(dialect)
        .build_reporting()
        .expect("plan fixture compiles");
    (tokens.to_string(), facts)
}

fn contains_tagged_pike(generated: &str) -> bool {
    generated.contains("direct_find_span_captures") || generated.contains("pike_find_span_captures")
}

#[test]
fn literal_codegen_facts_report_operation_plans() {
    let facts = RegexBuilder::new("LiteralPlan", "needle")
        .codegen_facts()
        .expect("literal pattern compiles");

    assert_eq!(facts.plans.find.candidate, CandidateSource::Literal);
    assert_eq!(facts.plans.find.validator, ValidatorPlan::Exact);
    assert_eq!(facts.plans.find.backend, PlanBackend::Literal);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::ExactLiteral)
    );
    assert_eq!(facts.plans.count.lowering, LoweringMode::RuntimeKernel);
}

#[test]
fn operation_plans_report_pre_emission_size_estimates() {
    let literal = RegexBuilder::new("LiteralSize", "needle")
        .codegen_facts()
        .expect("literal pattern compiles");
    let literal_size = literal.plans.count.size_estimate();
    assert_eq!(literal_size.emitted_functions, 1);
    assert_eq!(literal_size.generated_units, 0);
    assert_eq!(literal_size.descriptor_bytes, 0);
    let portfolio_size = literal.plans.size_estimate();
    assert!(portfolio_size.emitted_functions >= literal_size.emitted_functions);
    assert!(portfolio_size.generated_units >= literal_size.generated_units);

    let generated = RegexBuilder::new("GeneratedSize", r"a.*b")
        .codegen_facts()
        .expect("general pattern compiles");
    let generated_size = generated.plans.find.size_estimate();
    assert!(generated_size.emitted_functions > 0);
    assert!(generated_size.generated_units > 0);

    let descriptor = RegexBuilder::new("DescriptorSize", r"prefix([A-Za-z]+)suffix")
        .codegen_facts()
        .expect("descriptor-backed pattern compiles");
    let descriptor_size = descriptor.plans.count.size_estimate();
    assert_eq!(
        descriptor.plans.count.lowering,
        LoweringMode::RuntimeDescriptor
    );
    assert!(descriptor_size.descriptor_bytes > 0);
}

#[test]
fn reverse_end_candidate_fact_is_the_emitted_token_source() {
    let (tokens, facts) = RegexBuilder::new("ReverseEndPlan", r".*[Q][a-z]\z")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Reverse)
        .build_reporting()
        .expect("forced reverse probe fixture compiles");
    let tokens = tokens.to_string();
    assert_eq!(
        facts.strategy,
        regexity_macros_impl::SearchStrategy::ReverseAnchored
    );
    assert_eq!(facts.plans.find.required.position, RequiredPosition::End);
    assert_eq!(
        facts.plans.find.required.direction,
        RequiredDirection::Reverse
    );
    assert_eq!(
        facts.plans.find.candidate,
        CandidateSource::ReverseRequiredAtom
    );
    assert_eq!(facts.plans.find.validator, ValidatorPlan::Bidirectional);
    assert_eq!(
        facts.plans.find.required.candidate_advance,
        CandidateAdvance::NextPosition
    );
    assert_eq!(facts.plans.find.advance, AdvancePlan::NonOverlappingForward);
    assert!(tokens.contains("checked_sub"), "{tokens}");
    assert!(tokens.contains("find_start"), "{tokens}");
}

#[test]
fn reverse_program_accepts_position_dependent_regular_assertions() {
    RegexBuilder::new("ReverseAsciiBoundary", r"(?s:.)*(?-u:\b)needle\z")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Reverse)
        .codegen_facts()
        .expect("ASCII word context compiles in a forced reverse program");
    RegexBuilder::new("ReverseLineBoundary", r"(?s:.)*(?m:^needle)\z")
        .dialect(Dialect::Rust)
        .force_backend(PlanBackend::Reverse)
        .codegen_facts()
        .expect("single-byte line context compiles in a forced reverse program");
    for (name, pattern, dialect) in [
        ("ReverseInnerEndZ", r"(?s:.)*\Z\n\z", Dialect::Pcre),
        (
            "ReverseInnerEndZAny",
            "(?s:.)*\\Z\u{2028}\\z",
            Dialect::Java,
        ),
    ] {
        RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .force_backend(PlanBackend::Reverse)
            .codegen_facts()
            .expect("nonterminal end assertion compiles in a forced reverse program");
    }

    let pattern = r"((?s:.)*(?m:^)[a-z]*)\z";
    let (tokens, facts) = RegexBuilder::new("ReverseJavaLineBoundary", pattern)
        .dialect(Dialect::Java)
        .build_reporting()
        .expect("assertion-bearing end-constrained pattern compiles");
    assert_eq!(
        facts.backends.chosen,
        PlanBackend::Reverse,
        "{pattern} did not reach the normal reverse planner"
    );
    assert!(facts.operations.find().dispatch.banded);
    let tokens = tokens.to_string();
    assert!(tokens.contains("bytes . len () <= 192"), "{tokens}");
    assert!(tokens.contains("byte == 0xE2"), "{tokens}");
    let bench_pattern = r"((?s:.){1,64}(?m:^)[a-z]*)\z";
    let bench_facts = RegexBuilder::new("ReverseAssertionBench", bench_pattern)
        .dialect(Dialect::Java)
        .codegen_facts()
        .expect("benchmark pattern compiles");
    assert_eq!(
        bench_facts.backends.chosen,
        PlanBackend::Reverse,
        "{bench_pattern} did not reach the normal reverse planner"
    );
    assert!(bench_facts.operations.find().dispatch.banded);
}

#[test]
fn reverse_program_accepts_unicode_word_boundaries_with_positional_pike() {
    let builder = RegexBuilder::new("ReverseUnicodeBoundary", r"(?s:.)*\b[a-z]{1,8}\z")
        .dialect(Dialect::Rust);
    let ordinary = builder
        .codegen_facts()
        .expect("the ordinary matcher compiles");
    assert_eq!(ordinary.backends.chosen, PlanBackend::Dfa);
    let facts = builder
        .force_backend(PlanBackend::Reverse)
        .codegen_facts()
        .expect("the Unicode-aware reverse program compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    assert!(!facts.operations.find().dispatch.banded);
}

#[test]
fn specialized_count_plan_is_reported_by_the_selected_route() {
    let facts = RegexBuilder::new("ClassCountPlan", r"[A-Za-z0-9+/=_-]{32,}")
        .codegen_facts()
        .expect("class-run pattern compiles");

    assert!(matches!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::ClassRun | CountKernel::Record)
    ));
}

#[test]
fn pure_unicode_class_runs_use_the_class_run_count_kernel() {
    let facts = RegexBuilder::new("UnicodeDigitRunCount", r"\d+")
        .dialect(Dialect::Rust)
        .codegen_facts()
        .expect("Unicode class-run pattern compiles");

    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::ClassRun)
    );
}

#[test]
fn anchored_alternation_uses_the_single_result_count_kernel() {
    let facts = RegexBuilder::new("AnchoredAlternationCount", r"^(foo|bar)+$")
        .dialect(Dialect::Rust)
        .codegen_facts()
        .expect("anchored alternation compiles");

    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Anchored)
    );
}

#[test]
fn greedy_any_literal_uses_the_record_count_kernel() {
    let (tokens, facts) = RegexBuilder::new("GreedyAnyLiteralCount", r".*QZXJKVBP")
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("greedy any-prefix pattern compiles");

    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Record)
    );
    assert!(tokens.to_string().contains("GREEDY_ANY_LITERAL_FINDER"));
}

#[test]
fn unbounded_end_anchored_class_literal_uses_direct_count() {
    let facts = RegexBuilder::new("EndAnchoredRunCount", r"[a-z]+_END\z")
        .dialect(Dialect::Rust)
        .codegen_facts()
        .expect("end-anchored run compiles");

    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::EndAnchored)
    );
}

#[test]
fn long_bounded_class_literal_suffix_statically_selects_cps() {
    let facts = RegexBuilder::new("BoundedClassLiteralSuffix", r"[a-z]{16,32}xq")
        .codegen_facts()
        .expect("bounded class literal suffix compiles");

    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    assert!(!facts.operations.find().dispatch.banded);
}

#[test]
fn literal_set_count_plan_is_the_lowered_token_source() {
    for (name, pattern, kernel, helper) in [
        (
            "CommonPrefixPlan",
            r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
            CountKernel::LiteralSet,
            "count_common_prefix_class_suffixes",
        ),
        (
            "DisjointSuffixPlan",
            r"ln -s|<\(",
            CountKernel::DisjointSuffixLiterals,
            "DisjointSuffixLiterals :: new",
        ),
        (
            "OptionalPrefixPlan",
            r"(?i)(?:git\+)?(?:https?|ftps?|ssh|git|s3|gs)://",
            CountKernel::OptionalPrefixLiterals,
            "count_folded_bare_suffix_literals",
        ),
    ] {
        let (tokens, facts) = reporting(name, pattern, Dialect::Rust);
        assert_eq!(
            facts.plans.count.backend,
            PlanBackend::CountKernel(kernel),
            "{tokens}"
        );
        assert!(matches!(
            facts.plans.count.lowering,
            LoweringMode::RuntimeKernel | LoweringMode::RuntimeDescriptor
        ));
        assert!(matches!(
            facts.plans.count.required.content,
            regexity_macros_impl::RequiredContent::LiteralSet {
                alternatives,
                min_bytes
            } if alternatives > 0 && min_bytes > 0
        ));
        if name == "CommonPrefixPlan" {
            assert_eq!(
                facts.operations.count().work.calibration,
                WorkCalibration::MeasuredHeldOut
            );
            assert!(
                facts.operations.count().dispatch.banded,
                "{:?}",
                facts.plans.count.required
            );
            let arms = facts
                .operations
                .count()
                .dispatch
                .iter()
                .map(|arm| arm.backend)
                .collect::<Vec<_>>();
            assert_eq!(
                arms,
                vec![
                    PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix),
                    PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix),
                    PlanBackend::CountKernel(CountKernel::LiteralSet),
                ]
            );
            assert_eq!(
                facts
                    .operations
                    .count()
                    .dispatch
                    .iter()
                    .nth(1)
                    .expect("test fixture must compile or produce the expected match")
                    .alternate_backend,
                Some(PlanBackend::CountKernel(CountKernel::LiteralSet))
            );
            assert!(tokens.contains("set () . count"), "{tokens}");
        }
        assert!(tokens.contains(helper), "{tokens}");
    }
}

#[test]
fn ordinary_literal_alternation_count_uses_the_selected_direct_span() {
    let (tokens, facts) = reporting(
        "OrdinaryLiteralSetPlan",
        r"(?:alpha|bravo|charlie)",
        Dialect::Rust,
    );
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::LiteralSet)
    );
    let body = selected_count::body(
        tokens.parse().expect("generated tokens"),
        "OrdinaryLiteralSetPlan",
    );
    assert!(body.contains("LiteralRunSearcher :: new"), "{body}");
    assert!(
        body.contains(r#"& ["alpha" , "bravo" , "charlie"]"#),
        "{body}"
    );
    assert!(body.contains(". count (bytes"), "{body}");
    assert!(!body.contains("count_spans"), "{body}");
}

#[test]
fn folded_literal_alternation_count_uses_the_selected_span() {
    let (tokens, facts) = reporting(
        "FoldedProbePlan",
        r"(?i)(?:foo-bar|baz-bar|qux-bar)",
        Dialect::Rust,
    );
    assert_eq!(facts.backends.chosen, PlanBackend::Span);
    assert_eq!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::LiteralSet)
    );
    let body = selected_count::body(tokens.parse().expect("generated tokens"), "FoldedProbePlan");
    assert!(body.contains("FoldedPrefixSearcher :: new"), "{body}");
    for literal in ["foo-bar", "baz-bar", "qux-bar"] {
        assert!(body.contains(&format!("literal : \"{literal}\"")), "{body}");
    }
    assert!(body.contains(". count (bytes"), "{body}");
    assert!(!body.contains("count_spans"), "{body}");
}

#[test]
fn every_early_route_reports_its_actual_count_family() {
    let numeric = r"(?:0[xX][0-9A-Za-z_]+|0[bB][0-9A-Za-z_]+|0[oO][0-9A-Za-z_]+|[0-9]+(?:\.[0-9]+)?(?::[0-9]+(?:\.[0-9]+)?)+|[0-9]+(?:\.[0-9]+)?(?:/[0-9]+(?:\.[0-9]+)?)+|(?:[0-9]+(?:\.[0-9]+)?|\.[0-9]+)[eE][+-]?[0-9]+)";
    let captured = r"\b(go (test|build|vet|run|mod|get|install|generate|work|clean)|brew (install|upgrade|uninstall|reinstall|tap)|golangci-lint|gofmt|pytest|python3? -m|uv (run|pip)|pip install|ruff|mypy|npm|npx|pnpm|yarn|bun |cargo |make\b|cmake|ctest|ninja|meson|bazel|buck2|gh (pr|run|release|issue|workflow|api)|git [a-z-]+|docker|kubectl|helm|terraform|psql|mysql|latexmk|mvn|gradle|dotnet|swift (build|test)|bundle exec|rails|rake|rspec|phpunit|composer (install|update|require)|tox|nox|jest|vitest|playwright|cypress|deno|tsc|sbt|stack (build|test|run|exec)|cabal|ghc|dune|zig|nix|rustc|clang\+\+|clang|g\+\+|gcc|pdm run|poetry run|deja )";
    for (name, pattern, dialect, expected_backend, token) in [
        (
            "NumericEarlyPlan",
            numeric,
            Dialect::Go,
            PlanBackend::CountKernel(CountKernel::NumericToken),
            "count",
        ),
        (
            "CapturedEarlyPlan",
            captured,
            Dialect::Go,
            PlanBackend::CountKernel(CountKernel::CapturedLiteralSet),
            "count",
        ),
        (
            "UnicodeWordsEarlyPlan",
            r"\b(?:\w{3}\W){2}\w{3}\b",
            Dialect::Rust,
            PlanBackend::CountKernel(CountKernel::UnicodeWordRuns),
            "find_word_runs",
        ),
        (
            "UnicodePairsEarlyPlan",
            r"(?:\p{L}\p{N}){3}!",
            Dialect::Rust,
            PlanBackend::CountKernel(CountKernel::UnicodePairRuns),
            "find_letter_number_pairs",
        ),
        (
            "ShiftAndEarlyPlan",
            r"(?m)^[ab][cd][ef][gh][ij][kl][mn][op][qr][st][uv][wx][yz][AB][CD][EF]$",
            Dialect::Rust,
            PlanBackend::CountKernel(CountKernel::ShiftAnd),
            "shift_and_count",
        ),
    ] {
        let (tokens, facts) = reporting(name, pattern, dialect);
        assert_eq!(facts.plans.count.backend, expected_backend, "{tokens}");
        assert!(tokens.contains(token), "{tokens}");
    }
}

#[test]
fn lazy_suffix_count_reports_the_public_generic_loop_not_the_companion_kernel() {
    for dialect in [Dialect::Rust, Dialect::Pcre] {
        for bytes in [false, true] {
            let lazy = PlanBackend::CountKernel(CountKernel::LazySuffix);
            for (global, operation) in [
                (None, None),
                (Some(lazy), None),
                (None, Some(lazy)),
                (None, Some(PlanBackend::Span)),
                (Some(lazy), Some(PlanBackend::Span)),
            ] {
                let mut builder = RegexBuilder::new("LazySuffixPublicCount", r"(?s:.*?)needle")
                    .dialect(dialect)
                    .bytes(bytes)
                    .unicode(!bytes);
                if let Some(backend) = global {
                    builder = builder.force_backend(backend);
                }
                if let Some(backend) = operation {
                    builder = builder.force_operation_backend(RegexOperation::Count, backend);
                }
                let (generated, facts) = builder.build_reporting().expect("lazy suffix compiles");
                let tokens = generated.to_string();
                assert_eq!(facts.plans.count.backend, PlanBackend::Span);
                assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Span);
                let requested = operation.or(global);
                if requested == Some(lazy) {
                    assert!(facts.operations.count().backends.iter().any(|attempt| {
                attempt.backend == lazy && attempt.outcome == Err(BackendDecline::Other(
                    "no count family for this pattern lowers through this backend"
                ))
            }), "{global:?}/{operation:?}: {:?}", facts.operations.count().backends);
                } else {
                    assert!(
                        facts
                            .operations
                            .count()
                            .backends
                            .iter()
                            .all(|attempt| attempt.backend != lazy),
                        "operation-specific Span must override a global LazySuffix hint"
                    );
                }
                assert_eq!(facts.plans.count.candidate, CandidateSource::EveryPosition);
                assert_eq!(facts.plans.count.validator, ValidatorPlan::SpanThenCaptures);
                assert_eq!(
                    facts.plans.count.advance,
                    AdvancePlan::NonOverlappingForward
                );
                assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
                let haystack = if bytes { "[u8]" } else { "str" };
                assert!(tokens.contains(&format!("impl_regex ! (@ ltr LazySuffixPublicCount , __regexity_lazysuffixpubliccount , {haystack} , {})", !bytes)), "{tokens}");
                assert!(
            tokens.contains(
                "super :: __regexity_lazysuffixpubliccountlazysuffix :: run_from (bytes , from)"
            ),
            "{tokens}"
        );
                assert!(tokens.contains("let start = from"), "{tokens}");

                let binder = include_str!("../../../regexity/src/impl_regex.rs")
                    .split_once("(@ltr $ty:ty, $m:ident, $hay:ty, $utf8:expr, $names:expr) => {")
                    .expect("the exact implementation arm, not its forwarding overload")
                    .1
                    .split_once("(@ltr_count")
                    .expect("next named arm")
                    .0;
                assert!(
                    binder.contains("count_matches::<{ $m::NCAPS }, _>"),
                    "{binder}"
                );
                assert!(
                    binder.contains("$m::MIN_LEN,\n                $m::run_from,"),
                    "{binder}"
                );
                assert!(!binder.contains("$m::count("), "{binder}");
            }
        }
    }
}

#[test]
fn dfa_count_plan_and_lowering_agree() {
    let (tokens, facts) = reporting("DfaCountPlan", r".*?needle", Dialect::Rust);
    assert_eq!(facts.plans.count.backend, PlanBackend::Dfa, "{tokens}");
    assert_eq!(facts.plans.count.lowering, LoweringMode::SharedGenerated);
    let body = selected_count::body(tokens.parse().expect("generated tokens"), "DfaCountPlan");
    // A count needs only match ends, so the shared table's end-only walk
    // answers it without locating any match start.
    assert!(body.contains("run_end_from (bytes , from)"), "{body}");
    assert!(!body.contains("find_start"), "{body}");
    assert!(
        tokens.contains("f_find_end (bytes , from , TERMINATOR)"),
        "{tokens}"
    );
    assert!(tokens.contains("find_start (& r_tables ()"), "{tokens}");
    assert!(
        tokens.contains("DfaSpanOutcome :: Found (s , e)"),
        "{tokens}"
    );
    assert!(
        tokens.contains("DfaSpanOutcome :: NoMatch | :: regexity :: DfaSpanOutcome :: Quit"),
        "{tokens}"
    );
}

#[test]
fn descriptor_backed_field_plan_is_the_lowered_token_source() {
    let (tokens, facts) = reporting(
        "FixedFieldDescriptorPlan",
        r"prefix([A-Za-z]+)suffix",
        Dialect::Rust,
    );
    assert!(matches!(
        facts.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Deterministic | CountKernel::Record)
    ));
    assert_eq!(facts.plans.count.lowering, LoweringMode::RuntimeDescriptor);
    assert!(
        tokens.contains("count_fixed_field_sequence")
            || tokens.contains("count_fixed_single_fields"),
        "{tokens}"
    );
}

#[test]
fn anchored_end_reverse_and_line_plans_report_their_lowered_semantics() {
    let (anchored_tokens, anchored) = reporting("AnchoredKernelPlan", r"^[-+]+$", Dialect::Rust);
    assert_eq!(
        anchored.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Anchored),
        "{anchored_tokens}"
    );
    assert_eq!(anchored.plans.count.candidate, CandidateSource::Beginning);
    assert_eq!(anchored.plans.count.anchor, AnchorPlan::Beginning);
    assert_eq!(anchored.plans.count.advance, AdvancePlan::SingleResult);

    let (end_tokens, end) = reporting("EndKernelPlan", r" \((\d+)\)$", Dialect::Rust);
    assert!(
        matches!(
            end.plans.count.backend,
            PlanBackend::CountKernel(
                CountKernel::EndAnchored | CountKernel::Reverse | CountKernel::ReverseAutomaton
            )
        ),
        "{end_tokens}"
    );
    assert!(matches!(
        end.plans.count.advance,
        AdvancePlan::SingleResult | AdvancePlan::NonOverlappingReverse
    ));
    assert!(
        end_tokens.contains("count_end_wrapped_numeric") || end_tokens.contains("find_start"),
        "{end_tokens}"
    );

    let (reverse_tokens, reverse) = reporting(
        "ReverseKernelPlan",
        r"(?:^|\s)\$?\d+[.,]\d{2}-?\s*$",
        Dialect::Rust,
    );
    assert_eq!(
        reverse.plans.count.backend,
        PlanBackend::CountKernel(CountKernel::Reverse),
        "{reverse_tokens}"
    );
    assert_eq!(
        reverse.plans.count.advance,
        AdvancePlan::NonOverlappingReverse
    );
    assert!(
        reverse_tokens.contains("reverse_numeric_field_matches")
            || reverse_tokens.contains("find_start"),
        "{reverse_tokens}"
    );

    let (line_tokens, line) = reporting("LineKernelPlan", r"(?m)^>(?:[^\n]*)", Dialect::Go);
    assert_eq!(line.plans.count.candidate, CandidateSource::LineStarts);
    assert_eq!(line.plans.count.anchor, AnchorPlan::LineStart);
    assert!(
        line_tokens.contains("count_line_start_byte"),
        "{line_tokens}"
    );
}

#[test]
fn equivalent_ast_spellings_select_the_same_operation_plans() {
    let direct = RegexBuilder::new("DirectLiteralPlan", "a")
        .codegen_facts()
        .expect("direct literal compiles");
    let grouped = RegexBuilder::new("GroupedLiteralPlan", "(?:a)")
        .codegen_facts()
        .expect("grouped literal compiles");

    assert_eq!(direct.plans, grouped.plans);
}

#[test]
fn reverse_and_push_surfaces_have_explicit_plans() {
    let reverse = RegexBuilder::new("ReversePlan", "ab")
        .dialect(Dialect::DotNet)
        .right_to_left(true)
        .codegen_facts()
        .expect("right-to-left literal compiles");
    assert!(reverse.plans.find.requirements.reverse);
    assert_eq!(
        reverse.plans.find.advance,
        AdvancePlan::NonOverlappingReverse
    );

    let push = RegexBuilder::new("PushPlan", r"\d{2}")
        .push(true)
        .codegen_facts()
        .expect("bounded push pattern compiles");
    for plan in [
        push.plans.push_find,
        push.plans.push_replacement,
        push.plans.push_split,
    ] {
        assert_ne!(plan.backend, PlanBackend::NotGenerated);
        assert_eq!(plan.advance, AdvancePlan::PushAbsolute);
    }
    assert_eq!(push.plans.push_find.required, push.plans.find.required);
    assert_eq!(
        push.plans.push_replacement.required,
        push.plans.replacement.required
    );
    assert_eq!(push.plans.push_split.required, push.plans.split.required);
    assert_eq!(
        push.plans.anchored.required.candidate_advance,
        CandidateAdvance::Single
    );
    assert!(matches!(
        push.plans.anchored.required.content,
        regexity_macros_impl::RequiredContent::Supplied
    ));
}

#[test]
fn selected_candidate_reports_an_inspectable_calibrated_score() {
    // A selective single-literal plan exposes its calibrated density and verifier cost.
    let facts = RegexBuilder::new("ScoredLiteralPlan", "needle")
        .codegen_facts()
        .expect("literal pattern compiles");
    assert!(facts.score.total > 0);
    assert!(facts.score.candidate_density > 0);
    assert!(facts.score.verification_cost > 0);
}

#[test]
fn equivalent_spellings_receive_the_same_score() {
    // Score is a deterministic function of the normalized plan, not of source
    // spelling, so semantically equal patterns are scored identically.
    let direct = RegexBuilder::new("DirectScored", "a")
        .codegen_facts()
        .expect("direct literal compiles");
    let grouped = RegexBuilder::new("GroupedScored", "(?:a)")
        .codegen_facts()
        .expect("grouped literal compiles");
    assert_eq!(direct.score, grouped.score);
}

#[test]
fn reverse_selection_charges_a_direction_term_in_its_score() {
    // The reverse-end candidate for this pattern searches right-to-left, and the
    // cost model charges that direction — a component the score exposes.
    let reverse = RegexBuilder::new("ReverseScored", r"[a-z]+\z")
        .codegen_facts()
        .expect("reverse-end pattern compiles");
    assert_eq!(
        reverse.plans.find.required.direction,
        RequiredDirection::Reverse
    );
    let reverse_attempt = reverse
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Reverse)
        .expect("the selected reverse backend is reported");
    let score = reverse_attempt
        .outcome
        .expect("the selected reverse backend has a score");
    assert!(score.direction_penalty > 0);
}

#[test]
fn score_total_orders_a_selective_plan_below_a_broad_one() {
    // A rare multi-byte literal is a more selective candidate than a broad
    // leading class run, and the calibrated total must reflect that ordering.
    let selective = RegexBuilder::new("SelectiveScored", "zqx")
        .codegen_facts()
        .expect("rare literal compiles");
    let broad = RegexBuilder::new("BroadScored", "[a-z]+")
        .codegen_facts()
        .expect("broad class run compiles");
    assert!(selective.score.total < broad.score.total);
}

// These tests verify backend forcing and portfolio reports, not runtime answers.
// `regexity_fuzz_tests/tests/backend_forcing.rs` separately verifies that a forced
// backend was genuinely selected before comparing its output with the regex oracle.

#[test]
fn forcing_dfa_declines_a_backreference_before_emitting_a_capture_erased_table() {
    // A backreference necessarily names a capture, and the forced direct DFA
    // is capture-erased. That operation-level refusal is reached before a
    // table compilation could report the non-regular construct itself.
    let facts = RegexBuilder::new("ForcedDfaBackref", r"(a)\1")
        .dialect(Dialect::DotNet)
        .force_backend(PlanBackend::Dfa)
        .codegen_facts()
        .expect("the matcher still compiles through the unforced decision");
    assert_ne!(facts.backends.chosen, PlanBackend::Dfa);
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Dfa),
        Some(BackendDecline::CapturesUnsupported)
    );
}

#[test]
fn forcing_dfa_on_a_captured_pattern_declines_rather_than_misreporting_groups() {
    // A direct table walk publishes only the whole match; see
    // `crate::emit::regex::emit_forced_backend`'s `Dfa` arm. The unforced
    // decision may still wrap the table in its span-then-replay hybrid, so
    // the module's group count is what shows the direct walk was refused.
    let (tokens, facts) = RegexBuilder::new("ForcedDfaCaptured", "([a-z]{16,})xq")
        .force_backend(PlanBackend::Dfa)
        .build_reporting()
        .expect("the matcher still compiles through the unforced decision");
    let tokens = tokens.to_string();
    assert!(tokens.contains("NCAPS : usize = 2 ;"), "{tokens}");
    assert!(!tokens.contains("NCAPS : usize = 1 ;"), "{tokens}");
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Dfa),
        Some(BackendDecline::CapturesUnsupported)
    );
}

#[test]
fn forcing_nfa_on_a_backreference_declines_with_the_structural_reason() {
    // `\1` is not regular; the Pike-VM floor's own compiler declines it for
    // exactly the reason the DFA tier does.
    let facts = RegexBuilder::new("ForcedNfaBackref", r"(a)\1")
        .dialect(Dialect::DotNet)
        .force_backend(PlanBackend::Nfa)
        .codegen_facts()
        .expect("the matcher still compiles through the unforced (CPS) decision");
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Nfa),
        Some(BackendDecline::Backreference)
    );
}

#[test]
fn forcing_nfa_on_a_capture_free_regular_pattern_selects_the_pike_vm_floor() {
    let facts = RegexBuilder::new("ForcedNfaLinear", r"a[0-9]+b")
        .force_backend(PlanBackend::Nfa)
        .codegen_facts()
        .expect("regular capture-free pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.backends.decline_reason(PlanBackend::Nfa), None);
}

#[test]
fn forcing_nfa_on_a_captured_pattern_publishes_groups_from_the_tagged_program() {
    // Ambiguous captures require the bounded tagged Pike floor for captures, replacement,
    // and splitting when one-pass compilation declines.
    let (tokens, facts) = RegexBuilder::new("ForcedNfaCaptured", r"(a)([0-9]+)(b)")
        .force_backend(PlanBackend::Nfa)
        .build_reporting()
        .expect("regular captured pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.backends.decline_reason(PlanBackend::Nfa), None);
    assert_eq!(facts.plans.captures.captures, CapturePlan::Inline);
    let generated = tokens.to_string();
    assert!(contains_tagged_pike(&generated), "{generated}");
}

#[test]
fn forcing_nfa_on_an_ambiguous_captured_pattern_still_selects_the_floor() {
    // The case one-pass cannot cover: `(a|ab)` leaves two live alternatives
    // on the same byte, so `dfa::onepass` declines with an ambiguity witness
    // and the tagged Pike walk is the only bounded machine left that can
    // publish this pattern's groups.
    let onepass = RegexBuilder::new("AmbiguousOnePass", r"(a|ab)(c|bc)")
        .force_backend(PlanBackend::OnePass)
        .codegen_facts()
        .expect("the matcher still compiles through the unforced decision");
    assert_ne!(onepass.backends.chosen, PlanBackend::OnePass);
    assert!(matches!(
        onepass.backends.decline_reason(PlanBackend::OnePass),
        Some(BackendDecline::Ambiguous { .. })
    ));
    let facts = RegexBuilder::new("AmbiguousTaggedPike", r"(a|ab)(c|bc)")
        .force_backend(PlanBackend::Nfa)
        .codegen_facts()
        .expect("ambiguous captured pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.plans.captures.captures, CapturePlan::Inline);
}

#[test]
fn an_anchored_one_pass_program_competes_without_forcing() {
    let (tokens, facts) = RegexBuilder::new("SelectedOnePass", r"\A(a+)(b)")
        .build_reporting()
        .expect("one-pass eligible pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    assert_eq!(facts.plans.captures.captures, CapturePlan::Inline);
    assert_eq!(facts.backends.decline_reason(PlanBackend::OnePass), None);
    let generated = tokens.to_string();
    assert!(
        generated.contains("one-pass program has no such state"),
        "{generated}"
    );
}

#[test]
fn capture_free_one_pass_competes_with_the_pike_floor() {
    let (tokens, facts) = RegexBuilder::new("CaptureFreeOnePass", r"\Aab?c")
        .build_reporting()
        .expect("capture-free one-pass pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{tokens}");
    let nfa = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Nfa)
        .expect("the capture-free one-pass candidate compares the Pike floor");
    assert!(nfa.outcome.is_ok(), "{nfa:?}");
}

#[test]
#[expect(
    clippy::panic,
    reason = "a missing or invalid test witness must fail explicitly"
)]
fn eager_dfa_competes_with_capture_free_one_pass() {
    let facts = RegexBuilder::new("DfaOnePassCompetition", r"\A[a-z]{16,}XQ")
        .codegen_facts()
        .expect("deterministic DFA/one-pass pattern compiles");
    assert!(
        matches!(
            facts.backends.chosen,
            PlanBackend::Dfa | PlanBackend::OnePass
        ),
        "{:?}",
        facts.backends
    );
    for backend in [PlanBackend::Dfa, PlanBackend::OnePass, PlanBackend::Nfa] {
        let attempt = facts
            .backends
            .iter()
            .find(|attempt| attempt.backend == backend)
            .unwrap_or_else(|| panic!("{backend:?} was not compared"));
        assert!(
            attempt.outcome.is_ok() || attempt.outcome == Err(BackendDecline::NotCompetitive),
            "{backend:?}: {attempt:?}"
        );
    }
}

#[test]
fn one_pass_uses_the_selected_candidate_start_stream() {
    let (tokens, facts) = RegexBuilder::new("CandidateStartedOnePass", r"(needle)(x[0-9])")
        .build_reporting()
        .expect("candidate-started one-pass pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass, "{tokens}");
    assert_ne!(facts.plans.find.candidate, CandidateSource::EveryPosition);
    assert_ne!(
        facts.plans.find.required.content,
        RequiredContent::Automaton
    );
    assert!(
        tokens.to_string().contains("next_candidate"),
        "the selected prefilter was not integrated into the one-pass driver"
    );
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::OnePass)
        .expect("chosen one-pass attempt");
    assert!(chosen.complexity.per_byte_worst_case_is_proven());
}

#[test]
fn one_pass_accepts_a_sound_reverse_candidate_start_stream() {
    let (tokens, facts) =
        RegexBuilder::new("ReverseCandidateStartedOnePass", r"(a?)(bneedle)([0-9])")
            .build_reporting()
            .expect("reverse-candidate one-pass pattern compiles");
    assert_eq!(
        facts.backends.chosen,
        PlanBackend::OnePass,
        "{:?}\n{tokens}",
        facts.backends
    );
    assert_eq!(
        facts.plans.find.candidate,
        CandidateSource::ReverseRequiredAtom
    );
    assert_eq!(
        facts.plans.find.required.direction,
        RequiredDirection::Reverse
    );
    assert_eq!(facts.plans.find.validator, ValidatorPlan::Bidirectional);
    assert!(tokens.to_string().contains("next_candidate"));
}

#[test]
fn one_pass_small_and_wide_forms_emit_native_control_flow() {
    for (name, pattern) in [
        ("DirectOnePassBoundary", r"\A(a)(b)(c)(d)(e)(f)(g)(h)"),
        (
            "CompactOnePassBoundary",
            r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)",
        ),
    ] {
        let (tokens, facts) = RegexBuilder::new(name, pattern)
            .force_backend(PlanBackend::OnePass)
            .build_reporting()
            .expect("one-pass attribution pattern compiles");
        assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
        let generated = tokens.to_string();
        assert!(
            generated.contains("one-pass program has no such state"),
            "{pattern}"
        );
        assert!(!generated.contains("OnePassTables"), "{pattern}");
    }
}

/// T1: forcing pins every reported surface, not only `backends.chosen`.
///
/// A forced backend replaces the whole lowering, so `plans` and `operations`
/// have to describe *that* backend for every operation it answers. Reporting
/// the unforced decision's plans beside forced tokens is exactly the drift
/// `CodegenFacts` exists to prevent -- and it is invisible to a test that
/// asserts only which backend was chosen.
fn assert_forced_surfaces_agree(facts: &CodegenFacts, backend: PlanBackend) {
    assert_eq!(facts.backends.chosen, backend);
    for operation in RegexOperation::ALL {
        let record = facts.operations.get(operation);
        if record.plan.backend == PlanBackend::NotGenerated {
            continue; // The operation is not generated for this matcher at all.
        }

        assert_eq!(
            record.plan,
            facts.plans.get(operation),
            "{operation:?}'s portfolio plan and reported plan disagree"
        );
        assert_eq!(
            record.backends.chosen, record.plan.backend,
            "{operation:?} reported a portfolio its own plan does not name"
        );
        if operation == RegexOperation::Count {
            // Independent Count selection may legitimately differ from the forced primary backend.
            continue;
        }
        assert_eq!(
            record.plan.backend, backend,
            "{operation:?} reported a plan the forced lowering never emitted"
        );
    }
}

#[test]
fn forced_core_backends_cover_every_generated_operation_entry() {
    // Push generation deliberately excludes the automaton programs: the
    // fixed window invokes the ordinary matcher primitives and does not carry
    // a second backend's mutable state across blocks. Force the one eligible
    // whole-matcher backend and require all three push entries to remain
    // generated; the non-push forced matrix below covers the automaton tiers.
    let facts = RegexBuilder::new("ForcedPushOperationMatrix", r"\Aab")
        .push(true)
        .force_backend(PlanBackend::Cps)
        .codegen_facts()
        .expect("forced push operation matrix pattern compiles");
    assert_forced_surfaces_agree(&facts, PlanBackend::Cps);
    for operation in RegexOperation::ALL {
        assert_ne!(
            facts.operations.get(operation).selection,
            OperationSelectionKind::NotGenerated,
            "{operation:?} was omitted from the forced push matrix",
        );
    }
}

#[test]
fn forcing_the_pike_vm_floor_reports_it_for_every_operation_it_answers() {
    let facts = RegexBuilder::new("ForcedNfaSurfaces", r"a[0-9]+b")
        .force_backend(PlanBackend::Nfa)
        .codegen_facts()
        .expect("regular capture-free pattern compiles");
    assert_forced_surfaces_agree(&facts, PlanBackend::Nfa);
    assert_eq!(facts.plans.find.candidate, CandidateSource::EveryPosition);
    assert_eq!(facts.plans.is_match.advance, AdvancePlan::SingleResult);
    assert_eq!(
        facts.plans.anchored.candidate,
        CandidateSource::SuppliedPosition
    );
}

#[test]
fn forced_native_benchmark_fixtures_select_and_report_the_native_backend() {
    for (name, pattern, backend) in [
        ("NativeNfaFixture", r"(a|bc)+z", PlanBackend::Nfa),
        (
            "NativeOnePassFixture",
            r"([a-z]+):([0-9]+)$",
            PlanBackend::OnePass,
        ),
        (
            "NativeReverseFixture",
            r"([a-z]+)END\z",
            PlanBackend::Reverse,
        ),
    ] {
        let builder = || RegexBuilder::new(name, pattern).force_backend(backend);
        let (_, reporting) = builder()
            .build_reporting()
            .expect("native fixture compiles");
        let facts_only = builder()
            .codegen_facts()
            .expect("native facts fixture compiles");
        assert_eq!(
            reporting.backends.chosen,
            backend,
            "{pattern}: native backend fell back: {:?}",
            reporting.backends.decline_reason(backend),
        );
        assert_eq!(reporting.plans.find.backend, backend, "{pattern}");
        assert_eq!(reporting.plans.captures.backend, backend, "{pattern}");
        assert_eq!(
            reporting
                .operations
                .get(RegexOperation::Find)
                .backends
                .chosen,
            backend,
            "{pattern}",
        );
        assert_eq!(facts_only, reporting, "{pattern}");
    }
}

#[test]
fn forcing_the_one_pass_floor_reports_it_for_every_operation_it_answers() {
    let facts = RegexBuilder::new("ForcedOnePassSurfaces", r"\A(a)(b)")
        .force_backend(PlanBackend::OnePass)
        .codegen_facts()
        .expect("one-pass eligible pattern compiles");
    assert_forced_surfaces_agree(&facts, PlanBackend::OnePass);
    // Anchored by its own `\A`, so the driver attempts one position and the
    // bound carries no restart factor.
    assert_eq!(facts.plans.find.anchor, AnchorPlan::Beginning);
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::OnePass)
        .expect("the chosen backend is always recorded");
    assert_eq!(chosen.complexity, ComplexityBound::LinearBytes);
}

#[test]
fn forcing_the_bounded_lazy_dfa_reports_it_for_every_operation_it_answers() {
    let facts = RegexBuilder::new("ForcedLazyDfaSurfaces", r"a[0-9]+b")
        .force_backend(PlanBackend::LazyDfa)
        .codegen_facts()
        .expect("regular capture-free pattern compiles");
    assert_forced_surfaces_agree(&facts, PlanBackend::LazyDfa);
}

/// An unanchored one-pass program is retried at every position, which is
/// `candidates x validation distance` work -- quadratic unless one factor is
/// statically bounded, and never the per-byte guarantee a bare restart factor
/// would suggest (P10/P12).
#[test]
fn an_unanchored_one_pass_restart_declares_its_two_factors() {
    let facts = RegexBuilder::new("ForcedOnePassRestart", "a*b")
        .force_backend(PlanBackend::OnePass)
        .codegen_facts()
        .expect("one-pass eligible pattern compiles");
    // `a*b` is `crate::dfa::onepass`'s own worked example of the property, so
    // this is a genuine forced selection rather than a fallback.
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::OnePass)
        .expect("the chosen backend is always recorded");
    assert_eq!(
        chosen.complexity,
        ComplexityBound::LinearWithRestart {
            max_validation_bytes: None,
            max_candidates: None,
        }
    );
    assert!(!chosen.complexity.per_byte_worst_case_is_proven());
    assert!(chosen.complexity.worst_case_is_proven());
    assert_eq!(chosen.complexity.proven_degree(), Some(2));
    // And a bounded-width pattern through the same route does prove a
    // per-byte ceiling: the two factors are modelled, not assumed.
    let bounded = RegexBuilder::new("ForcedOnePassBounded", "ab?c")
        .force_backend(PlanBackend::OnePass)
        .codegen_facts()
        .expect("one-pass eligible pattern compiles");
    if bounded.backends.chosen == PlanBackend::OnePass {
        let attempt = bounded
            .backends
            .iter()
            .find(|attempt| attempt.backend == PlanBackend::OnePass)
            .expect("the chosen backend is always recorded");
        assert!(attempt.complexity.per_byte_worst_case_is_proven());
        assert_eq!(attempt.complexity.proven_degree(), Some(1));
    }
}

#[test]
fn an_unforced_dfa_selection_reports_the_pike_vm_floor_as_an_alternative() {
    // Every selection, forced or not, names the backends it competed with:
    // the DFA tier's own win reports the floor it structurally shares a
    // language with (`primary_backend_portfolio`).
    let facts = RegexBuilder::new("UnforcedDfaPortfolio", "[a-z]{16,}xq")
        .codegen_facts()
        .expect("wide-alternation-shaped class run compiles");
    if facts.backends.chosen == PlanBackend::Dfa {
        assert!(facts.backends.iter().any(|a| a.backend == PlanBackend::Nfa));
    }
}

/// P7: a selected family reports the plan it was selected as, so
/// `CodegenFacts::plans` and the emitted tokens are one description rather
/// than two.
///
/// The eager table is the case that had them disagree: it walks a
/// determinized automaton, and reported the forward candidate source the
/// families that *scan* one are priced from -- describing a matcher the route
/// never emitted. A forced table always reported its own plan, so the same
/// tokens described themselves differently depending on how they were
/// reached.
#[test]
fn the_eager_table_reports_the_plan_it_was_selected_as() {
    // A lazy wildcard prefix has no useful leading candidate. Its eager DFA
    // reads each byte once, so the report must describe the table it emits.
    let unforced = RegexBuilder::new("EagerTablePlan", r".*?needle")
        .codegen_facts()
        .expect("lazy-any prefixed literal compiles");
    assert_eq!(unforced.backends.chosen, PlanBackend::Dfa);
    assert_eq!(unforced.plans.find.backend, PlanBackend::Dfa);
    assert_eq!(unforced.plans.find.candidate, CandidateSource::Automaton);
    assert_eq!(unforced.plans.is_match.backend, PlanBackend::Dfa);

    let forced = RegexBuilder::new("ForcedTablePlan", r".*?needle")
        .force_backend(PlanBackend::Dfa)
        .codegen_facts()
        .expect("lazy-any prefixed literal compiles");
    assert_eq!(forced.backends.chosen, PlanBackend::Dfa);
    assert_eq!(unforced.plans.find, forced.plans.find);
    assert_eq!(unforced.plans.is_match, forced.plans.is_match);
    assert_eq!(unforced.plans.captures, forced.plans.captures);
}

/// P7: every route reports the complete comparison, not a single-candidate
/// placeholder.
///
/// A specialized family answering `find` used to report exactly one attempt
/// -- itself -- so a caller could not tell a backend that was never offered a
/// chance from one that was offered and declined. Every alternative backend
/// is named now, each at most once, whichever family answered.
#[test]
fn every_selection_reports_each_alternative_backend_exactly_once() {
    for (name, pattern) in [
        ("PortfolioLiteral", "needle"),
        ("PortfolioClassRun", r"a[0-9]+b"),
        ("PortfolioAlternation", r"(?:alpha|beta|gamma)[0-9]"),
        ("PortfolioCaptured", r"(?<key>\w+)=(?<value>[^;]+);"),
    ] {
        let facts = RegexBuilder::new(name, pattern)
            .codegen_facts()
            .expect("pattern compiles");
        assert!(!facts.backends.truncated, "{name}: the record overflowed");
        let mut seen: Vec<PlanBackend> = Vec::new();
        for attempt in facts.backends.iter() {
            assert!(
                !seen.contains(&attempt.backend),
                "{name}: {:?} was recorded twice",
                attempt.backend
            );
            seen.push(attempt.backend);
        }
        for backend in [
            PlanBackend::Dfa,
            PlanBackend::Nfa,
            PlanBackend::OnePass,
            PlanBackend::Reverse,
            PlanBackend::LazyDfa,
        ] {
            assert!(
                seen.contains(&backend) || facts.backends.chosen == backend,
                "{name}: {backend:?} was neither attempted nor chosen"
            );
        }
    }
}

/// P7: a family that lost the primary comparison is reported as having lost,
/// rather than being invisible because a later branch never ran.
#[test]
fn a_primary_family_that_lost_the_comparison_is_reported() {
    // The reverse walk wins this one -- see
    // `an_end_anchored_pattern_with_no_forward_candidate_selects_the_reverse_backend`
    // in the emitter's own tests -- so the general continuation-passing
    // lowering it outranked has to appear as a decline.
    let facts = RegexBuilder::new("ReverseOverGeneral", r"([a-z]*)\z")
        .dialect(Dialect::Rust)
        .codegen_facts()
        .expect("end-anchored captured pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Cps),
        Some(BackendDecline::NotCompetitive),
        "the general lowering the reverse walk beat was not reported"
    );
}

// Forced eager-table declines distinguish language refusal, construction refusal,
// and cost gating rather than reporting all failures as not competitive.

#[test]
fn a_language_refusal_is_not_reported_as_a_cost_refusal() {
    // `\1` is not regular. Nothing about a cost comparison is involved, and
    // an unforced build says so without being asked.
    let facts = RegexBuilder::new("TableBackref", r"(a)\1")
        .dialect(Dialect::DotNet)
        .codegen_facts()
        .expect("backreference pattern compiles through the CPS matcher");
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Dfa),
        Some(BackendDecline::Backreference)
    );
}

#[test]
fn forcing_the_table_on_a_lookaround_names_the_construct() {
    // Capture-free, so `emit_forced_backend`'s capture refusal does not
    // answer first: what is left is the language refusal itself, which used
    // to arrive here as `NotCompetitive`.
    let facts = RegexBuilder::new("ForcedTableLookaround", r"a(?=b)")
        .dialect(Dialect::DotNet)
        .force_backend(PlanBackend::Dfa)
        .codegen_facts()
        .expect("the matcher still compiles through the unforced decision");
    assert_ne!(facts.backends.chosen, PlanBackend::Dfa);
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Dfa),
        Some(BackendDecline::Lookaround)
    );
}

#[test]
fn a_cost_refusal_is_still_reported_as_one() {
    // The other half of the distinction: a plain literal is a pattern the
    // table expresses perfectly well and a SIMD substring scan answers more
    // cheaply, which is exactly -- and only -- what `NotCompetitive` means.
    let facts = RegexBuilder::new("TableOutpriced", "needle")
        .codegen_facts()
        .expect("literal pattern compiles");
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Dfa),
        Some(BackendDecline::NotCompetitive)
    );
}

#[test]
fn heuristics_disabled_declines_the_table_as_a_mode_refusal() {
    // Not the pattern's fault and not a price: `heuristics(false)` promises
    // every position is attempted in order, and no table walk keeps that
    // promise.
    let facts = RegexBuilder::new("TableHeuristicsOff", r"a[0-9]+b")
        .heuristics(false)
        .codegen_facts()
        .expect("pattern compiles");
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Dfa),
        Some(BackendDecline::HeuristicsDisabled)
    );
}

// Reverse eligibility is independent of eager determinization and capture publication.

#[test]
fn forcing_reverse_on_an_end_anchored_pattern_selects_the_backward_walk() {
    let (tokens, facts) = RegexBuilder::new("ForcedReverseEnd", r"[a-z]+xyz\z")
        .force_backend(PlanBackend::Reverse)
        .build_reporting()
        .expect("end-anchored pattern compiles");
    assert_forced_surfaces_agree(&facts, PlanBackend::Reverse);
    assert_eq!(facts.plans.find.anchor, AnchorPlan::End);
    assert_eq!(
        facts.plans.find.candidate,
        CandidateSource::ReverseRequiredAtom
    );
    let generated = tokens.to_string();
    assert!(generated.contains("find_start"), "{generated}");
}

#[test]
fn forcing_reverse_on_a_captured_pattern_runs_a_forward_confirmation() {
    // Reversal establishes the span; which capture history produced it is a
    // priority-ordered question the mirrored walk cannot answer, so a forward
    // machine runs inside the span it found.
    let (tokens, facts) = RegexBuilder::new("ForcedReverseCaptured", r"([a-z]+)-([0-9]+)\z")
        .force_backend(PlanBackend::Reverse)
        .build_reporting()
        .expect("end-anchored captured pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    assert_eq!(facts.plans.captures.captures, CapturePlan::Inline);
    assert_eq!(
        facts.plans.captures.validator,
        ValidatorPlan::SpanThenCaptures
    );
    let generated = tokens.to_string();
    assert!(
        (generated.contains("confirm :: find") && generated.contains("match state"))
            || contains_tagged_pike(&generated),
        "{generated}"
    );
}

#[test]
fn forcing_reverse_on_an_ambiguous_captured_pattern_confirms_with_the_tagged_pike_walk() {
    let (tokens, facts) = RegexBuilder::new("ForcedReverseAmbiguous", r"(a|ab)(b*)\z")
        .force_backend(PlanBackend::Reverse)
        .build_reporting()
        .expect("ambiguous end-anchored captured pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    let generated = tokens.to_string();
    assert!(contains_tagged_pike(&generated), "{generated}");
}

#[test]
fn a_reverse_candidate_survives_an_eager_determinization_it_never_needed() {
    // The forward cost gate declines this table. The independently mirrored reverse
    // program must remain eligible, with a bound based on its own state count.
    let facts = RegexBuilder::new("ReverseWithoutTable", r"(?:abc|abd|abe)+\z")
        .force_backend(PlanBackend::Reverse)
        .codegen_facts()
        .expect("end-anchored alternation compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Reverse);
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Reverse)
        .expect("the chosen backend is always recorded");
    assert!(
        chosen.complexity.per_byte_worst_case_is_proven(),
        "{:?}",
        chosen.complexity
    );
    assert_eq!(chosen.complexity.proven_degree(), Some(1));
}

#[test]
fn a_pattern_with_no_end_anchor_reports_no_reverse_attempt_rather_than_a_decline() {
    let facts = RegexBuilder::new("ReverseNotApplicable", r"a[0-9]+b")
        .codegen_facts()
        .expect("unanchored pattern compiles");
    assert_ne!(facts.backends.chosen, PlanBackend::Reverse);
}

// A failed optimization must retain a bounded safety floor for a regular AST.

#[test]
fn an_unbounded_cps_shape_is_floored_onto_the_bounded_pike_walk() {
    // `\A(?:(a.)|(.a))+b\z` is `CpsWorkBound`'s own worked example of a shape
    // with no polynomial ceiling: a fixed-width body whose two branches both
    // match `aa`, so every iteration doubles the paths a backtracker tries.
    // No specialized recognizer claims it, so without the floor it would be
    // lowered to exactly that backtracker.
    let (tokens, facts) = RegexBuilder::new("UnboundedFloored", r"\A(?:(a.)|(.a))+b\z")
        .build_reporting()
        .expect("regular pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Cps),
        Some(BackendDecline::UnboundedWorstCase)
    );
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Nfa)
        .expect("the chosen backend is always recorded");
    assert!(chosen.complexity.per_byte_worst_case_is_proven());
    // Every scanning operation's safety floor admits the bound that replaced
    // it, which is the property the reroute exists to restore.
    for operation in RegexOperation::ALL {
        let record = facts.operations.get(operation);
        if record.plan.backend == PlanBackend::Nfa {
            assert!(
                record.floor.admits(chosen.complexity),
                "{operation:?} kept a plan above its own floor"
            );
        }
    }
    let generated = tokens.to_string();
    assert!(contains_tagged_pike(&generated), "{generated}");
}

#[test]
fn a_non_regular_unbounded_shape_publishes_its_runtime_ceiling() {
    let facts = RegexBuilder::new("UnboundedNonRegular", r"(?:(?=([ab]*[bc]?){2}))*q")
        .dialect(Dialect::DotNet)
        .codegen_facts()
        .expect("the hard runtime budget bounds this non-regular search");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the selected CPS attempt is published");
    assert_eq!(
        chosen.complexity,
        ComplexityBound::BudgetedSteps {
            max_steps: 1_000_000
        }
    );
}

#[test]
fn forcing_cps_cannot_bypass_the_unbounded_work_floor() {
    let facts = RegexBuilder::new("FloorRespectsForcing", r"\A(?:(a.)|(.a))+b\z")
        .force_backend(PlanBackend::Cps)
        .codegen_facts()
        .expect("regular pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::Cps),
        Some(BackendDecline::UnboundedWorstCase)
    );
}

#[test]
fn a_polynomial_cps_shape_without_a_proven_admission_uses_the_floor() {
    // A polynomial classification alone is not enough to bypass the floor:
    // the matcher also needs a bounded width, a placed memo point, or an
    // admitted size band. Otherwise its degree is still above the public
    // operation's per-byte complexity floor. The floor may itself be the
    // linear table that the cost gate first compared against CPS.
    let facts = RegexBuilder::new("BoundedKeepsPlan", r"a[0-9]+b")
        .codegen_facts()
        .expect("regular pattern compiles");
    assert!(
        matches!(facts.backends.chosen, PlanBackend::Nfa | PlanBackend::Dfa),
        "{:?}",
        facts.backends.chosen
    );
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == facts.backends.chosen)
        .expect("the chosen backend is always recorded");
    assert!(
        chosen.complexity.per_byte_worst_case_is_proven()
            || matches!(chosen.complexity, ComplexityBound::LinearWithRestart { .. }),
        "{:?}",
        chosen.complexity
    );
    assert_ne!(facts.plans.find.backend, PlanBackend::Cps);
}

#[test]
fn a_table_that_quits_on_non_ascii_cannot_replace_the_floor() {
    // Unicode `\B` makes the eager table quit on non-ASCII bytes. Its hybrid
    // then answers those haystacks and every capture search with the
    // unanchored degree-two backtracker, so it must not displace the floor.
    let facts = RegexBuilder::new("QuittingTableKeepsFloor", r"(\B[a-z]+)\z")
        .codegen_facts()
        .expect("regular pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Nfa);
    assert_eq!(facts.plans.captures.backend, PlanBackend::Nfa);
}

// F2: the bounded lazy DFA backend's own forcing route, mirroring the Nfa
// checks above one for one -- same structural eligibility rule (regular,
// capture-free, not right-to-left, not a push matcher), same reason a
// captured pattern must decline rather than misreport its group count.

#[test]
fn forcing_lazydfa_on_a_backreference_declines_before_erasing_its_capture() {
    let facts = RegexBuilder::new("ForcedLazyDfaBackref", r"(a)\1")
        .dialect(Dialect::DotNet)
        .force_backend(PlanBackend::LazyDfa)
        .codegen_facts()
        .expect("the matcher still compiles through the unforced (CPS) decision");
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::LazyDfa),
        Some(BackendDecline::CapturesUnsupported)
    );
}

#[test]
fn forcing_lazydfa_on_a_capture_free_regular_pattern_selects_the_bounded_lazy_dfa() {
    let facts = RegexBuilder::new("ForcedLazyDfaLinear", r"a[0-9]+b")
        .force_backend(PlanBackend::LazyDfa)
        .codegen_facts()
        .expect("regular capture-free pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::LazyDfa);
    assert_eq!(facts.backends.decline_reason(PlanBackend::LazyDfa), None);
}

#[test]
fn forcing_lazydfa_on_a_captured_pattern_declines_rather_than_misreporting_groups() {
    let facts = RegexBuilder::new("ForcedLazyDfaCaptured", r"(a)([0-9]+)(b)")
        .force_backend(PlanBackend::LazyDfa)
        .codegen_facts()
        .expect("the matcher still compiles through the unforced decision");
    assert_ne!(facts.backends.chosen, PlanBackend::LazyDfa);
    assert_eq!(
        facts.backends.decline_reason(PlanBackend::LazyDfa),
        Some(BackendDecline::CapturesUnsupported)
    );
}

#[test]
fn forced_lazydfa_tokens_bind_native_expansion_to_the_cache() {
    let (tokens, _facts) = RegexBuilder::new("ForcedLazyDfaTokens", r"a[0-9]+b")
        .force_backend(PlanBackend::LazyDfa)
        .build_reporting()
        .expect("regular capture-free pattern compiles");
    let generated = tokens.to_string();
    assert!(generated.contains("native_lazy_find_span"), "{generated}");
    assert!(
        generated.contains("NativeLazyProgram for Program"),
        "{generated}"
    );
    assert!(!generated.contains("LazyDirTables"), "{generated}");
}

// Forced CPS reports a complexity bound derived from the pattern's ambiguity.

#[test]
fn forced_cps_on_an_unambiguous_pattern_reports_the_quadratic_baseline() {
    let facts = RegexBuilder::new("ForcedCpsBaseline", r"a[0-9]+b")
        .force_backend(PlanBackend::Cps)
        .codegen_facts()
        .expect("regular pattern compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    let cps = facts
        .backends
        .iter()
        .find(|a| a.backend == PlanBackend::Cps)
        .expect("the chosen backend is always recorded");
    assert_eq!(
        cps.complexity,
        ComplexityBound::PolynomialBytes { degree: 2 }
    );
}

#[test]
fn forcing_cps_keeps_the_non_regular_runtime_ceiling() {
    let facts = RegexBuilder::new("ForcedCpsUnbounded", r"(?:(?=([ab]*[bc]?){2}))*q")
        .dialect(Dialect::DotNet)
        .force_backend(PlanBackend::Cps)
        .codegen_facts()
        .expect("forced non-regular CPS remains bounded by its runtime ceiling");
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the selected CPS attempt is published");
    assert_eq!(
        chosen.complexity,
        ComplexityBound::BudgetedSteps {
            max_steps: 1_000_000
        }
    );
}

#[test]
fn accepted_non_regular_cps_publishes_a_polynomial_work_bound() {
    let facts = RegexBuilder::new("PolynomialBackref", r"^[ab]*[ac]*[ad]*[ae]*[af]*(a|b)\1$")
        .dialect(Dialect::Pcre)
        .codegen_facts()
        .expect("bounded non-regular CPS compiles");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps);
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == PlanBackend::Cps)
        .expect("the selected CPS attempt is published");
    assert!(matches!(
        chosen.complexity,
        ComplexityBound::PolynomialBytes { .. } | ComplexityBound::LinearBytes
    ));
    assert!(chosen.complexity.worst_case_is_proven());
}

// Each public operation owns its portfolio, information need, and capture layout.
// These tests verify selection independence rather than runtime answers.

#[test]
fn every_public_operation_reports_its_own_selection_record() {
    let facts = RegexBuilder::new("OperationPortfolios", r"(\w+)=(\d+)")
        .codegen_facts()
        .expect("captured pattern compiles");
    for operation in RegexOperation::ALL {
        let record = facts.operations.get(operation);
        assert_eq!(record.operation, operation);
        assert_eq!(record.plan, facts.plans.get(operation));
        assert_eq!(record.information, operation.information());
        assert_eq!(record.floor, operation.complexity_floor());
        assert!(
            record.backends.iter().count() >= 1,
            "{operation:?} reported no attempt at all"
        );
        assert_eq!(
            record.backends.chosen, record.plan.backend,
            "{operation:?} reported a portfolio winner that differs from its emitted plan"
        );
    }
}

#[test]
fn every_operation_reports_real_multiplicity_or_a_typed_single_eligibility_reason() {
    let general = RegexBuilder::new("GeneralOperationInventory", r"(?<key>\w+)\s*=\s*(?<v>.+)")
        .codegen_facts()
        .expect("general pattern compiles");
    for operation in RegexOperation::ALL {
        let record = general.operations.get(operation);
        match record.selection {
            OperationSelectionKind::NotGenerated => {
                assert!(matches!(
                    operation,
                    RegexOperation::PushFind
                        | RegexOperation::PushReplacement
                        | RegexOperation::PushSplit
                ));
                assert_eq!(record.plan.backend, PlanBackend::NotGenerated);
            }
            OperationSelectionKind::IndependentCandidates { eligible } => {
                assert!(eligible > 1, "{operation:?} claimed a fake comparison");
            }
            OperationSelectionKind::SingleEligible { reason } => match operation {
                RegexOperation::Anchored => {
                    assert_eq!(reason, SingleEligibility::SuppliedPositionEntryOnly);
                }
                RegexOperation::Count => {
                    assert_eq!(reason, SingleEligibility::CountFamilyOnly);
                }
                _ => {
                    assert_eq!(reason, SingleEligibility::SelectedPrimaryFamilyOnly);
                }
            },
            OperationSelectionKind::Delegated {
                operation: delegated,
            } => {
                let expected = match operation {
                    RegexOperation::PushFind => RegexOperation::Find,
                    RegexOperation::PushReplacement => RegexOperation::Replacement,
                    RegexOperation::PushSplit => RegexOperation::Split,
                    _ => unreachable!("only push operations delegate"),
                };
                assert_eq!(delegated, expected);
            }
            other => unreachable!("unexpected OperationSelectionKind variant: {other:?}"),
        }
        if matches!(
            record.selection,
            OperationSelectionKind::SingleEligible { .. }
        ) {
            for attempt in record.backends.iter().filter(|attempt| {
                attempt.backend != record.backends.chosen && attempt.outcome.is_err()
            }) {
                assert!(
                    matches!(
                        attempt.outcome,
                        Err(BackendDecline::OperationLoweringUnavailable
                            | BackendDecline::CapturesUnsupported
                            | BackendDecline::Backreference
                            | BackendDecline::Lookaround
                            | BackendDecline::Atomic
                            | BackendDecline::Conditional
                            | BackendDecline::PreviousMatchAnchor
                            | BackendDecline::MatchStartReset
                            | BackendDecline::SubroutineCall
                            | BackendDecline::LineAnchor
                            | BackendDecline::TooManyStates
                            | BackendDecline::TableTooBig
                            | BackendDecline::UnicodeWordBoundary
                            | BackendDecline::RightToLeftUnsupported
                            | BackendDecline::HeuristicsDisabled
                            | BackendDecline::NotCompetitive
                            | BackendDecline::UnboundedWorstCase
                            | BackendDecline::Ambiguous { .. }
                            | BackendDecline::Other(_))
                    ),
                    "{operation:?} has an unstructured decline: {attempt:?}"
                );
            }
        }
    }
}

#[test]
fn operation_scores_price_search_termination_capture_output_and_stream_state() {
    let facts = RegexBuilder::new("OperationPricing", r"\A(a)(b)(c)(d)")
        .push(true)
        .codegen_facts()
        .expect("bounded push pattern compiles");
    let is_match = facts.operations.is_match();
    let find = facts.operations.find();
    let captures = facts.operations.captures();
    let replacement = facts.operations.replacement();
    let push_find = facts.operations.push_find();
    let push_replacement = facts.operations.push_replacement();
    let push_split = facts.operations.push_split();
    let chosen = |record: regexity_macros_impl::OperationPortfolio| {
        record
            .backends
            .iter()
            .find(|attempt| attempt.backend == record.backends.chosen)
            .and_then(|attempt| attempt.outcome.ok())
            .expect("chosen operation score")
    };
    assert_eq!(chosen(is_match).start_discovery_cost, 0);
    assert!(chosen(is_match).early_termination_credit > 0);
    assert_eq!(chosen(find).early_termination_credit, 0);
    assert!(chosen(captures).capture_publication_cost > 0);
    assert!(chosen(replacement).copied_output_cost > 0);
    assert!(chosen(push_find).stream_state_cost > 0);
    assert!(chosen(push_replacement).stream_state_cost > 0);
    assert!(chosen(push_split).stream_state_cost > 0);
    assert_eq!(
        push_find.selection,
        OperationSelectionKind::Delegated {
            operation: RegexOperation::Find
        }
    );
    assert_eq!(
        push_replacement.selection,
        OperationSelectionKind::Delegated {
            operation: RegexOperation::Replacement
        }
    );
    assert_eq!(
        push_split.selection,
        OperationSelectionKind::Delegated {
            operation: RegexOperation::Split
        }
    );
}

#[test]
fn a_capture_erased_operation_cannot_carry_a_capture_publishing_plan() {
    // `is_match`, `find`, `count`, and `split` remain capture-erased regardless of what
    // `captures` needs.
    let facts = RegexBuilder::new("CaptureErasure", r"(?<key>\w+)\s*=\s*(?<value>[^;]+);")
        .codegen_facts()
        .expect("named-capture pattern compiles");
    for operation in RegexOperation::ALL {
        let record = facts.operations.get(operation);
        assert!(
            operation.capture_layout_is_sound(record.plan),
            "{operation:?} kept a capture-bearing plan field"
        );
        if !operation.publishes_captures() {
            assert_eq!(record.plan.captures, CapturePlan::Erased);
            assert_eq!(record.plan.fallback, FallbackPlan::None);
            assert!(!record.plan.requirements.capture_side_effects);
        }
    }
    assert!(facts.operations.captures().information.captures);
    assert!(!facts.operations.count().information.captures);
    assert!(facts.operations.count().information.all_matches);
    assert!(!facts.operations.is_match().information.span);
}

#[test]
fn a_capture_publishing_operation_never_reports_a_capture_erased_tier_as_eligible() {
    let facts = RegexBuilder::new("CaptureEligibility", r"\A(?:(a.)|(.a))+b\z")
        .codegen_facts()
        .expect("captured pattern compiles");
    for attempt in facts.operations.captures().backends.iter() {
        if matches!(
            attempt.backend,
            PlanBackend::Dfa | PlanBackend::LazyDfa | PlanBackend::Span
        ) {
            assert_eq!(
                attempt.outcome.err(),
                Some(BackendDecline::CapturesUnsupported),
                "a capture-erased tier was offered to `captures` as an alternative"
            );
        }
    }
    // Tagged Pike programs and forward confirmation preserve captures, so
    // captures can consider these tiers.
    let nfa = facts
        .operations
        .captures()
        .backends
        .iter()
        .find(|a| a.backend == PlanBackend::Nfa)
        .expect("the Pike-VM floor is always reported");
    assert_ne!(
        nfa.outcome.err(),
        Some(BackendDecline::CapturesUnsupported),
        "the tagged Pike floor was refused as though it could not publish groups"
    );
}

#[test]
fn core_operations_select_independently_on_one_captured_ast() {
    let (tokens, facts) = reporting(
        "IndependentCoreOperations",
        r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
        Dialect::Rust,
    );
    assert_eq!(facts.backends.chosen, PlanBackend::OnePass);
    assert_eq!(
        facts.operations.is_match().backends.chosen,
        PlanBackend::OnePass
    );
    assert_eq!(
        facts.operations.is_match().work.calibration,
        WorkCalibration::MeasuredHeldOut
    );
    assert_eq!(
        facts.operations.find().backends.chosen,
        PlanBackend::OnePass,
        "{:?}",
        facts.operations.find()
    );
    assert_eq!(
        facts.operations.captures().backends.chosen,
        PlanBackend::OnePass
    );
    assert_eq!(
        facts.operations.replacement().backends.chosen,
        PlanBackend::OnePass
    );
    assert_eq!(
        facts.operations.split().backends.chosen,
        PlanBackend::OnePass
    );
    assert_eq!(
        facts.operations.is_match().plan.extent,
        regexity_macros_impl::MatchExtent::FirstAccept
    );
    assert!(tokens.contains("fn walk"), "{tokens}");
    for backend in [PlanBackend::OnePass, PlanBackend::Span] {
        assert!(
            facts
                .operations
                .captures()
                .backends
                .iter()
                .any(|attempt| attempt.backend == backend),
            "captures did not compare {backend:?}"
        );
    }
    assert!(matches!(
        facts.operations.replacement().selection,
        OperationSelectionKind::SingleEligible {
            reason: SingleEligibility::SelectedPrimaryFamilyOnly
        }
    ));
    assert_eq!(
        facts.operations.replacement().work.calibration,
        WorkCalibration::LoweringDerived
    );
    assert!(matches!(
        facts.operations.split().selection,
        OperationSelectionKind::SingleEligible {
            reason: SingleEligibility::SelectedPrimaryFamilyOnly
        }
    ));
    for operation in [facts.operations.replacement(), facts.operations.split()] {
        assert!(
            operation
                .backends
                .iter()
                .filter(|attempt| attempt.backend != operation.backends.chosen)
                .all(|attempt| attempt.outcome.is_err())
        );
    }
    assert!(
        facts
            .operations
            .replacement()
            .backends
            .iter()
            .find(|attempt| { attempt.backend == facts.operations.replacement().backends.chosen })
            .expect("chosen replacement attempt")
            .complexity
            .per_byte_worst_case_is_proven()
    );
    assert!(
        facts
            .operations
            .split()
            .backends
            .iter()
            .find(|attempt| attempt.backend == facts.operations.split().backends.chosen)
            .expect("chosen split attempt")
            .complexity
            .per_byte_worst_case_is_proven()
    );
}

#[test]
fn core_is_match_equation_generalizes_across_held_out_state_widths() {
    for (name, pattern, expected) in [
        ("HeldOutTwoGroups", r"\A(a)(b)", PlanBackend::OnePass),
        ("HeldOutFourGroups", r"\A(a)(b)(c)(d)", PlanBackend::OnePass),
        (
            "CalibrationEightGroups",
            r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
            PlanBackend::OnePass,
        ),
    ] {
        let (tokens, facts) = RegexBuilder::new(name, pattern)
            .build_reporting()
            .expect("core-operation calibration pattern compiles");
        let tokens = tokens.to_string();
        let is_match = facts.operations.is_match();
        assert_eq!(is_match.backends.chosen, expected, "{pattern}");
        assert_eq!(is_match.work.calibration, WorkCalibration::MeasuredHeldOut);
        assert_eq!(is_match.work.automaton_width, 1);
        assert_eq!(
            tokens.contains("run_dfa_is_match"),
            expected == PlanBackend::Dfa,
            "{pattern}"
        );
    }
}

#[test]
fn operation_scoped_forcing_uses_the_existing_core_portfolios() {
    let pattern = r"\A(a)(b)(c)(d)(e)(f)(g)(h)";
    let ordinary = RegexBuilder::new("OperationForceBase", pattern)
        .codegen_facts()
        .expect("core-operation fixture compiles");
    let (_, find_forced) = RegexBuilder::new("OperationForceFind", pattern)
        .force_operation_backend(RegexOperation::Find, PlanBackend::Dfa)
        .build_reporting()
        .expect("DFA find is structurally available");
    assert_eq!(
        find_forced.operations.find().backends.chosen,
        PlanBackend::Dfa
    );
    assert_eq!(
        find_forced.operations.is_match().backends.chosen,
        ordinary.operations.is_match().backends.chosen
    );
    assert_eq!(
        find_forced.operations.captures().backends.chosen,
        ordinary.operations.captures().backends.chosen
    );

    let (tokens, captures_forced) = RegexBuilder::new("OperationForceCaptures", pattern)
        .force_operation_backend(RegexOperation::Captures, PlanBackend::Span)
        .build_reporting()
        .expect("span replay is structurally available");
    assert_eq!(
        captures_forced.operations.captures().backends.chosen,
        PlanBackend::Span
    );
    assert!(
        tokens.to_string().contains("run_captures_from"),
        "forced capture replay must affect the emitted entry point"
    );
}

#[test]
fn count_family_eligibility_distinguishes_real_comparisons_from_single_families() {
    for (name, pattern, dialect, bytes, expected) in [
        (
            "CountReverseAutomaton",
            r"(?:[a-z]*|[0-9]*)*\z",
            Dialect::Rust,
            false,
            PlanBackend::CountKernel(CountKernel::ReverseAutomaton),
        ),
        (
            "CountDeterministic",
            r"(.*a.*b)",
            Dialect::Rust,
            false,
            PlanBackend::CountKernel(CountKernel::Deterministic),
        ),
        (
            "CountCps",
            r"(\w)\1",
            Dialect::Pcre,
            false,
            PlanBackend::Cps,
        ),
        (
            "CountDfa",
            r"; {0,2}(?:Ideos |IDEOS )([^;/]{1,50}\s{0,5}|\s{0,5})Build",
            Dialect::Rust,
            true,
            PlanBackend::Dfa,
        ),
        (
            // Count keeps an independent ASCII table beside the Unicode floor.
            "CountCompactAscii",
            r"\b(?:foo)?bar[0-9]+",
            Dialect::Rust,
            false,
            PlanBackend::Dfa,
        ),
        (
            "CountNotGenerated",
            r"(foo|bar)[a-z]+",
            Dialect::Rust,
            true,
            PlanBackend::Dfa,
        ),
    ] {
        let (tokens, facts) = RegexBuilder::new(name, pattern)
            .dialect(dialect)
            .bytes(bytes)
            .unicode(!bytes)
            .build_reporting()
            .expect("count fixture compiles");
        let count = facts.operations.count();
        assert_eq!(count.backends.chosen, expected, "{name}");
        if name == "CountDfa" {
            assert_eq!(
                count.selection,
                OperationSelectionKind::IndependentCandidates { eligible: 2 }
            );
            assert_eq!(count.work.calibration, WorkCalibration::LoweringDerived);
            let attempts = count.backends.iter().collect::<Vec<_>>();
            assert_eq!(attempts.len(), 2);
            assert_eq!(attempts[0].backend, PlanBackend::Dfa);
            attempts[0]
                .outcome
                .as_ref()
                .expect("selected backend is eligible");
            assert_eq!(attempts[1].backend, PlanBackend::Cps);
            assert_eq!(attempts[1].outcome, Err(BackendDecline::NotCompetitive));
        } else {
            assert_eq!(
                count.selection,
                OperationSelectionKind::SingleEligible {
                    reason: SingleEligibility::CountFamilyOnly
                }
            );
            assert_eq!(
                count.work.calibration,
                WorkCalibration::SoleEligible,
                "{name}"
            );
        }
        let body = selected_count::body(tokens, name);
        if name == "CountDeterministic" {
            assert!(body.contains("GREEDY_CHAIN_FINDERS"), "{body}");
            assert!(
                body.contains(r#"b"a""#) && body.contains(r#"b"b""#),
                "{body}"
            );
            assert!(body.contains("finders [1 ..]"), "{body}");
            assert!(!body.contains("run_from"), "{body}");
        } else if name == "CountCps" {
            assert!(body.contains("WorkBudget :: run_to_completion"), "{body}");
            assert!(
                body.contains("count_spans") && body.contains("run_forward"),
                "{body}"
            );
            assert!(!body.contains("dfa_find"), "{body}");
        }
    }
}

// Count lowers a compared portfolio rather than the first available token body.

#[test]
fn the_count_operation_reports_every_family_it_compared() {
    let facts = RegexBuilder::new("CountPortfolio", r"\b\w+@\w+\.com\b")
        .codegen_facts()
        .expect("pattern compiles");
    let count = &facts.operations.count();
    assert_eq!(count.backends.chosen, facts.plans.count.backend);
    for attempt in count.backends.iter() {
        if attempt.backend == count.backends.chosen {
            continue;
        }
        assert!(
            matches!(
                attempt.outcome.err(),
                Some(
                    BackendDecline::NotCompetitive
                        | BackendDecline::UnboundedWorstCase
                        | BackendDecline::Other(_)
                )
            ),
            "a losing count family reported no structured reason"
        );
    }
}

#[test]
fn a_bounded_count_family_beats_an_unbounded_one_before_any_cost_comparison() {
    // Apply the bounded-work floor before expected-cost comparison: an unbounded CPS
    // candidate is ineligible when a bounded family is available.
    let facts = RegexBuilder::new("CountFloor", "needle")
        .codegen_facts()
        .expect("literal pattern compiles");
    let count = &facts.operations.count();
    assert_ne!(count.backends.chosen, PlanBackend::Cps);
    assert_ne!(count.backends.chosen, PlanBackend::NotGenerated);
    assert!(
        count
            .backends
            .iter()
            .find(|a| a.backend == count.backends.chosen)
            .expect("the chosen family is always recorded")
            .complexity
            .per_byte_worst_case_is_proven()
    );
}

#[test]
fn forcing_a_count_family_selects_it_without_replacing_the_whole_matcher() {
    // A forced count family is not a forced primary backend: everything else
    // still comes from the ordinary decision.
    let unforced = RegexBuilder::new("CountForceBase", "needle")
        .codegen_facts()
        .expect("literal pattern compiles");
    let forced = RegexBuilder::new("CountForceBase", "needle")
        .force_backend(PlanBackend::Span)
        .codegen_facts()
        .expect("literal pattern compiles");
    assert_eq!(forced.strategy, unforced.strategy);
    assert_eq!(forced.plans.find, unforced.plans.find);
    if forced.operations.count().backends.chosen == PlanBackend::Span {
        assert_eq!(forced.plans.count.backend, PlanBackend::Span);
    } else {
        assert!(
            matches!(
                forced
                    .operations
                    .count()
                    .backends
                    .decline_reason(PlanBackend::Span),
                Some(BackendDecline::Other(_))
            ),
            "forcing a count family no family provides must be reported"
        );
    }
}

#[test]
fn every_operation_reports_a_bounded_size_band_dispatch() {
    let facts = RegexBuilder::new("RegimeDispatch", r"[a-z]+@[a-z]+")
        .codegen_facts()
        .expect("pattern compiles");
    for operation in RegexOperation::ALL {
        let dispatch = facts.operations.get(operation).dispatch;
        assert!(dispatch.arm_count() >= 1);
        assert!(dispatch.arm_count() <= MAX_DISPATCH_ARMS);
        assert_eq!(dispatch.banded, dispatch.arm_count() > 1);
        assert!(
            dispatch.arm_count().saturating_sub(1) + usize::from(dispatch.density_probe.is_some())
                <= MAX_DISPATCH_BRANCH_DEPTH
        );
        let thresholds: Vec<u64> = dispatch.thresholds().collect();
        assert!(
            thresholds.windows(2).all(|pair| pair[0] < pair[1]),
            "{operation:?} generated non-monotonic band thresholds"
        );
        assert!(thresholds.iter().all(|&threshold| threshold > 0));
        assert_eq!(
            dispatch
                .iter()
                .last()
                .expect("a dispatch always has a final arm")
                .max_len,
            None,
            "{operation:?} left the longest haystacks unreachable"
        );
    }
}

#[test]
fn measured_count_family_crossover_is_reported_with_both_arms() {
    let (tokens, facts) = RegexBuilder::new(
        "MeasuredCountCrossover",
        r"node_modules[/\\]webpack|node_modules[/\\]css-loader",
    )
    .build_reporting()
    .expect("pattern compiles");
    let dispatch = facts.operations.count().dispatch;
    let thresholds: Vec<_> = dispatch.thresholds().collect();
    assert_eq!(thresholds.len(), 2);
    assert!(thresholds[0] < thresholds[1]);
    assert!(
        thresholds
            .iter()
            .all(|&threshold| threshold != SHORT_BAND_MAX_LEN && threshold != MEDIUM_BAND_MAX_LEN)
    );
    assert_eq!(dispatch.density_probe, Some(b'n'));
    let arms: Vec<_> = dispatch.iter().collect();
    assert_eq!(arms.len(), 3);
    assert_eq!(
        arms[0].backend,
        PlanBackend::CountKernel(CountKernel::CommonPrefixClassSuffix)
    );
    assert_eq!(
        arms[1].alternate_backend,
        Some(PlanBackend::CountKernel(CountKernel::LiteralSet))
    );
    assert_eq!(
        arms[2].backend,
        PlanBackend::CountKernel(CountKernel::LiteralSet)
    );
    let generated = tokens.to_string();
    assert!(generated.contains("sampled_dense"));
    assert_eq!(generated.matches("static PREFIX_FINDER").count(), 1);
}

#[test]
fn dispatch_reports_when_compile_and_size_costs_do_not_amortize() {
    let facts = RegexBuilder::new(
        "RejectedDispatch",
        r"assets[/\\]javascript|assets[/\\]stylesheet",
    )
    .codegen_facts()
    .expect("pattern compiles");
    let dispatch = facts.operations.count().dispatch;
    assert!(!dispatch.banded, "{dispatch:?}");
    assert_eq!(
        dispatch.decision,
        DispatchDecision::NotAmortized,
        "{dispatch:?}"
    );
    assert!(dispatch.cost.proposed_low_threshold > 0);
    assert!(dispatch.cost.proposed_low_threshold < dispatch.cost.proposed_high_threshold);
    assert!(dispatch.cost.predicted_portfolio_savings > 0);
    assert!(
        dispatch
            .cost
            .predicted_portfolio_savings
            .saturating_mul(u64::from(dispatch.cost.amortization_calls))
            < dispatch
                .cost
                .macro_instructions
                .saturating_add(u64::from(dispatch.cost.binary_bytes))
    );
}

#[test]
fn a_single_armed_dispatch_names_the_backend_its_operation_selected() {
    let facts = RegexBuilder::new("SingleArmDispatch", "needle")
        .codegen_facts()
        .expect("literal pattern compiles");
    for operation in RegexOperation::ALL {
        let record = facts.operations.get(operation);
        if record.dispatch.banded {
            continue;
        }
        let arm = record
            .dispatch
            .iter()
            .next()
            .expect("a dispatch always has a first arm");
        assert_eq!(arm.backend, record.plan.backend);
    }
}
