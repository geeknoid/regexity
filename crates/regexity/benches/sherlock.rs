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
//! Criterion benchmark: our generated matchers vs the `regex` crate, counting all
//! matches of each "sherlock" pattern over the full haystack.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};

// The shared matcher suite (generated via `regex!`) + registry + haystack.
include!("suite.rs");

fn sherlock(c: &mut Criterion) {
    let mut group = c.benchmark_group("sherlock");
    group.throughput(Throughput::Bytes(HAYSTACK.len() as u64));
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for b in BENCHES {
        let re = regex_for(b);
        let ours = b.ours;

        group.bench_with_input(BenchmarkId::new("regex-crate", b.name), b, |bn, _| {
            bn.iter(|| re.find_iter(black_box(HAYSTACK)).count());
        });
        group.bench_with_input(BenchmarkId::new("regexity", b.name), b, |bn, _| {
            bn.iter(|| ours(black_box(HAYSTACK)));
        });
    }

    group.finish();
}

criterion_group!(benches, sherlock);
criterion_main!(benches);
