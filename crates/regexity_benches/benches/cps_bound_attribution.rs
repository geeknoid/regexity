#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    reason = "benchmark harness"
)]

//! P14 selected-backend instruction growth at geometric haystack sizes.

use std::env;
use std::hint;

use regexity::{Regex, regex};
use regexity_macros_impl::{ComplexityBound, PlanBackend, RegexBuilder};

regex!(QuadraticStartRetries, r"(?:a|b).*c");
regex!(AmbiguousLoop, r"^(?:a|ab)+$");
regex!(NullableChoicePaths, r"(?:(a?)|(a?)){4,8}Z");
regex!(DeterministicEndGuard, r"[a-z]*needle\z");
regex!(
    DeterministicEndGuardPike,
    r"[a-z]*needle\z",
    force_backend = Nfa
);

struct Case {
    name: &'static str,
    pattern: &'static str,
    expected_backend: PlanBackend,
    forced_backend: Option<PlanBackend>,
    input: fn(usize) -> String,
    run: fn(&str) -> usize,
}

const CASES: &[Case] = &[
    Case {
        name: "quadratic-start-retries",
        pattern: r"(?:a|b).*c",
        expected_backend: PlanBackend::Nfa,
        forced_backend: None,
        input: alternating_miss,
        run: |text| usize::from(QuadraticStartRetries.is_match(text)),
    },
    Case {
        name: "ambiguous-loop",
        pattern: r"^(?:a|ab)+$",
        expected_backend: PlanBackend::Nfa,
        forced_backend: None,
        input: anchored_a_miss,
        run: |text| usize::from(AmbiguousLoop.is_match(text)),
    },
    Case {
        name: "nullable-choice-paths",
        pattern: r"(?:(a?)|(a?)){4,8}Z",
        expected_backend: PlanBackend::Dfa,
        forced_backend: None,
        input: all_a_miss,
        run: |text| capture_checksum(NullableChoicePaths.captures(text)),
    },
    Case {
        name: "deterministic-cps",
        pattern: r"[a-z]*needle\z",
        expected_backend: PlanBackend::Cps,
        forced_backend: None,
        input: all_a_miss,
        run: |text| usize::from(DeterministicEndGuard.is_match(text)),
    },
    Case {
        name: "deterministic-pike-control",
        pattern: r"[a-z]*needle\z",
        expected_backend: PlanBackend::Nfa,
        forced_backend: Some(PlanBackend::Nfa),
        input: all_a_miss,
        run: |text| usize::from(DeterministicEndGuardPike.is_match(text)),
    },
];

fn alternating_miss(len: usize) -> String {
    terminated("ab".repeat(len.div_ceil(2)), len)
}

fn anchored_a_miss(len: usize) -> String {
    terminated("a".repeat(len), len)
}

fn all_a_miss(len: usize) -> String {
    terminated("a".repeat(len), len)
}

fn terminated(mut text: String, len: usize) -> String {
    assert!(len > 0);
    text.truncate(len);
    text.replace_range(len - 1..len, "Y");
    text
}

fn capture_checksum(captures: Option<regexity::Captures<'_>>) -> usize {
    captures.map_or(0, |captures| {
        (0..captures.len())
            .filter_map(|group| captures.get(group))
            .map(|matched| matched.start() + matched.end() + 1)
            .sum()
    })
}

fn find_case(name: &str) -> &'static Case {
    CASES
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("no CPS-bound case named {name}"))
}

fn facts(case: &Case) -> regexity_macros_impl::CodegenFacts {
    let builder = RegexBuilder::new(
        format!(
            "CpsBound{}",
            case.name
                .bytes()
                .filter(u8::is_ascii_alphanumeric)
                .map(char::from)
                .collect::<String>()
        ),
        case.pattern,
    );
    let builder = match case.forced_backend {
        Some(backend) => builder.force_backend(backend),
        None => builder,
    };
    builder
        .codegen_facts()
        .unwrap_or_else(|error| panic!("{} did not compile: {error:?}", case.name))
}

