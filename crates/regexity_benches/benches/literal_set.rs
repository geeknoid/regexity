#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;

use criterion::{Criterion, Throughput};
include!("support/gungraun_config.rs");
include!("literal_set/suite.rs");

#[metabench::benchmark(
    LITERAL_SET,
    "literal_set",
    "dictionary",
    gungraun_setup = shared_literal_set_input
)]
fn dictionary(input: &'static LiteralSetInput) -> usize {
    let count = run_literal_set(black_box(input));
    assert_eq!(count, 1);
    black_box(count)
}

struct CompetitiveDictionaryInput {
    reference: regex::Regex,
    haystack: &'static str,
}

fn shared_competitive_dictionary_input() -> &'static CompetitiveDictionaryInput {
    static INPUT: OnceLock<CompetitiveDictionaryInput> = OnceLock::new();
    let input = shared_literal_set_input();
    INPUT.get_or_init(|| {
        let reference = regex::Regex::new(&literal_set_patterns().join("|"))
            .expect("competitive dictionary compiles");
        assert_eq!(
            reference.find_iter(&input.haystack).count(),
            run_literal_set(input)
        );
        CompetitiveDictionaryInput {
            reference,
            haystack: &input.haystack,
        }
    })
}

#[metabench::benchmark(
    LITERAL_SET_COMPETITIVE,
    "literal_set",
    "dictionary_competitive",
    gungraun_setup = shared_competitive_dictionary_input
)]
fn dictionary_competitive(input: &'static CompetitiveDictionaryInput) -> usize {
    let count = input.reference.find_iter(black_box(input.haystack)).count();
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
        })
        .bench_function(LITERAL_SET_COMPETITIVE.benchmark_name(), |bencher| {
            let input = shared_competitive_dictionary_input();
            bencher.iter(|| dictionary_competitive(input));
        });
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    benchmarks = [LITERAL_SET, LITERAL_SET_COMPETITIVE],
);
