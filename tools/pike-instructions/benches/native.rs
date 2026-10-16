use gungraun::prelude::*;
use regexity_pike_instructions::{Input, setup};
use std::hint::black_box;

fn selected_setup(slot: usize) -> &'static Input { setup(slot, "selected") }
fn nfa_setup(slot: usize) -> &'static Input { setup(slot, "nfa") }
fn cps_setup(slot: usize) -> &'static Input { setup(slot, "cps") }
fn count_cps_setup(slot: usize) -> &'static Input { setup(slot, "count-cps") }

#[library_benchmark(setup = selected_setup)]
#[bench::slot0(0)]
#[bench::slot1(1)]
#[bench::slot2(2)]
#[bench::slot3(3)]
#[bench::slot4(4)]
#[bench::slot5(5)]
#[bench::slot6(6)]
#[bench::slot7(7)]
fn native_selected(input: &'static Input) -> usize { black_box(input.run()) }

#[library_benchmark(setup = nfa_setup)]
#[bench::slot0(0)]
#[bench::slot1(1)]
#[bench::slot2(2)]
#[bench::slot3(3)]
#[bench::slot4(4)]
#[bench::slot5(5)]
#[bench::slot6(6)]
#[bench::slot7(7)]
fn native_nfa(input: &'static Input) -> usize { black_box(input.run()) }

#[library_benchmark(setup = cps_setup)]
#[bench::slot0(0)]
#[bench::slot1(1)]
#[bench::slot2(2)]
#[bench::slot3(3)]
#[bench::slot4(4)]
#[bench::slot5(5)]
#[bench::slot6(6)]
#[bench::slot7(7)]
fn native_cps(input: &'static Input) -> usize { black_box(input.run()) }

#[library_benchmark(setup = count_cps_setup)]
#[bench::slot0(0)]
#[bench::slot1(1)]
#[bench::slot2(2)]
#[bench::slot3(3)]
#[bench::slot4(4)]
#[bench::slot5(5)]
#[bench::slot6(6)]
#[bench::slot7(7)]
fn count_cps(input: &'static Input) -> usize { black_box(input.run()) }

#[library_benchmark(setup = selected_setup)]
#[bench::slot0(0)]
#[bench::slot1(1)]
#[bench::slot2(2)]
#[bench::slot3(3)]
#[bench::slot4(4)]
#[bench::slot5(5)]
#[bench::slot6(6)]
#[bench::slot7(7)]
fn native_reference(input: &'static Input) -> usize { black_box(input.run_reference()) }

library_benchmark_group!(name = native, benchmarks = [native_selected, native_nfa, native_cps, count_cps, native_reference]);
main!(
    config = LibraryBenchmarkConfig::default()
        .pass_through_env("PIKE_BATCH")
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = native
);
