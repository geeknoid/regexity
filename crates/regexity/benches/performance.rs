#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Unified Criterion and Gungraun scenarios versus the `regex` crate.
//!
//! `scripts/perf_report.rs` requests the registry by setting
//! `REGEXITY_LIST_SCENARIOS=1` and selecting Criterion. This keeps metabench's
//! command line reserved for engine selection and forwarding.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput};
use regexity_bench_corpus::{ComparisonScenario, EngineArm};

include!("customer_suite.rs");
include!("gungraun_config.rs");
include!("instruction_label.rs");

fn all_scenarios() -> &'static [&'static Scenario] {
    static ALL: OnceLock<Vec<&'static Scenario>> = OnceLock::new();
    ALL.get_or_init(|| {
        SCENARIOS
            .iter()
            .chain(regexity_bench_corpus::SCENARIOS.iter())
            .collect()
    })
}

fn comparison_scenarios() -> &'static [(&'static Scenario, &'static ComparisonScenario)] {
    static PAIRED: OnceLock<Vec<(&'static Scenario, &'static ComparisonScenario)>> =
        OnceLock::new();
    PAIRED.get_or_init(|| {
        regexity_bench_corpus::SCENARIOS
            .iter()
            .zip(regexity_bench_corpus::COMPARISON_SCENARIOS.iter())
            .map(|(scenario, comparison)| {
                assert_eq!(
                    scenario.name, comparison.name,
                    "SCENARIOS/COMPARISON_SCENARIOS order drifted"
                );
                (scenario, comparison)
            })
            .collect()
    })
}

fn comparison_for(name: &str) -> Option<&'static ComparisonScenario> {
    comparison_scenarios()
        .iter()
        .find(|(scenario, _)| scenario.name == name)
        .map(|(_, comparison)| *comparison)
}

#[derive(Clone, Copy)]
struct Prepared {
    run: fn(&str) -> usize,
    input: &'static str,
    expected: usize,
}

fn prepare(index: usize, regexity: bool) -> Prepared {
    let scenario = all_scenarios()[index];
    let function = if regexity { "regexity" } else { "regex-crate" };
    record_instruction_label(function, &format!("scenarios_{index}"), scenario.name);
    let input = (scenario.input)();
    let ours = (scenario.ours)(input);
    let theirs = (scenario.theirs)(input);
    assert_eq!(ours, theirs, "{} disagrees with regex", scenario.name);
    Prepared {
        run: if regexity {
            scenario.ours
        } else {
            scenario.theirs
        },
        input,
        expected: ours,
    }
}

fn setup_regexity(index: usize) -> Prepared {
    prepare(index, true)
}

fn setup_reference(index: usize) -> Prepared {
    prepare(index, false)
}

