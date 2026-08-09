#![allow(
    missing_docs,
    missing_debug_implementations,
    dead_code,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion};
include!("gungraun_config.rs");
include!("instruction_label.rs");
include!("codegen_cases.rs");

fn pascal(name: &str) -> String {
    name.split(['-', '_'])
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

struct Input {
    case: &'static CodegenCase,
    name: String,
}

fn setup(index: usize) -> Input {
    let _ = regexity_macros_impl::RegexBuilder::new("Warm", "warm").build();
    let case = &CODEGEN_CASES[index];
    record_instruction_label("codegen", &format!("cases_{index}"), case.name);
    Input {
        case,
        name: pascal(case.name),
    }
}

#[metabench::benchmark(CODEGEN, "compiler", "codegen")]
#[benches::cases(iter = 0..CODEGEN_CASES.len(), setup = setup)]
fn codegen(input: Input) -> proc_macro2::TokenStream {
    black_box(
        input
            .case
            .build(black_box(input.name))
            .unwrap_or_else(|error| panic!("{} failed: {error:?}", input.case.name)),
    )
}

fn criterion_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group(CODEGEN.group_name());
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for index in 0..CODEGEN_CASES.len() {
        group.bench_function(
            BenchmarkId::new(CODEGEN.benchmark_name(), format!("cases_{index}")),
            |bencher| bencher.iter_batched(|| setup(index), codegen, BatchSize::PerIteration),
        );
    }

    group.finish();
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    benchmarks = [CODEGEN],
);
