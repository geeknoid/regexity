#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Criterion benchmark: our generated matchers vs the `regex` crate, counting all
//! matches of each "sherlock" pattern over the full haystack.

use std::sync::OnceLock;

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput};
#[path = "support/benchmark_case.rs"]
mod benchmark_case;
include!("support/gungraun_config.rs");
include!("support/instruction_label.rs");
include!("sherlock/suite.rs");
const CASE_IDS: [&str; 39] = [
    "name_sherlock",
    "name_holmes",
    "name_sherlock_holmes",
    "name_sherlock_casei",
    "name_holmes_casei",
    "name_sherlock_holmes_casei",
    "name_whitespace",
    "name_alt1",
    "name_alt2",
    "name_alt3",
    "name_alt3_casei",
    "name_alt4",
    "name_alt4_casei",
    "name_alt5",
    "name_alt5_casei",
    "no_match_uncommon",
    "no_match_common",
    "no_match_really_common",
    "the_lower",
    "the_upper",
    "the_casei",
    "everything_greedy",
    "everything_greedy_nl",
    "letters",
    "letters_upper",
    "letters_lower",
    "words",
    "before_holmes",
    "before_after_holmes",
    "holmes_cochar_watson",
    "quotes",
    "line_boundary_sherlock_holmes",
    "word_ending_n",
    "repeated_class_negation",
    "ing_suffix",
    "ing_suffix_limited_space",
    "quoted_span",
    "angle_span",
    "paren_span",
];

#[derive(Clone, Copy)]
struct RegexityInput {
    run: fn(&str) -> usize,
    expected: usize,
}

fn setup_regexity(index: usize) -> RegexityInput {
    let case = &BENCHES[index];
    assert_eq!(CASE_IDS[index], benchmark_case::name(case.name));
    record_instruction_label("regexity", CASE_IDS[index], case.name);
    assert_eq!((case.ours)(HAYSTACK), case.recorded);
    RegexityInput {
        run: case.ours,
        expected: case.recorded,
    }
}

#[metabench::benchmark(SHERLOCK_REGEXITY, "sherlock", "count")]
#[bench::name_sherlock(args = (0usize), setup = setup_regexity)]
#[bench::name_holmes(args = (1usize), setup = setup_regexity)]
#[bench::name_sherlock_holmes(args = (2usize), setup = setup_regexity)]
#[bench::name_sherlock_casei(args = (3usize), setup = setup_regexity)]
#[bench::name_holmes_casei(args = (4usize), setup = setup_regexity)]
#[bench::name_sherlock_holmes_casei(args = (5usize), setup = setup_regexity)]
#[bench::name_whitespace(args = (6usize), setup = setup_regexity)]
#[bench::name_alt1(args = (7usize), setup = setup_regexity)]
#[bench::name_alt2(args = (8usize), setup = setup_regexity)]
#[bench::name_alt3(args = (9usize), setup = setup_regexity)]
#[bench::name_alt3_casei(args = (10usize), setup = setup_regexity)]
#[bench::name_alt4(args = (11usize), setup = setup_regexity)]
#[bench::name_alt4_casei(args = (12usize), setup = setup_regexity)]
#[bench::name_alt5(args = (13usize), setup = setup_regexity)]
#[bench::name_alt5_casei(args = (14usize), setup = setup_regexity)]
#[bench::no_match_uncommon(args = (15usize), setup = setup_regexity)]
#[bench::no_match_common(args = (16usize), setup = setup_regexity)]
#[bench::no_match_really_common(args = (17usize), setup = setup_regexity)]
#[bench::the_lower(args = (18usize), setup = setup_regexity)]
#[bench::the_upper(args = (19usize), setup = setup_regexity)]
#[bench::the_casei(args = (20usize), setup = setup_regexity)]
#[bench::everything_greedy(args = (21usize), setup = setup_regexity)]
#[bench::everything_greedy_nl(args = (22usize), setup = setup_regexity)]
#[bench::letters(args = (23usize), setup = setup_regexity)]
#[bench::letters_upper(args = (24usize), setup = setup_regexity)]
#[bench::letters_lower(args = (25usize), setup = setup_regexity)]
#[bench::words(args = (26usize), setup = setup_regexity)]
#[bench::before_holmes(args = (27usize), setup = setup_regexity)]
#[bench::before_after_holmes(args = (28usize), setup = setup_regexity)]
#[bench::holmes_cochar_watson(args = (29usize), setup = setup_regexity)]
#[bench::quotes(args = (30usize), setup = setup_regexity)]
#[bench::line_boundary_sherlock_holmes(args = (31usize), setup = setup_regexity)]
#[bench::word_ending_n(args = (32usize), setup = setup_regexity)]
#[bench::repeated_class_negation(args = (33usize), setup = setup_regexity)]
#[bench::ing_suffix(args = (34usize), setup = setup_regexity)]
#[bench::ing_suffix_limited_space(args = (35usize), setup = setup_regexity)]
#[bench::quoted_span(args = (36usize), setup = setup_regexity)]
#[bench::angle_span(args = (37usize), setup = setup_regexity)]
#[bench::paren_span(args = (38usize), setup = setup_regexity)]
fn bench_regexity(input: RegexityInput) -> usize {
    let count = (input.run)(black_box(HAYSTACK));
    assert_eq!(count, input.expected);
    black_box(count)
}

