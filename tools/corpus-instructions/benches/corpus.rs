use gungraun::prelude::*;
use regexity_corpus_instructions::Input;
use std::hint::black_box;

#[library_benchmark(setup = Input::setup)]
fn regexity(input: &'static Input) {
    black_box(black_box(input).run_regexity());
}

#[library_benchmark(setup = Input::setup)]
fn reference(input: &'static Input) {
    black_box(black_box(input).run_reference());
}

library_benchmark_group!(
    name = corpus,
    benchmarks = [regexity, reference]
);

main!(
    config = LibraryBenchmarkConfig::default()
        .pass_through_envs(["CORPUS_CASE", "CORPUS_HAYSTACK"])
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = corpus
);
