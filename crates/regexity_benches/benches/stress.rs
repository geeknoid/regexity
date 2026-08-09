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
use std::time::Duration;

use ::regexity::_private::LiteralSet;
use criterion::{BatchSize, BenchmarkId, Criterion};
#[path = "support/benchmark_case.rs"]
mod benchmark_case;

include!("support/gungraun_config.rs");
include!("support/instruction_label.rs");
const CASE_IDS: [&str; 29] = [
    "nested_unicode_repeat",
    "dense_lazy_suffix",
    "ambiguous_bounded_repeat",
    "credential_alternation",
    "nested_nullable_repeat",
    "alternating_unicode_classes",
    "nested_ascii_repeat",
    "ordered_overlapping_alternation",
    "optional_chain_failure",
    "greek_number_pairs",
    "combining_mark_runs",
    "unicode_casefold_repeat",
    "unicode_word_boundaries",
    "ambiguous_word_repeat",
    "colon_hex_structure",
    "nested_domain_loops",
    "bounded_lazy_log_prefix",
    "repeated_keyword_alternation",
    "capture_heavy_failure",
    "folded_header_loop",
    "nullable_ambiguity",
    "long_fixed_ascii",
    "escaped_field",
    "multiline_record",
    "negated_unicode_runs",
    "numeric_address",
    "shared_prefix_boundaries",
    "optional_separators",
    "captured_assignments",
];

mod first {
    include!("stress/suite.rs");
}
mod second {
    include!("stress/suite2.rs");
}
mod third {
    include!("stress/suite3.rs");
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

#[derive(Clone, Copy)]
struct RegexityInput {
    run: fn(&str) -> usize,
    haystack: &'static str,
    expected: usize,
    reps: usize,
}

fn setup_regexity(index: usize) -> RegexityInput {
    assert_ne!(index, LARGE_LITERAL_INDEX);
    let case = case(index);
    assert_eq!(CASE_IDS[index], benchmark_case::name(case.name));
    record_instruction_label("bench_regexity", CASE_IDS[index], case.name);
    let expected = regex::Regex::new(case.pattern)
        .unwrap()
        .find_iter(case.haystack)
        .count();
    assert_eq!((case.regexity)(case.haystack), expected, "{}", case.name);
    RegexityInput {
        run: case.regexity,
        haystack: case.haystack,
        expected,
        reps: reps(index),
    }
}

#[metabench::benchmark(STRESS_REGEXITY, "stress", "count")]
#[bench::nested_unicode_repeat(args = (0usize), setup = setup_regexity)]
#[bench::dense_lazy_suffix(args = (1usize), setup = setup_regexity)]
#[bench::ambiguous_bounded_repeat(args = (2usize), setup = setup_regexity)]
#[bench::credential_alternation(args = (3usize), setup = setup_regexity)]
#[bench::nested_nullable_repeat(args = (4usize), setup = setup_regexity)]
#[bench::alternating_unicode_classes(args = (5usize), setup = setup_regexity)]
#[bench::nested_ascii_repeat(args = (6usize), setup = setup_regexity)]
#[bench::ordered_overlapping_alternation(args = (7usize), setup = setup_regexity)]
#[bench::optional_chain_failure(args = (8usize), setup = setup_regexity)]
#[bench::greek_number_pairs(args = (9usize), setup = setup_regexity)]
#[bench::combining_mark_runs(args = (10usize), setup = setup_regexity)]
#[bench::unicode_casefold_repeat(args = (11usize), setup = setup_regexity)]
#[bench::unicode_word_boundaries(args = (12usize), setup = setup_regexity)]
#[bench::ambiguous_word_repeat(args = (13usize), setup = setup_regexity)]
#[bench::colon_hex_structure(args = (14usize), setup = setup_regexity)]
#[bench::nested_domain_loops(args = (15usize), setup = setup_regexity)]
#[bench::bounded_lazy_log_prefix(args = (16usize), setup = setup_regexity)]
#[bench::repeated_keyword_alternation(args = (17usize), setup = setup_regexity)]
#[bench::capture_heavy_failure(args = (18usize), setup = setup_regexity)]
#[bench::folded_header_loop(args = (19usize), setup = setup_regexity)]
#[bench::nullable_ambiguity(args = (20usize), setup = setup_regexity)]
#[bench::long_fixed_ascii(args = (21usize), setup = setup_regexity)]
#[bench::escaped_field(args = (22usize), setup = setup_regexity)]
#[bench::multiline_record(args = (23usize), setup = setup_regexity)]
#[bench::negated_unicode_runs(args = (24usize), setup = setup_regexity)]
#[bench::numeric_address(args = (25usize), setup = setup_regexity)]
#[bench::shared_prefix_boundaries(args = (26usize), setup = setup_regexity)]
#[bench::optional_separators(args = (27usize), setup = setup_regexity)]
#[bench::captured_assignments(args = (28usize), setup = setup_regexity)]
fn bench_regexity(input: RegexityInput) -> usize {
    let mut total = 0;
    for _ in 0..input.reps {
        total += (input.run)(black_box(input.haystack));
    }
    assert_eq!(total, input.expected * input.reps);
    black_box(total)
}

#[derive(Clone, Copy)]
struct ReferenceInput {
    regex: &'static regex::Regex,
    haystack: &'static str,
    expected: usize,
    reps: usize,
}

fn shared_stress_reference(index: usize, pattern: &str) -> &'static regex::Regex {
    static REFERENCES: OnceLock<Vec<OnceLock<regex::Regex>>> = OnceLock::new();
    benchmark_case::prepared(&REFERENCES, index, LARGE_LITERAL_INDEX + 1, || {
        regex::Regex::new(pattern).expect("competitive stress pattern compiles")
    })
}

