#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "benchmark code"
)]
//! Second-wave adversarial Rust-dialect patterns measured against `regex`.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};

include!("stress2_suite.rs");

fn stress2(c: &mut Criterion) {
    let mut group = c.benchmark_group("stress2");
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    assert_eq!(CASES.len(), 10);
    for case in CASES {
        let haystack = (case.haystack)();
        let reference =
            regex::Regex::new(case.pattern).expect("Rust-dialect pattern should compile");
        let expected = reference.find_iter(haystack).count();
        assert_eq!(
            (case.regexity)(haystack),
            expected,
            "{} disagrees with regex",
            case.name
        );
        group.throughput(Throughput::Bytes(haystack.len() as u64));
        group.bench_with_input(BenchmarkId::new("regex-crate", case.name), case, |b, _| {
            b.iter(|| reference.find_iter(black_box(haystack)).count())
        });
        group.bench_with_input(BenchmarkId::new("regexity", case.name), case, |b, case| {
            b.iter(|| (case.regexity)(black_box(haystack)))
        });
    }
    group.finish();
}

criterion_group!(benches, stress2);
criterion_main!(benches);
