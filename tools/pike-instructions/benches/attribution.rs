#![allow(dead_code, reason = "native source module retains its original CLI")]

use gungraun::prelude::*;
use std::{env, fs, hint::black_box};

#[path = "../../../crates/regexity/benches/pike_attribution.rs"]
mod original;

type Prepared = (original::NativeAction, original::NativeAction);

fn setup() -> &'static Prepared {
    let suite = env::var("PIKE_SUITE").expect("PIKE_SUITE");
    let name = env::var("PIKE_CASE").expect("PIKE_CASE");
    let (ours, reference, text, pattern) = original::native_case(&suite, &name);
    fs::write(env::var("PIKE_INPUT").expect("PIKE_INPUT"), text).expect("write native input");
    let actual = ours();
    let expected = reference();
    eprintln!("PIKE_PATTERN {pattern}");
    eprintln!("PIKE_PARITY actual={actual} expected={expected}");
    assert_eq!(actual, expected, "{suite}/{name}");
    ours();
    reference();
    Box::leak(Box::new((ours, reference)))
}

#[library_benchmark(setup = setup)]
fn selected(input: &'static Prepared) -> usize { black_box((black_box(&input.0))()) }

#[library_benchmark(setup = setup)]
fn reference(input: &'static Prepared) -> usize { black_box((black_box(&input.1))()) }

library_benchmark_group!(name = attribution, benchmarks = [selected, reference]);
main!(
    config = LibraryBenchmarkConfig::default()
        .pass_through_envs(["PIKE_SUITE", "PIKE_CASE", "PIKE_INPUT"])
        .tool(gungraun::Callgrind::default()),
    library_benchmark_groups = attribution
);
