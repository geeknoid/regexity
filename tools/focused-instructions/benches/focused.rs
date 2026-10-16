use gungraun::prelude::*;
use regexity_focused_instructions::{Input, Operation};
use std::hint::black_box;

fn setup(operation: Operation) -> &'static Input {
    Input::setup(operation)
}

#[library_benchmark(setup = setup)]
#[bench::is_match(Operation::IsMatch)]
#[bench::find(Operation::Find)]
#[bench::captures(Operation::Captures)]
#[bench::count(Operation::Count)]
fn regexity(input: &'static Input) {
    black_box(input).run_regexity();
}

#[library_benchmark(setup = setup)]
#[bench::is_match(Operation::IsMatch)]
#[bench::find(Operation::Find)]
#[bench::captures(Operation::Captures)]
#[bench::count(Operation::Count)]
fn reference(input: &'static Input) {
    black_box(input).run_reference();
}

library_benchmark_group!(
    name = focused,
    compare_by_id = true,
    benchmarks = [regexity, reference]
);

main!(
    config = LibraryBenchmarkConfig::default()
        .pass_through_envs(["FOCUSED_HAYSTACK", "FOCUSED_ITERATIONS", "FOCUSED_SOURCE_CONTRACT"])
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = focused
);
