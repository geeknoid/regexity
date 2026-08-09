#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;

use criterion::{Criterion, Throughput};
include!("gungraun_config.rs");
include!("literal_set_suite.rs");

#[metabench::benchmark(
    LITERAL_SET,
    "literal-set",
    "dictionary",
    gungraun_setup = shared_literal_set_input
)]
fn dictionary(input: &'static LiteralSetInput) -> usize {
    let count = run_literal_set(black_box(input));
    assert_eq!(count, 1);
    black_box(count)
}

fn criterion_benchmarks(c: &mut Criterion) {
    let input = shared_literal_set_input();
    let bytes = input.haystack.len() as u64;
    c.benchmark_group(LITERAL_SET.group_name())
        .throughput(Throughput::Bytes(bytes))
        .bench_function(LITERAL_SET.benchmark_name(), |bencher| {
            bencher.iter(|| dictionary(input));
        });
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    benchmarks = [LITERAL_SET],
);
