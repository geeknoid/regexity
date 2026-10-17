use gungraun::prelude::*;
use regexity_official_bounded::{Input, run, warm};

#[library_benchmark(setup = warm)]
fn native(input: Input) -> usize {
    run(input)
}

library_benchmark_group!(name = official, benchmarks = native);

main!(
    config = LibraryBenchmarkConfig::default()
        .env(
            "REGEXITY_OFFICIAL_CASE_INDEX",
            std::env::var("REGEXITY_OFFICIAL_CASE_INDEX").expect("explicit original case index"),
        )
        .env(
            "REGEXITY_OFFICIAL_ENGINE",
            std::env::var("REGEXITY_OFFICIAL_ENGINE").expect("explicit original engine"),
        )
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = official
);
