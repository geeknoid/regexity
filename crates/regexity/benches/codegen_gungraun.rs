#![allow(
    dead_code,
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;

use gungraun::prelude::*;

include!("gungraun_config.rs");
include!("instruction_label.rs");
include!("codegen_cases.rs");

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
    record_instruction_label("codegen", &format!("cases_{index}"), case.name);
    Input {
        case,
        name: pascal(case.name),
    }
}

#[library_benchmark]
#[benches::cases(iter = 0..CODEGEN_CASES.len(), setup = setup)]
fn codegen(input: Input) -> proc_macro2::TokenStream {
    black_box(
        input
            .case
            .build(black_box(input.name))
            .unwrap_or_else(|error| panic!("{} failed: {error:?}", input.case.name)),
    )
}

library_benchmark_group!(name = compiler, benchmarks = codegen);
main!(
    config = instruction_config(),
    library_benchmark_groups = compiler
);
