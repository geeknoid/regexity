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

use criterion::{BatchSize, BenchmarkId, Criterion, Throughput};
include!("gungraun_config.rs");
include!("instruction_label.rs");
include!("suite.rs");

#[derive(Clone, Copy)]
struct RegexityInput {
    run: fn(&str) -> usize,
    expected: usize,
}

fn setup_regexity(index: usize) -> RegexityInput {
    let case = &BENCHES[index];
    record_instruction_label("regexity", &format!("cases_{index}"), case.name);
    assert_eq!((case.ours)(HAYSTACK), case.recorded);
    RegexityInput {
        run: case.ours,
        expected: case.recorded,
    }
}

#[metabench::benchmark(SHERLOCK_REGEXITY, "sherlock", "regexity")]
#[benches::cases(iter = 0..BENCHES.len(), setup = setup_regexity)]
fn bench_regexity(input: RegexityInput) -> usize {
    let count = (input.run)(black_box(HAYSTACK));
    assert_eq!(count, input.expected);
    black_box(count)
}

#[derive(Clone)]
struct ReferenceInput {
    regex: regex::Regex,
    expected: usize,
}

fn setup_reference(index: usize) -> ReferenceInput {
    let case = &BENCHES[index];
    record_instruction_label("regex-crate", &format!("cases_{index}"), case.name);
    ReferenceInput {
        regex: regex_for(case),
        expected: case.recorded,
    }
}

#[metabench::benchmark(SHERLOCK_REGEX, "sherlock", "regex-crate")]
#[benches::cases(iter = 0..BENCHES.len(), setup = setup_reference)]
fn bench_regex_crate(input: ReferenceInput) -> usize {
    let count = input.regex.find_iter(black_box(HAYSTACK)).count();
    assert_eq!(count, input.expected);
    black_box(count)
}

fn criterion_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group(SHERLOCK_REGEXITY.group_name());
    group.throughput(Throughput::Bytes(HAYSTACK.len() as u64));
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for index in 0..BENCHES.len() {
        let case_id = format!("cases_{index}");
        let regexity = setup_regexity(index);
        group.bench_function(
            BenchmarkId::new(SHERLOCK_REGEXITY.benchmark_name(), &case_id),
            |bencher| bencher.iter(|| bench_regexity(regexity)),
        );
        let reference = setup_reference(index);
        group.bench_function(
            BenchmarkId::new(SHERLOCK_REGEX.benchmark_name(), &case_id),
            |bencher| {
                bencher.iter_batched(
                    || reference.clone(),
                    bench_regex_crate,
                    BatchSize::SmallInput,
                );
            },
        );
    }

    group.finish();
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    groups = {
        SHERLOCK {
            benchmarks = [SHERLOCK_REGEXITY, SHERLOCK_REGEX],
            gungraun_compare_by_id = true,
        },
    },
);
