use gungraun::EntryPoint;
use gungraun::prelude::*;
use regexity_official_family_suite::{job_from_file, native::Input, native::measure, setup};

fn config() -> LibraryBenchmarkConfig {
    let job = job_from_file(&std::env::var("OFFICIAL_FAMILY_JOB").expect("OFFICIAL_FAMILY_JOB"));
    let symbol = if job.target == "pike_count_attribution" {
        if job.pointer_boundary {
            "regexity_bench_count_cps_measure_boundary"
        } else {
            "regexity_bench_count_measure_boundary"
        }
    } else {
        "regexity_official_family_measure_boundary"
    };
    let mut config = LibraryBenchmarkConfig::default();
    config
        .pass_through_envs([
            "OFFICIAL_FAMILY_JOB",
            "OFFICIAL_FAMILY_INPUT",
            "VALGRIND_LIB",
        ])
        .tool(gungraun::Callgrind::default().entry_point(EntryPoint::Custom(symbol.to_owned())));
    config
}

#[library_benchmark(setup = setup)]
fn original_cold(input: &'static Input) -> usize {
    measure(input)
}

library_benchmark_group!(name = family, benchmarks = original_cold);
main!(config = config(), library_benchmark_groups = family);
