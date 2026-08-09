#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;

use criterion::{Criterion, Throughput, criterion_group, criterion_main};

include!("literal_set_suite.rs");

fn literal_set(c: &mut Criterion) {
    let input = literal_set_input();
    assert_eq!(run_literal_set(&input), 1);
    c.benchmark_group("literal-set")
        .throughput(Throughput::Bytes(input.haystack.len() as u64))
        .bench_function("dictionary", |bench| {
            bench.iter(|| black_box(run_literal_set(black_box(&input))));
        });
}

criterion_group!(benches, literal_set);
criterion_main!(benches);