fn setup_reference(index: usize) -> ReferenceInput {
    assert_ne!(index, LARGE_LITERAL_INDEX);
    let case = case(index);
    record_instruction_label(
        "bench_regex_crate",
        &format!("{}_competitive", CASE_IDS[index]),
        case.name,
    );
    let regex = shared_stress_reference(index, case.pattern);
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

#[metabench::benchmark(STRESS_REFERENCE, "stress", "count")]
#[bench::nested_unicode_repeat_competitive(args = (0usize), setup = setup_reference)]
#[bench::dense_lazy_suffix_competitive(args = (1usize), setup = setup_reference)]
#[bench::ambiguous_bounded_repeat_competitive(args = (2usize), setup = setup_reference)]
#[bench::credential_alternation_competitive(args = (3usize), setup = setup_reference)]
#[bench::nested_nullable_repeat_competitive(args = (4usize), setup = setup_reference)]
#[bench::alternating_unicode_classes_competitive(args = (5usize), setup = setup_reference)]
#[bench::nested_ascii_repeat_competitive(args = (6usize), setup = setup_reference)]
#[bench::ordered_overlapping_alternation_competitive(args = (7usize), setup = setup_reference)]
#[bench::optional_chain_failure_competitive(args = (8usize), setup = setup_reference)]
#[bench::greek_number_pairs_competitive(args = (9usize), setup = setup_reference)]
#[bench::combining_mark_runs_competitive(args = (10usize), setup = setup_reference)]
#[bench::unicode_casefold_repeat_competitive(args = (11usize), setup = setup_reference)]
#[bench::unicode_word_boundaries_competitive(args = (12usize), setup = setup_reference)]
#[bench::ambiguous_word_repeat_competitive(args = (13usize), setup = setup_reference)]
#[bench::colon_hex_structure_competitive(args = (14usize), setup = setup_reference)]
#[bench::nested_domain_loops_competitive(args = (15usize), setup = setup_reference)]
#[bench::bounded_lazy_log_prefix_competitive(args = (16usize), setup = setup_reference)]
#[bench::repeated_keyword_alternation_competitive(args = (17usize), setup = setup_reference)]
#[bench::capture_heavy_failure_competitive(args = (18usize), setup = setup_reference)]
#[bench::folded_header_loop_competitive(args = (19usize), setup = setup_reference)]
#[bench::nullable_ambiguity_competitive(args = (20usize), setup = setup_reference)]
#[bench::long_fixed_ascii_competitive(args = (21usize), setup = setup_reference)]
#[bench::escaped_field_competitive(args = (22usize), setup = setup_reference)]
#[bench::multiline_record_competitive(args = (23usize), setup = setup_reference)]
#[bench::negated_unicode_runs_competitive(args = (24usize), setup = setup_reference)]
#[bench::numeric_address_competitive(args = (25usize), setup = setup_reference)]
#[bench::shared_prefix_boundaries_competitive(args = (26usize), setup = setup_reference)]
#[bench::optional_separators_competitive(args = (27usize), setup = setup_reference)]
#[bench::captured_assignments_competitive(args = (28usize), setup = setup_reference)]
fn bench_regex_crate(input: ReferenceInput) -> usize {
    run_reference(&input)
}

#[derive(Clone, Copy)]
struct LiteralSetInput {
    set: &'static LiteralSet,
    haystack: &'static str,
    expected: usize,
}

fn setup_literal_set() -> LiteralSetInput {
    static SET: OnceLock<LiteralSet> = OnceLock::new();
    let patterns = large_literal_patterns();
    let references = patterns.iter().map(String::as_str).collect::<Vec<_>>();
    let haystack = large_literal_haystack();
    let expected = regex::Regex::new(large_literal_pattern())
        .unwrap()
        .find_iter(haystack)
        .count();
    let set = SET.get_or_init(|| LiteralSet::new(&references, false));
    assert_eq!(set.count(haystack.as_bytes()), expected);
    LiteralSetInput {
        set,
        haystack,
        expected,
    }
}

#[metabench::benchmark(STRESS_LITERAL_SET, "stress", "literal_dictionary")]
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
    let regex = shared_stress_reference(LARGE_LITERAL_INDEX, large_literal_pattern());
    let expected = regex.find_iter(haystack).count();
    ReferenceInput {
        regex,
        haystack,
        expected,
        reps: reps(LARGE_LITERAL_INDEX),
    }
}

