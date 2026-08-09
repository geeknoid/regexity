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
//! Criterion benchmark: realistic end-to-end jobs, `regexity` against the
//! `regex` crate doing the identical work.
//!
//! These are the numbers worth publishing, and — awkwardly — the ones this
//! machine can least reliably produce: a loaded host moves even the `regex`
//! control arms by more than 100%. So this is not the tool a codegen change is
//! judged by; `benches/icount_baseline.sh` is. Regenerate `docs/PERF.md` from
//! this only on a quiet machine.
//!
//! `--list-scenarios` prints the registry as `group\tname\tsize\tabout`, which
//! is how `scripts/perf_report.rs` learns what to report on without restating
//! the table.

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group};

include!("customer_suite.rs");

fn customer(c: &mut Criterion) {
    let mut group = c.benchmark_group("customer");
    group.sample_size(30);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for s in SCENARIOS {
        let input = (s.input)();
        group.throughput(Throughput::Bytes(input.len() as u64));

        // Neither arm is meaningful if they disagree about the answer.
        let (ours, theirs) = ((s.ours)(input), (s.theirs)(input));
        assert_eq!(
            ours, theirs,
            "{} disagrees: ours={ours} regex={theirs}",
            s.name
        );

        group.bench_with_input(BenchmarkId::new("regex-crate", s.name), s, |b, s| {
            b.iter(|| (s.theirs)(black_box(input)));
        });
        group.bench_with_input(BenchmarkId::new("regexity", s.name), s, |b, s| {
            b.iter(|| (s.ours)(black_box(input)));
        });
    }

    let bin = binary_haystack();
    group.throughput(Throughput::Bytes(bin.len() as u64));
    assert_eq!(bytes_ours(bin), bytes_theirs(bin));
    group.bench_function(
        BenchmarkId::new("regex-crate", "bytes/png-signature"),
        |b| {
            b.iter(|| bytes_theirs(black_box(bin)));
        },
    );
    group.bench_function(BenchmarkId::new("regexity", "bytes/png-signature"), |b| {
        b.iter(|| bytes_ours(black_box(bin)));
    });

    group.finish();
}

criterion_group!(benches, customer);

/// The registry as `group\tname\tsize\tabout`, one line per scenario.
///
/// `scripts/perf_report.rs` reads this rather than keeping its own copy of the
/// table, so the two cannot drift apart. Handled before criterion sees the
/// command line, because criterion rejects arguments it does not recognise.
fn list_scenarios() {
    for s in SCENARIOS {
        println!("{}\t{}\t{}\t{}", s.group, s.name, s.size, s.about);
    }
    println!(
        "Non-UTF-8 scanning\tbytes/png-signature\tlong\tfind a PNG signature in 64 KB of binary"
    );
}

fn main() {
    if std::env::args().any(|a| a == "--list-scenarios") {
        list_scenarios();
        return;
    }
    benches();
    Criterion::default().configure_from_args().final_summary();
}
