use gungraun::prelude::*;
use regexity_official_api_suite as original;

#[cfg(feature = "operation")]
fn setup() {
    eprintln!("API_SUITE_INPUT {}", original::input_certificate());
}

#[cfg(feature = "operation")]
#[library_benchmark(setup = setup)]
fn native(_input: ()) -> usize {
    original::run()
}

#[cfg(all(feature = "features", not(api_reference)))]
fn setup() -> original::NativeInput {
    let input = original::cold_native();
    eprintln!("API_SUITE_INPUT {}", original::input_certificate());
    input
}

#[cfg(all(feature = "features", api_reference))]
fn setup() -> &'static original::Input {
    let input = Box::leak(Box::new(original::cold()));
    eprintln!("API_SUITE_INPUT {}", original::input_certificate());
    input
}

#[cfg(all(not(feature = "operation"), not(feature = "features")))]
fn setup() -> original::Input {
    let input = original::cold();
    eprintln!("API_SUITE_INPUT {}", original::prepared_certificate(&input));
    input
}

#[cfg(all(feature = "features", not(api_reference)))]
#[library_benchmark(setup = setup)]
fn native(input: original::NativeInput) -> usize {
    original::run_native(input)
}

#[cfg(all(feature = "features", api_reference))]
#[library_benchmark(setup = setup)]
fn native(input: &'static original::Input) -> usize {
    original::run(input)
}

#[cfg(all(not(feature = "operation"), not(feature = "features")))]
#[library_benchmark(setup = setup)]
fn native(input: original::Input) -> usize {
    original::run(input)
}

library_benchmark_group!(name = official_api, benchmarks = native);
main!(
    config = LibraryBenchmarkConfig::default()
        .env(
            "API_SUITE_ENGINE",
            std::env::var("API_SUITE_ENGINE").expect("explicit engine")
        )
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = official_api
);
