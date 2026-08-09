#![allow(
    missing_docs,
    missing_debug_implementations,
    dead_code,
    unreachable_pub,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::hint::black_box;
use std::sync::OnceLock;

use ::regexity::LiteralSet;
use gungraun::prelude::*;

include!("gungraun_config.rs");
include!("instruction_label.rs");

mod first {
    include!("stress_suite.rs");
}
mod second {
    include!("stress2_suite.rs");
}
mod third {
    include!("stress3_suite.rs");
}

const LARGE_LITERAL_INDEX: usize = first::CASES.len() + second::CASES.len() + third::CASES.len();

fn reps(index: usize) -> usize {
    match index {
        0 | 3 | 5 | 9 | 10 | 11 | 12 | 16 | 25 | LARGE_LITERAL_INDEX => 4,
        _ => 512,
    }
}

struct Case {
    name: &'static str,
    pattern: &'static str,
    haystack: &'static str,
    regexity: fn(&str) -> usize,
}

fn case(index: usize) -> Case {
    first::CASES
        .iter()
        .map(|case| Case {
            name: case.name,
            pattern: case.pattern,
            haystack: (case.haystack)(),
            regexity: case.regexity,
        })
        .chain(second::CASES.iter().map(|case| Case {
            name: case.name,
            pattern: case.pattern,
            haystack: (case.haystack)(),
            regexity: case.regexity,
        }))
        .chain(third::CASES.iter().map(|case| Case {
            name: case.name,
            pattern: case.pattern,
            haystack: (case.haystack)(),
            regexity: case.regexity,
        }))
        .nth(index)
        .unwrap_or_else(|| panic!("no stress case at index {index}"))
}

fn large_literal_patterns() -> &'static Vec<String> {
    static PATTERNS: OnceLock<Vec<String>> = OnceLock::new();
    PATTERNS.get_or_init(|| {
        (0..2_048)
            .map(|index| format!("stressword{index:04}suffix"))
            .collect()
    })
}

fn large_literal_pattern() -> &'static str {
    static PATTERN: OnceLock<String> = OnceLock::new();
    PATTERN
        .get_or_init(|| large_literal_patterns().join("|"))
        .as_str()
}

fn large_literal_haystack() -> &'static str {
    static HAYSTACK: OnceLock<String> = OnceLock::new();
    HAYSTACK
        .get_or_init(|| {
            let seed = "ordinary prose stressword1024suffix stressword2047suffiy \
                        stressword0001suffix more ordinary prose ";
            let mut text = String::with_capacity(64 * 1024 + seed.len());
            while text.len() < 64 * 1024 {
                text.push_str(seed);
            }
            text
        })
        .as_str()
}

struct RegexityInput {
    run: fn(&str) -> usize,
    haystack: &'static str,
    expected: usize,
    reps: usize,
}

fn setup_regexity(index: usize) -> RegexityInput {
    assert_ne!(index, LARGE_LITERAL_INDEX);
    let case = case(index);
    record_instruction_label("bench_regexity", &format!("cases_{index}"), case.name);
    let expected = regex::Regex::new(case.pattern)
        .unwrap()
        .find_iter(case.haystack)
        .count();
    RegexityInput {
        run: case.regexity,
        haystack: case.haystack,
        expected,
        reps: reps(index),
    }
}

#[library_benchmark]
#[benches::cases(iter = 0..LARGE_LITERAL_INDEX, setup = setup_regexity)]
fn bench_regexity(input: RegexityInput) -> usize {
    let mut total = 0;
    for _ in 0..input.reps {
        total += (input.run)(black_box(input.haystack));
    }
    assert_eq!(total, input.expected * input.reps);
    black_box(total)
}

struct ReferenceInput {
    regex: regex::Regex,
    haystack: &'static str,
    expected: usize,
    reps: usize,
}

fn setup_reference(index: usize) -> ReferenceInput {
    assert_ne!(index, LARGE_LITERAL_INDEX);
    let case = case(index);
    record_instruction_label("bench_regex_crate", &format!("cases_{index}"), case.name);
    let regex = regex::Regex::new(case.pattern).unwrap();
    let expected = regex.find_iter(case.haystack).count();
    ReferenceInput {
        regex,
        haystack: case.haystack,
        expected,
        reps: reps(index),
    }
}

fn run_reference(input: &ReferenceInput) -> usize {
    let mut total = 0;
    for _ in 0..input.reps {
        total += input.regex.find_iter(black_box(input.haystack)).count();
    }
    assert_eq!(total, input.expected * input.reps);
    black_box(total)
}

#[library_benchmark]
#[benches::cases(iter = 0..LARGE_LITERAL_INDEX, setup = setup_reference)]
fn bench_regex_crate(input: ReferenceInput) -> usize {
    run_reference(&input)
}

struct LiteralSetInput {
    set: LiteralSet,
    haystack: &'static str,
    expected: usize,
}

fn setup_literal_set() -> LiteralSetInput {
    let patterns = large_literal_patterns();
    let references = patterns.iter().map(String::as_str).collect::<Vec<_>>();
    let haystack = large_literal_haystack();
    let expected = regex::Regex::new(large_literal_pattern())
        .unwrap()
        .find_iter(haystack)
        .count();
    LiteralSetInput {
        set: LiteralSet::new(&references, false),
        haystack,
        expected,
    }
}

#[library_benchmark]
#[bench::large_literal_set(setup = setup_literal_set)]
fn regexity_literal_set(input: LiteralSetInput) -> usize {
    let mut total = 0;
    for _ in 0..reps(LARGE_LITERAL_INDEX) {
        total += input.set.count(black_box(input.haystack.as_bytes()));
    }
    assert_eq!(total, input.expected * reps(LARGE_LITERAL_INDEX));
    black_box(total)
}

fn setup_literal_reference() -> ReferenceInput {
    let haystack = large_literal_haystack();
    let regex = regex::Regex::new(large_literal_pattern()).unwrap();
    let expected = regex.find_iter(haystack).count();
    ReferenceInput {
        regex,
        haystack,
        expected,
        reps: reps(LARGE_LITERAL_INDEX),
    }
}

#[library_benchmark]
#[bench::large_literal_set(setup = setup_literal_reference)]
fn regex_crate_literal_set(input: ReferenceInput) -> usize {
    run_reference(&input)
}

library_benchmark_group!(
    name = stress,
    compare_by_id = true,
    benchmarks = [
        bench_regexity,
        bench_regex_crate,
        regexity_literal_set,
        regex_crate_literal_set
    ]
);

main!(
    config = instruction_config(),
    library_benchmark_groups = stress
);
