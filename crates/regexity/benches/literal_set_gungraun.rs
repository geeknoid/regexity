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
include!("literal_set_suite.rs");

#[library_benchmark(setup = literal_set_input)]
fn dictionary(input: LiteralSetInput) -> usize {
    let count = run_literal_set(black_box(&input));
    assert_eq!(count, 1);
    black_box(count)
}

library_benchmark_group!(name = literal_set, benchmarks = dictionary);
main!(
    config = instruction_config(),
    library_benchmark_groups = literal_set
);
