use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput};
include!("feature_cases.rs");
include!("gungraun_config.rs");
include!("instruction_label.rs");

#[derive(Clone, Copy)]
struct FeatureInput {
    case: &'static Feature,
}

fn setup_feature(index: usize) -> FeatureInput {
    let case = &FEATURES[index];
    record_instruction_label("feature", &format!("cases_{index}"), case.name);
    let _ = case.corpus.materialize();
    FeatureInput { case }
}

#[metabench::benchmark(FEATURE, "features", "feature")]
#[benches::cases(iter = 0..FEATURES.len(), setup = setup_feature)]
fn feature(input: FeatureInput) -> usize {
    let mut result = 0;
    for _ in 0..input.case.reps {
        result = (input.case.run)(black_box(input.case.corpus));
        assert_eq!(result, input.case.expected);
    }
    black_box(result)
}

#[derive(Clone, Copy)]
struct SetFeatureInput {
    case: &'static SetFeature,
}

fn setup_set_feature(index: usize) -> SetFeatureInput {
    let case = &SET_FEATURES[index];
    record_instruction_label("set", &format!("cases_{index}"), case.name);
    let _ = case.corpus.text();
    SetFeatureInput { case }
}

#[metabench::benchmark(SET_FEATURE, "features", "set")]
#[benches::cases(iter = 0..SET_FEATURES.len(), setup = setup_set_feature)]
fn set_feature(input: SetFeatureInput) -> usize {
    let result = (input.case.run)(black_box(input.case.corpus.text()));
    assert_eq!(result, input.case.expected);
    black_box(result)
}

fn criterion_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group(FEATURE.group_name());
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for index in 0..FEATURES.len() {
        let input = setup_feature(index);
        group.throughput(Throughput::Bytes(
            input.case.corpus.bytes().len() as u64 * input.case.reps as u64,
        ));
        group.bench_function(
            BenchmarkId::new(FEATURE.benchmark_name(), format!("cases_{index}")),
            |bencher| bencher.iter(|| feature(input)),
        );
    }

    for index in 0..SET_FEATURES.len() {
        let input = setup_set_feature(index);
        group.throughput(Throughput::Bytes(input.case.corpus.text().len() as u64));
        group.bench_function(
            BenchmarkId::new(SET_FEATURE.benchmark_name(), format!("cases_{index}")),
            |bencher| bencher.iter(|| set_feature(input)),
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
        FEATURES {
            benchmarks = [FEATURE, SET_FEATURE],
        },
    },
);
