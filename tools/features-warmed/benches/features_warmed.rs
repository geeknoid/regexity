use gungraun::prelude::*;
use regexity_features_warmed::Input;
use std::hint::black_box;

fn setup(index: usize) -> &'static Input {
    Box::leak(Box::new(Input::setup(index)))
}

include!(concat!(env!("OUT_DIR"), "/benches.rs"));

library_benchmark_group!(
    name = features,
    compare_by_id = true,
    benchmarks = [baseline, reference]
);

main!(
    config = LibraryBenchmarkConfig::default().tool(gungraun::Callgrind::default()),
    library_benchmark_groups = features
);
