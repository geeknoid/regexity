#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    clippy::unreadable_literal,
    reason = "benchmark harness"
)]

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};

include!("features.rs");

fn features(c: &mut Criterion) {
    let mut group = c.benchmark_group("features");
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for case in FEATURES {
        let _ = case.corpus.materialize();
        group.throughput(Throughput::Bytes(case.corpus.bytes().len() as u64));
        group.bench_with_input(
            BenchmarkId::new(case.axis, case.name),
            case,
            |bench, case| {
                bench.iter(|| {
                    let result = (case.run)(black_box(case.corpus));
                    assert_eq!(result, case.expected);
                    black_box(result)
                });
            },
        );
    }

    for case in SET_FEATURES {
        let haystack = case.corpus.text();
        group.throughput(Throughput::Bytes(haystack.len() as u64));
        group.bench_with_input(BenchmarkId::new("set", case.name), case, |bench, case| {
            bench.iter(|| {
                let result = (case.run)(black_box(haystack));
                assert_eq!(result, case.expected);
                black_box(result)
            });
        });
    }

    group.finish();
}

criterion_group!(benches, features);
criterion_main!(benches);
