#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::expect_used,
    reason = "benchmark adapter"
)]

use std::env;
use std::ffi::OsString;
use std::process::{Command, Stdio};

use criterion::Criterion;
use gungraun::prelude::*;

fn command_arguments() -> (OsString, Vec<OsString>) {
    let executable =
        env::var_os("REGEXITY_GUNGRAUN_COMMAND").expect("benchmark command is not set");
    let arguments = env::var_os("REGEXITY_GUNGRAUN_ARGUMENTS")
        .filter(|arguments| !arguments.is_empty())
        .map_or_else(Vec::new, |arguments| {
            arguments
                .to_string_lossy()
                .split('\n')
                .map(OsString::from)
                .collect()
        });
    (executable, arguments)
}

#[binary_benchmark]
fn bench_command() -> gungraun::Command {
    let (executable, arguments) = command_arguments();
    let mut command = gungraun::Command::new(executable);
    command.args(arguments);
    command.build()
}

binary_benchmark_group!(
    name = command;
    benchmarks = bench_command
);

const COMMAND: metabench::BenchmarkIdentity = metabench::BenchmarkIdentity::__new(
    "command",
    "bench_command",
    "command",
    "bench_command",
    false,
);

fn criterion_benchmarks(criterion: &mut Criterion) {
    let (executable, arguments) = command_arguments();
    let mut command = Command::new(executable);
    command.args(arguments).stdout(Stdio::null());
    criterion
        .benchmark_group(COMMAND.group_name())
        .bench_function(COMMAND.benchmark_name(), |bencher| {
            bencher.iter(|| {
                let status = command.status().expect("run benchmark command");
                assert!(status.success(), "benchmark command failed: {status}");
            });
        });
}

// Keep whole-process measurement instead of profiling the command builder.
metabench::__metabench_main!(
    criterion = criterion_benchmarks,
    gungraun = { binary_benchmark_groups = command },
    identities = &[COMMAND],
    probes = &[],
);
