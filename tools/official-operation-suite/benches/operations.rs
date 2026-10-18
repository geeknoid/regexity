use gungraun::prelude::*;
use regexity_official_operation_suite::{Input, run, setup_native};

#[library_benchmark(setup = setup_native)]
fn native(input: Input) -> usize {
    run(input)
}

library_benchmark_group!(name = operations, benchmarks = native);

main!(
    config = LibraryBenchmarkConfig::default()
        .env(
            "REGEXITY_OPERATION_INDEX",
            std::env::var("REGEXITY_OPERATION_INDEX").expect("index")
        )
        .env(
            "REGEXITY_OPERATION_ENGINE",
            std::env::var("REGEXITY_OPERATION_ENGINE").expect("engine")
        )
        .env(
            "REGEXITY_OPERATION_INPUT",
            std::env::var("REGEXITY_OPERATION_INPUT").expect("input archive")
        )
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = operations
);
