use gungraun::prelude::*;
use regexity_sherlock_warmed::original;

#[library_benchmark(setup = original::warmed_regexity)]
fn regexity(input: original::RegexityInput) -> usize {
    original::bench_regexity(input)
}

#[library_benchmark(setup = original::warmed_reference)]
fn reference(input: original::ReferenceInput) -> usize {
    original::bench_regex_crate(input)
}

library_benchmark_group!(
    name = sherlock,
    compare_by_id = true,
    benchmarks = [regexity, reference]
);

main!(
    config = LibraryBenchmarkConfig::default()
        .env(
            "REGEXITY_ORIGINAL_SHERLOCK_INDEX",
            std::env::var("REGEXITY_ORIGINAL_SHERLOCK_INDEX")
                .expect("explicit original Sherlock case index"),
        )
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = sherlock
);
