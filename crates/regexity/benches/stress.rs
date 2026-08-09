#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::field_reassign_with_default,
    reason = "benchmark code"
)]
//! Adversarial Rust-dialect patterns, measured against the `regex` crate.
//!
//! These are intentionally not representative customer workloads. Each case
//! targets a mechanism where a generated backtracker is expected to lose to a
//! shared finite-automaton engine. The suite is a discovery tool: a large loss
//! identifies an optimization target, while a win means the suspected weakness
//! is already covered.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use regexity::LiteralSet;

include!("stress_suite.rs");

fn large_literal_patterns() -> &'static Vec<String> {
    static PATTERNS: OnceLock<Vec<String>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        (0..2_048)
            .map(|index| format!("stressword{index:04}suffix"))
            .collect()
    })
}

fn large_literal_pattern() -> &'static str {
    static PATTERN: OnceLock<String> = OnceLock::new();
    PATTERN
        .get_or_init(|| large_literal_patterns().join("|"))
        .as_str()
}

fn large_literal_haystack() -> &'static str {
    static HAYSTACK: OnceLock<String> = OnceLock::new();
    HAYSTACK
        .get_or_init(|| {
            repeat_to(
                "ordinary prose stressword1024suffix stressword2047suffiy \
                 stressword0001suffix more ordinary prose ",
                64 * 1024,
            )
        })
        .as_str()
}

fn large_literal_set() -> &'static LiteralSet {
    static SET: OnceLock<LiteralSet> = OnceLock::new();
    SET.get_or_init(|| {
        let patterns = large_literal_patterns();
        let references: Vec<&str> = patterns.iter().map(String::as_str).collect();
        LiteralSet::new(&references, false)
    })
}

fn stress(c: &mut Criterion) {
    let mut group = c.benchmark_group("stress");
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for case in CASES {
        let haystack = (case.haystack)();
        let reference =
            regex::Regex::new(case.pattern).expect("Rust-dialect pattern should compile");
        let expected = run_reference(&reference, haystack);
        assert_eq!(
            (case.regexity)(haystack),
            expected,
            "{} disagrees with regex",
            case.name
        );
        group.throughput(Throughput::Bytes(haystack.len() as u64));

        group.bench_with_input(BenchmarkId::new("regex-crate", case.name), case, |b, _| {
            b.iter(|| run_reference(&reference, black_box(haystack)))
        });
        group.bench_with_input(BenchmarkId::new("regexity", case.name), case, |b, case| {
            b.iter(|| (case.regexity)(black_box(haystack)))
        });
    }

    assert_eq!(
        CASES.len() + 1,
        10,
        "the stress suite must contain ten cases"
    );
    let literal_haystack = large_literal_haystack();
    let literal_reference =
        regex::Regex::new(large_literal_pattern()).expect("large literal pattern should compile");
    let literal_set = large_literal_set();
    let expected = literal_reference.find_iter(literal_haystack).count();
    assert_eq!(literal_set.count(literal_haystack.as_bytes()), expected);
    group.throughput(Throughput::Bytes(literal_haystack.len() as u64));
    group.bench_function(BenchmarkId::new("regex-crate", "large-literal-set"), |b| {
        b.iter(|| {
            literal_reference
                .find_iter(black_box(literal_haystack))
                .count()
        })
    });
    group.bench_function(BenchmarkId::new("regexity", "large-literal-set"), |b| {
        b.iter(|| literal_set.count(black_box(literal_haystack.as_bytes())))
    });

    group.finish();
}

criterion_group!(benches, stress);
criterion_main!(benches);