#[metabench::benchmark(PERFORMANCE_REGEXITY, "performance", "regexity")]
#[benches::scenarios(iter = 0..all_scenarios().len(), setup = setup_regexity)]
fn bench_regexity(input: Prepared) -> usize {
    let count = (input.run)(black_box(input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

#[metabench::benchmark(PERFORMANCE_REGEX, "performance", "regex-crate")]
#[benches::scenarios(iter = 0..all_scenarios().len(), setup = setup_reference)]
fn bench_regex_crate(input: Prepared) -> usize {
    let count = (input.run)(black_box(input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

fn setup_binary() -> &'static [u8] {
    let input = binary_haystack();
    assert_eq!(bytes_ours(input), bytes_theirs(input));
    input
}

#[metabench::benchmark(PERFORMANCE_REGEXITY_BINARY, "performance", "regexity")]
#[bench::binary(setup = setup_binary)]
fn bench_regexity_binary(input: &'static [u8]) -> usize {
    black_box(bytes_ours(black_box(input)))
}

#[metabench::benchmark(PERFORMANCE_REGEX_BINARY, "performance", "regex-crate")]
#[bench::binary(setup = setup_binary)]
fn bench_regex_crate_binary(input: &'static [u8]) -> usize {
    black_box(bytes_theirs(black_box(input)))
}

fn criterion_benchmarks(c: &mut Criterion) {
    if std::env::var_os("REGEXITY_LIST_SCENARIOS").is_some() {
        list_scenarios();
        return;
    }

    let mut group = c.benchmark_group(PERFORMANCE_REGEXITY.group_name());
    for (index, scenario) in all_scenarios().iter().enumerate() {
        let input = (scenario.input)();
        group.throughput(Throughput::Bytes(input.len() as u64));

        let ours = setup_regexity(index);
        let theirs = setup_reference(index);
        let case_id = format!("scenarios_{index}");
        group.bench_function(
            BenchmarkId::new(PERFORMANCE_REGEX.benchmark_name(), &case_id),
            |bencher| bencher.iter(|| bench_regex_crate(theirs)),
        );
        group.bench_function(
            BenchmarkId::new(PERFORMANCE_REGEXITY.benchmark_name(), &case_id),
            |bencher| bencher.iter(|| bench_regexity(ours)),
        );

        if let Some(comparison) = comparison_for(scenario.name) {
            if let EngineArm::Supported(run) = comparison.pcre2 {
                let pcre2 = run(input);
                assert_eq!(
                    pcre2, ours.expected,
                    "{}: PCRE2 disagrees: pcre2={pcre2} regexity={}",
                    scenario.name, ours.expected
                );
                group.bench_function(BenchmarkId::new("pcre2", &case_id), |bencher| {
                    bencher.iter(|| run(black_box(input)));
                });
            }
            if let EngineArm::Supported(run) = comparison.re2 {
                let re2 = run(input);
                assert_eq!(
                    re2, ours.expected,
                    "{}: RE2 disagrees: re2={re2} regexity={}",
                    scenario.name, ours.expected
                );
                group.bench_function(BenchmarkId::new("re2", &case_id), |bencher| {
                    bencher.iter(|| run(black_box(input)));
                });
            }
        }
    }

    let bin = setup_binary();
    group.throughput(Throughput::Bytes(bin.len() as u64));
    group.bench_function(
        BenchmarkId::new(PERFORMANCE_REGEX_BINARY.benchmark_name(), "binary"),
        |bencher| bencher.iter(|| bench_regex_crate_binary(bin)),
    );
    group.bench_function(
        BenchmarkId::new(PERFORMANCE_REGEXITY_BINARY.benchmark_name(), "binary"),
        |bencher| bencher.iter(|| bench_regexity_binary(bin)),
    );
    group.finish();
}

fn arm_status(arm: &EngineArm) -> String {
    match arm {
        EngineArm::Supported(_) => "supported".to_owned(),
        EngineArm::Unsupported(reason) => {
            format!(
                "unsupported: {}",
                reason.split_whitespace().collect::<Vec<_>>().join(" ")
            )
        }
    }
}

fn list_scenarios() {
    for scenario in all_scenarios() {
        let (pcre2, re2) = comparison_for(scenario.name).map_or_else(
            || ("n/a".to_owned(), "n/a".to_owned()),
            |comparison| (arm_status(&comparison.pcre2), arm_status(&comparison.re2)),
        );
        println!(
            "{}\t{}\t{}\t{}\t{pcre2}\t{re2}",
            scenario.group, scenario.name, scenario.size, scenario.about
        );
    }
    println!(
        "Non-UTF-8 scanning\tbytes/png-signature\tlong\tfind a PNG signature in 64 KB of binary\tn/a\tn/a"
    );
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    groups = {
        PERFORMANCE {
            benchmarks = [
                PERFORMANCE_REGEXITY,
                PERFORMANCE_REGEX,
                PERFORMANCE_REGEXITY_BINARY,
                PERFORMANCE_REGEX_BINARY,
            ],
            gungraun_compare_by_id = true,
        },
    },
);