#[derive(Clone, Copy)]
struct ReferenceInput {
    regex: &'static regex::Regex,
    expected: usize,
}

fn setup_reference(index: usize) -> ReferenceInput {
    static REFERENCES: OnceLock<Vec<OnceLock<regex::Regex>>> = OnceLock::new();
    let case = &BENCHES[index];
    record_instruction_label(
        "regex-crate",
        &format!("{}_competitive", CASE_IDS[index]),
        case.name,
    );
    ReferenceInput {
        regex: benchmark_case::prepared(&REFERENCES, index, BENCHES.len(), || {
            let reference = regex_for(case);
            assert_eq!(reference.find_iter(HAYSTACK).count(), case.recorded);
            reference
        }),
        expected: case.recorded,
    }
}

#[metabench::benchmark(SHERLOCK_REGEX, "sherlock", "count")]
#[bench::name_sherlock_competitive(args = (0usize), setup = setup_reference)]
#[bench::name_holmes_competitive(args = (1usize), setup = setup_reference)]
#[bench::name_sherlock_holmes_competitive(args = (2usize), setup = setup_reference)]
#[bench::name_sherlock_casei_competitive(args = (3usize), setup = setup_reference)]
#[bench::name_holmes_casei_competitive(args = (4usize), setup = setup_reference)]
#[bench::name_sherlock_holmes_casei_competitive(args = (5usize), setup = setup_reference)]
#[bench::name_whitespace_competitive(args = (6usize), setup = setup_reference)]
#[bench::name_alt1_competitive(args = (7usize), setup = setup_reference)]
#[bench::name_alt2_competitive(args = (8usize), setup = setup_reference)]
#[bench::name_alt3_competitive(args = (9usize), setup = setup_reference)]
#[bench::name_alt3_casei_competitive(args = (10usize), setup = setup_reference)]
#[bench::name_alt4_competitive(args = (11usize), setup = setup_reference)]
#[bench::name_alt4_casei_competitive(args = (12usize), setup = setup_reference)]
#[bench::name_alt5_competitive(args = (13usize), setup = setup_reference)]
#[bench::name_alt5_casei_competitive(args = (14usize), setup = setup_reference)]
#[bench::no_match_uncommon_competitive(args = (15usize), setup = setup_reference)]
#[bench::no_match_common_competitive(args = (16usize), setup = setup_reference)]
#[bench::no_match_really_common_competitive(args = (17usize), setup = setup_reference)]
#[bench::the_lower_competitive(args = (18usize), setup = setup_reference)]
#[bench::the_upper_competitive(args = (19usize), setup = setup_reference)]
#[bench::the_casei_competitive(args = (20usize), setup = setup_reference)]
#[bench::everything_greedy_competitive(args = (21usize), setup = setup_reference)]
#[bench::everything_greedy_nl_competitive(args = (22usize), setup = setup_reference)]
#[bench::letters_competitive(args = (23usize), setup = setup_reference)]
#[bench::letters_upper_competitive(args = (24usize), setup = setup_reference)]
#[bench::letters_lower_competitive(args = (25usize), setup = setup_reference)]
#[bench::words_competitive(args = (26usize), setup = setup_reference)]
#[bench::before_holmes_competitive(args = (27usize), setup = setup_reference)]
#[bench::before_after_holmes_competitive(args = (28usize), setup = setup_reference)]
#[bench::holmes_cochar_watson_competitive(args = (29usize), setup = setup_reference)]
#[bench::quotes_competitive(args = (30usize), setup = setup_reference)]
#[bench::line_boundary_sherlock_holmes_competitive(args = (31usize), setup = setup_reference)]
#[bench::word_ending_n_competitive(args = (32usize), setup = setup_reference)]
#[bench::repeated_class_negation_competitive(args = (33usize), setup = setup_reference)]
#[bench::ing_suffix_competitive(args = (34usize), setup = setup_reference)]
#[bench::ing_suffix_limited_space_competitive(args = (35usize), setup = setup_reference)]
#[bench::quoted_span_competitive(args = (36usize), setup = setup_reference)]
#[bench::angle_span_competitive(args = (37usize), setup = setup_reference)]
#[bench::paren_span_competitive(args = (38usize), setup = setup_reference)]
fn bench_regex_crate(input: ReferenceInput) -> usize {
    let count = input.regex.find_iter(black_box(HAYSTACK)).count();
    assert_eq!(count, input.expected);
    black_box(count)
}

fn criterion_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group(SHERLOCK_REGEXITY.group_name());
    group.throughput(Throughput::Bytes(HAYSTACK.len() as u64));
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for (index, &case_id) in CASE_IDS.iter().enumerate() {
        let regexity = setup_regexity(index);
        group.bench_function(
            BenchmarkId::new(SHERLOCK_REGEXITY.benchmark_name(), case_id),
            |bencher| bencher.iter(|| bench_regexity(regexity)),
        );
        let reference = setup_reference(index);
        group.bench_function(
            BenchmarkId::new(
                SHERLOCK_REGEX.benchmark_name(),
                format!("{case_id}_competitive"),
            ),
            |bencher| bencher.iter(|| bench_regex_crate(reference)),
        );
    }

    group.finish();
}

metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    groups = {
        SHERLOCK {
            benchmarks = [SHERLOCK_REGEXITY, SHERLOCK_REGEX],
            gungraun_compare_by_id = true,
        },
    },
);
