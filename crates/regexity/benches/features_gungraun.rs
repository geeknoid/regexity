#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    clippy::unreadable_literal,
    reason = "benchmark harness"
)]

use std::hint::black_box;

use gungraun::prelude::*;

include!("gungraun_config.rs");
include!("instruction_label.rs");
include!("features.rs");

struct FeatureInput {
    case: &'static Feature,
}

fn setup_feature(index: usize) -> FeatureInput {
    let case = &FEATURES[index];
    record_instruction_label("feature", &format!("features_{index}"), case.name);
    let _ = case.corpus.materialize();
    FeatureInput { case }
}

#[library_benchmark]
#[benches::features(iter = 0..FEATURES.len(), setup = setup_feature)]
fn feature(input: FeatureInput) -> usize {
    let mut result = 0;
    for _ in 0..input.case.reps {
        result = (input.case.run)(black_box(input.case.corpus));
        assert_eq!(result, input.case.expected);
    }
    black_box(result)
}

struct SetFeatureInput {
    case: &'static SetFeature,
}

fn setup_set_feature(index: usize) -> SetFeatureInput {
    let case = &SET_FEATURES[index];
    record_instruction_label("set_feature", &format!("sets_{index}"), case.name);
    let _ = case.corpus.text();
    SetFeatureInput { case }
}

#[library_benchmark]
#[benches::sets(iter = 0..SET_FEATURES.len(), setup = setup_set_feature)]
fn set_feature(input: SetFeatureInput) -> usize {
    let result = (input.case.run)(black_box(input.case.corpus.text()));
    assert_eq!(result, input.case.expected);
    black_box(result)
}

library_benchmark_group!(name = features, benchmarks = [feature, set_feature]);
main!(
    config = instruction_config(),
    library_benchmark_groups = features
);
