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
include!("suite.rs");

struct RegexityInput {
    run: fn(&str) -> usize,
}

fn setup_regexity(index: usize) -> RegexityInput {
    let case = &BENCHES[index];
    record_instruction_label("bench_regexity", &format!("cases_{index}"), case.name);
    assert_eq!((case.ours)(HAYSTACK), case.recorded);
    RegexityInput { run: case.ours }
}

#[library_benchmark]
#[benches::cases(iter = 0..BENCHES.len(), setup = setup_regexity)]
fn bench_regexity(input: RegexityInput) -> usize {
    black_box((input.run)(black_box(HAYSTACK)))
}

struct ReferenceInput {
    regex: regex::Regex,
    expected: usize,
}

fn setup_reference(index: usize) -> ReferenceInput {
    let case = &BENCHES[index];
    record_instruction_label("bench_regex_crate", &format!("cases_{index}"), case.name);
    ReferenceInput {
        regex: regex_for(case),
        expected: case.recorded,
    }
}

#[library_benchmark]
#[benches::cases(iter = 0..BENCHES.len(), setup = setup_reference)]
fn bench_regex_crate(input: ReferenceInput) -> usize {
    let count = input.regex.find_iter(black_box(HAYSTACK)).count();
    assert_eq!(count, input.expected);
    black_box(count)
}

library_benchmark_group!(
    name = sherlock,
    compare_by_id = true,
    benchmarks = [bench_regexity, bench_regex_crate]
);

main!(
    config = instruction_config(),
    library_benchmark_groups = sherlock
);
