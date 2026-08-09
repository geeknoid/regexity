#![allow(
    missing_docs,
    missing_debug_implementations,
    dead_code,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;
use std::time::Duration;

use criterion::{BatchSize, BenchmarkId, Criterion};
include!("support/gungraun_config.rs");
include!("support/instruction_label.rs");
include!("codegen/cases.rs");
const CASE_IDS: [&str; 23] = [
    "literal",
    "email",
    "rfc3339",
    "ipv4",
    "apache_log",
    "unroll_64",
    "unroll_1000",
    "unroll_8",
    "mandatory_8",
    "mandatory_64",
    "mandatory_1000",
    "mandatory_open_64",
    "alt_16",
    "unicode_class",
    "deep_nest",
    "nested_groups",
    "class_heavy",
    "url",
    "set_pure_32",
    "set_literal_poor_32",
    "set_mixed_16",
    "set_wide_160",
    "set_routes_8",
];

fn pascal(name: &str) -> String {
    name.split(['-', '_'])
        .map(|word| {
            let mut characters = word.chars();
            match characters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
                None => String::new(),
            }
        })
        .collect()
}

struct Input {
    case: &'static CodegenCase,
    name: String,
}

fn setup(index: usize) -> Input {
    let _ = regexity_macros_impl::RegexBuilder::new("Warm", "warm").build();
    let case = &CODEGEN_CASES[index];
    record_instruction_label("codegen", CASE_IDS[index], case.name);
    Input {
        case,
        name: pascal(case.name),
    }
}

#[metabench::benchmark(CODEGEN, "compiler", "codegen")]
#[bench::literal(args = (0usize), setup = setup)]
#[bench::email(args = (1usize), setup = setup)]
#[bench::rfc3339(args = (2usize), setup = setup)]
#[bench::ipv4(args = (3usize), setup = setup)]
#[bench::apache_log(args = (4usize), setup = setup)]
#[bench::unroll_64(args = (5usize), setup = setup)]
#[bench::unroll_1000(args = (6usize), setup = setup)]
#[bench::unroll_8(args = (7usize), setup = setup)]
#[bench::mandatory_8(args = (8usize), setup = setup)]
#[bench::mandatory_64(args = (9usize), setup = setup)]
#[bench::mandatory_1000(args = (10usize), setup = setup)]
#[bench::mandatory_open_64(args = (11usize), setup = setup)]
#[bench::alt_16(args = (12usize), setup = setup)]
#[bench::unicode_class(args = (13usize), setup = setup)]
#[bench::deep_nest(args = (14usize), setup = setup)]
#[bench::nested_groups(args = (15usize), setup = setup)]
#[bench::class_heavy(args = (16usize), setup = setup)]
#[bench::url(args = (17usize), setup = setup)]
#[bench::set_pure_32(args = (18usize), setup = setup)]
#[bench::set_literal_poor_32(args = (19usize), setup = setup)]
#[bench::set_mixed_16(args = (20usize), setup = setup)]
#[bench::set_wide_160(args = (21usize), setup = setup)]
#[bench::set_routes_8(args = (22usize), setup = setup)]
fn codegen(input: Input) -> proc_macro2::TokenStream {
    black_box(
        input
            .case
            .build(black_box(input.name))
            .unwrap_or_else(|error| panic!("{} failed: {error:?}", input.case.name)),
    )
}

fn criterion_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group(CODEGEN.group_name());
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for (index, &case_id) in CASE_IDS.iter().enumerate() {
        group.bench_function(
            BenchmarkId::new(CODEGEN.benchmark_name(), case_id),
            |bencher| bencher.iter_batched(|| setup(index), codegen, BatchSize::PerIteration),
        );
    }

    group.finish();
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    benchmarks = [CODEGEN],
);
