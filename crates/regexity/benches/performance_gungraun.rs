#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;

use gungraun::prelude::*;

include!("gungraun_config.rs");
include!("instruction_label.rs");
include!("customer_suite.rs");

fn scenario_count() -> usize {
    SCENARIOS.len() + regexity_bench_corpus::SCENARIOS.len()
}

fn scenario(index: usize) -> &'static Scenario {
    SCENARIOS
        .get(index)
        .unwrap_or_else(|| &regexity_bench_corpus::SCENARIOS[index - SCENARIOS.len()])
}

struct Prepared {
    run: fn(&str) -> usize,
    input: &'static str,
    expected: usize,
}

fn prepare(index: usize, regexity: bool) -> Prepared {
    let scenario = scenario(index);
    let function = if regexity {
        "bench_regexity"
    } else {
        "bench_regex_crate"
    };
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

#[library_benchmark]
#[benches::scenarios(iter = 0..scenario_count(), setup = setup_regexity)]
fn bench_regexity(input: Prepared) -> usize {
    let count = (input.run)(black_box(input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

#[library_benchmark]
#[benches::scenarios(iter = 0..scenario_count(), setup = setup_reference)]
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

#[library_benchmark]
#[bench::binary(setup = setup_binary)]
fn bench_regexity_binary(input: &'static [u8]) -> usize {
    black_box(bytes_ours(black_box(input)))
}

#[library_benchmark]
#[bench::binary(setup = setup_binary)]
fn bench_regex_crate_binary(input: &'static [u8]) -> usize {
    black_box(bytes_theirs(black_box(input)))
}

library_benchmark_group!(
    name = performance,
    compare_by_id = true,
    benchmarks = [
        bench_regexity,
        bench_regex_crate,
        bench_regexity_binary,
        bench_regex_crate_binary
    ]
);

main!(
    config = instruction_config(),
    library_benchmark_groups = performance
);
