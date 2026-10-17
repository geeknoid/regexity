use gungraun::prelude::*;
use regexity_stress_warmed::original;

#[library_benchmark(setup = original::original_regexity)]
fn regexity(input: original::RegexityInput) -> usize {
    original::bench_regexity(input)
}

#[library_benchmark(setup = original::original_reference)]
fn reference(input: original::ReferenceInput) -> usize {
    original::bench_regex_crate(input)
}

#[library_benchmark(setup = original::original_literal_regexity)]
fn literal_regexity(input: original::LiteralSetInput) -> usize {
    original::regexity_literal_set(input)
}

#[library_benchmark(setup = original::original_literal_reference)]
fn literal_reference(input: original::ReferenceInput) -> usize {
    original::regex_crate_literal_set(input)
}

library_benchmark_group!(
    name = stress,
    compare_by_id = true,
    benchmarks = [regexity, reference, literal_regexity, literal_reference]
);

main!(
    config = LibraryBenchmarkConfig::default()
        .env(
            "REGEXITY_ORIGINAL_STRESS_INDEX",
            std::env::var("REGEXITY_ORIGINAL_STRESS_INDEX")
                .expect("explicit original stress case index"),
        )
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = stress
);
