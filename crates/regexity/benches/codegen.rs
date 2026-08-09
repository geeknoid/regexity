#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion, criterion_group, criterion_main};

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

fn codegen(c: &mut Criterion) {
    let mut group = c.benchmark_group("codegen");
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for case in CODEGEN_CASES {
        group.bench_with_input(
            BenchmarkId::from_parameter(case.name),
            case,
            |bench, case| {
                bench.iter_batched(
                    || pascal(case.name),
                    |name| {
                        black_box(
                            case.build(black_box(name))
                                .unwrap_or_else(|error| panic!("{} failed: {error:?}", case.name)),
                        )
                    },
                    BatchSize::PerIteration,
                );
            },
        );
    }

    group.finish();
}

criterion_group!(benches, codegen);
criterion_main!(benches);
