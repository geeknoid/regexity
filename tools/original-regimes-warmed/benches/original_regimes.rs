use gungraun::prelude::*;
use regexity_original_regimes_warmed::{Input, run, warm};

fn warm_regexity() -> &'static Input {
    warm(true)
}

fn warm_reference() -> &'static Input {
    warm(false)
}

#[library_benchmark(setup = warm_regexity)]
fn regexity(input: &Input) -> usize {
    run(input, true)
}

#[library_benchmark(setup = warm_reference)]
fn reference(input: &Input) -> usize {
    run(input, false)
}

library_benchmark_group!(
    name = original_regimes,
    compare_by_id = true,
    benchmarks = [regexity, reference]
);

main!(
    config = LibraryBenchmarkConfig::default()
        .env(
            "REGEXITY_ORIGINAL_CASE",
            std::env::var("REGEXITY_ORIGINAL_CASE").expect("original case")
        )
        .env(
            "REGEXITY_ORIGINAL_SUITE",
            std::env::var("REGEXITY_ORIGINAL_SUITE").expect("original suite")
        )
        .env(
            "REGEXITY_ORIGINAL_REPETITIONS",
            std::env::var("REGEXITY_ORIGINAL_REPETITIONS").expect("original repetitions")
        )
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = original_regimes
);
