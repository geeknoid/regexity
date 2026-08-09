#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::expect_used,
    reason = "benchmark adapter"
)]

use std::env;

use gungraun::prelude::*;

#[binary_benchmark]
fn bench_command() -> gungraun::Command {
    let executable =
        env::var_os("REGEXITY_GUNGRAUN_COMMAND").expect("benchmark command is not set");
    let mut command = gungraun::Command::new(executable);
    if let Some(arguments) =
        env::var_os("REGEXITY_GUNGRAUN_ARGUMENTS").filter(|arguments| !arguments.is_empty())
    {
        command.args(arguments.to_string_lossy().split('\n'));
    }
    command.build()
}

binary_benchmark_group!(
    name = command;
    benchmarks = bench_command
);

main!(binary_benchmark_groups = command);
