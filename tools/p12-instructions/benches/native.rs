use gungraun::prelude::*;
use regexity_p12_instructions::{Input, compile, compile_setup};
use std::hint::black_box;

#[library_benchmark(setup = Input::setup)]
fn selected(input: &'static Input) -> usize {
    black_box(input).run_selected()
}

#[library_benchmark(setup = Input::setup)]
fn forced(input: &'static Input) -> usize {
    black_box(input).run_forced()
}

#[library_benchmark(setup = Input::setup)]
fn reference(input: &'static Input) -> usize {
    black_box(input).run_reference()
}

#[library_benchmark(setup = compile_setup)]
#[bench::codegen_selected(false)]
#[bench::codegen_forced(true)]
fn compilation(forced: bool) -> usize {
    compile(black_box(forced))
}

library_benchmark_group!(name = native, benchmarks = [selected, forced, reference, compilation]);

main!(
    config = LibraryBenchmarkConfig::default()
        .pass_through_envs(["P12_LENGTH", "P12_REGIME"])
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = native
);