#[metabench::benchmark(STRESS_LITERAL_REFERENCE, "stress", "literal_dictionary")]
#[bench::large_literal_set_competitive(setup = setup_literal_reference)]
fn regex_crate_literal_set(input: ReferenceInput) -> usize {
    run_reference(&input)
}

fn criterion_benchmarks(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group(STRESS_REGEXITY.group_name());
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));
    for (index, &case) in CASE_IDS.iter().enumerate().take(LARGE_LITERAL_INDEX) {
        group.bench_function(
            BenchmarkId::new(STRESS_REGEXITY.benchmark_name(), case),
            |bencher| {
                bencher.iter_batched(
                    || setup_regexity(index),
                    bench_regexity,
                    BatchSize::PerIteration,
                );
            },
        );
        group.bench_function(
            BenchmarkId::new(
                STRESS_REFERENCE.benchmark_name(),
                format!("{case}_competitive"),
            ),
            |bencher| {
                bencher.iter_batched(
                    || setup_reference(index),
                    bench_regex_crate,
                    BatchSize::PerIteration,
                );
            },
        );
    }
    group.bench_function(
        BenchmarkId::new(STRESS_LITERAL_SET.benchmark_name(), "large_literal_set"),
        |bencher| {
            bencher.iter_batched(
                setup_literal_set,
                regexity_literal_set,
                BatchSize::PerIteration,
            );
        },
    );
    group.bench_function(
        BenchmarkId::new(
            STRESS_LITERAL_REFERENCE.benchmark_name(),
            "large_literal_set_competitive",
        ),
        |bencher| {
            bencher.iter_batched(
                setup_literal_reference,
                regex_crate_literal_set,
                BatchSize::PerIteration,
            );
        },
    );
    group.finish();
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    groups = {
        STRESS {
            benchmarks = [
                STRESS_REGEXITY,
                STRESS_REFERENCE,
                STRESS_LITERAL_SET,
                STRESS_LITERAL_REFERENCE,
            ],
            gungraun_compare_by_id = true,
        },
    },
);