fn profile_main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--list") {
        for case in CASES {
            println!("{}", case.name);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--plans") {
        println!("name\tbackend\tcomplexity");
        for case in CASES {
            let facts = facts(case);
            assert_eq!(
                facts.backends.chosen, case.expected_backend,
                "{} crossed its reviewed P14 backend boundary",
                case.name
            );
            let complexity = facts
                .backends
                .iter()
                .find(|attempt| attempt.backend == case.expected_backend)
                .map_or(ComplexityBound::Unspecified, |attempt| attempt.complexity);
            println!(
                "{}\t{:?}\t{:?}",
                case.name, case.expected_backend, complexity
            );
        }
        return;
    }

    let case = find_case(
        args.first()
            .expect("usage: cps_bound_attribution <case> <bytes> [--empty|--check]"),
    );
    let len = args
        .get(1)
        .expect("missing haystack length")
        .parse()
        .expect("haystack length is an integer");
    let haystack = (case.input)(len);
    if args.get(2).is_some_and(|arg| arg == "--empty") {
        println!("{} {}", case.name, haystack.len());
        return;
    }
    let got = (case.run)(hint::black_box(&haystack));
    assert_eq!(got, 0, "{} unexpectedly matched", case.name);
    println!("{}\t{}\t{got}", case.name, haystack.len());
}

include!("support/attribution_benchmark.rs");

struct AttributionInput {
    run: fn(&str) -> usize,
    reference_run: fn(&regex::Regex, &str) -> usize,
    reference: regex::Regex,
    text: String,
    repetitions: usize,
}

fn finish_attribution(input: AttributionInput) -> AttributionInput {
    assert_eq!(
        run_attribution(&input),
        run_attribution_competitive(&input),
        "competitive operation disagrees"
    );
    input
}

fn run_attribution(input: &AttributionInput) -> usize {
    (0..input.repetitions)
        .map(|_| (input.run)(hint::black_box(&input.text)))
        .sum()
}

fn run_attribution_competitive(input: &AttributionInput) -> usize {
    (0..input.repetitions)
        .map(|_| (input.reference_run)(&input.reference, hint::black_box(&input.text)))
        .sum()
}

fn prepare_attribution(index: usize, length: usize) -> AttributionInput {
    let case = &CASES[index];
    finish_attribution(AttributionInput {
        run: case.run,
        reference_run: if case.name == "nullable-choice-paths" {
            |reference, text| {
                reference.captures(text).map_or(0, |captures| {
                    captures
                        .iter()
                        .flatten()
                        .map(|matched| matched.start() + matched.end() + 1)
                        .sum()
                })
            }
        } else {
            |reference, text| usize::from(reference.is_match(text))
        },
        reference: regex::Regex::new(case.pattern).expect("competitive bound pattern compiles"),
        text: (case.input)(length),
        repetitions: 1,
    })
}

paired_attribution_benchmarks!("cps_bound_attribution", "bounded_operation", AttributionInput, prepare_attribution, run_attribution, run_attribution_competitive;
    quadratic_start_retries_256, quadratic_start_retries_256_competitive => (0; 0usize, 256usize);
    quadratic_start_retries_4096, quadratic_start_retries_4096_competitive => (1; 0usize, 4096usize);
    quadratic_start_retries_65536, quadratic_start_retries_65536_competitive => (2; 0usize, 65536usize);
    ambiguous_loop_256, ambiguous_loop_256_competitive => (3; 1usize, 256usize);
    ambiguous_loop_4096, ambiguous_loop_4096_competitive => (4; 1usize, 4096usize);
    ambiguous_loop_65536, ambiguous_loop_65536_competitive => (5; 1usize, 65536usize);
    nullable_choice_paths_256, nullable_choice_paths_256_competitive => (6; 2usize, 256usize);
    nullable_choice_paths_4096, nullable_choice_paths_4096_competitive => (7; 2usize, 4096usize);
    nullable_choice_paths_65536, nullable_choice_paths_65536_competitive => (8; 2usize, 65536usize);
    deterministic_cps_256, deterministic_cps_256_competitive => (9; 3usize, 256usize);
    deterministic_cps_4096, deterministic_cps_4096_competitive => (10; 3usize, 4096usize);
    deterministic_cps_65536, deterministic_cps_65536_competitive => (11; 3usize, 65536usize);
    deterministic_pike_control_256, deterministic_pike_control_256_competitive => (12; 4usize, 256usize);
    deterministic_pike_control_4096, deterministic_pike_control_4096_competitive => (13; 4usize, 4096usize);
    deterministic_pike_control_65536, deterministic_pike_control_65536_competitive => (14; 4usize, 65536usize);
);
