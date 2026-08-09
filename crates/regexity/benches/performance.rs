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
//! Unified Criterion and Gungraun scenarios versus the `regex` crate.
//!
//! `scripts/perf_report.rs` requests the registry by setting
//! `REGEXITY_LIST_SCENARIOS=1` and selecting Criterion. This keeps metabench's
//! command line reserved for engine selection and forwarding.

use std::env;

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, Throughput};
#[path = "corpus/mod.rs"]
mod corpus;

include!("performance/customer_suite.rs");
include!("performance/gungraun_config.rs");
include!("performance/instruction_label.rs");
const CASE_IDS: [&str; 63] = [
    "redact_stream_100",
    "redact_stream_10k",
    "redact_stream_400k",
    "log_extract_short",
    "log_extract_long",
    "validate_email_accept",
    "validate_email_reject",
    "validate_uuid_accept",
    "validate_uuid_reject",
    "validate_url_accept",
    "tokenise_short",
    "tokenise_long",
    "template_short",
    "template_long",
    "split_short",
    "split_long",
    "route_hit",
    "route_miss",
    "corpus_01_literal_sherlock_en",
    "corpus_01_literal_sherlock_casei_en",
    "corpus_01_literal_sherlock_ru",
    "corpus_01_literal_sherlock_casei_ru",
    "corpus_01_literal_sherlock_zh",
    "corpus_02_literal_alternate_sherlock_en",
    "corpus_02_literal_alternate_sherlock_casei_en",
    "corpus_02_literal_alternate_sherlock_ru",
    "corpus_02_literal_alternate_sherlock_casei_ru",
    "corpus_02_literal_alternate_sherlock_zh",
    "corpus_03_date_ascii",
    "corpus_03_date_unicode",
    "corpus_04_ruff_noqa_real",
    "corpus_04_ruff_noqa_tweaked",
    "corpus_05_lexer_veryl_single",
    "corpus_06_cloud_flare_redos_original",
    "corpus_06_cloud_flare_redos_simplified_short",
    "corpus_06_cloud_flare_redos_simplified_long",
    "corpus_07_unicode_character_data_parse_line",
    "corpus_08_words_all_english",
    "corpus_08_words_all_russian",
    "corpus_08_words_long_english",
    "corpus_08_words_long_russian",
    "corpus_09_aws_keys_full",
    "corpus_09_aws_keys_quick",
    "corpus_10_bounded_repeat_letters_en",
    "corpus_10_bounded_repeat_letters_ru",
    "corpus_10_bounded_repeat_context",
    "corpus_10_bounded_repeat_capitals",
    "corpus_11_unstructured_to_json_extract",
    "corpus_12_dictionary_single",
    "corpus_13_noseyparker_single",
    "corpus_14_quadratic_1x",
    "corpus_14_quadratic_2x",
    "corpus_14_quadratic_10x",
    "corpus_15_end_anchored_class_suffix_256",
    "corpus_15_end_anchored_class_suffix_4k",
    "corpus_15_end_anchored_class_suffix_64k",
    "corpus_15_end_anchored_nul_pairs_256",
    "corpus_15_end_anchored_nul_pairs_4k",
    "corpus_15_end_anchored_nul_pairs_64k",
    "corpus_15_end_anchored_extension_filter_256",
    "corpus_15_end_anchored_extension_filter_4k",
    "corpus_15_end_anchored_extension_filter_64k",
    "corpus_15_candidate_dense_ideos_build",
];

fn all_scenarios() -> &'static [&'static Scenario] {
    static ALL: OnceLock<Vec<&'static Scenario>> = OnceLock::new();
    ALL.get_or_init(|| SCENARIOS.iter().chain(corpus::SCENARIOS.iter()).collect())
}

fn comparison_scenarios() -> &'static [(&'static Scenario, &'static ComparisonScenario)] {
    static PAIRED: OnceLock<Vec<(&'static Scenario, &'static ComparisonScenario)>> =
        OnceLock::new();
    PAIRED.get_or_init(|| {
        all_scenarios()
            .iter()
            .copied()
            .zip(
                CUSTOMER_COMPARISON_SCENARIOS
                    .iter()
                    .chain(corpus::COMPARISON_SCENARIOS.iter()),
            )
            .map(|(scenario, comparison)| {
                assert_eq!(
                    scenario.name, comparison.name,
                    "SCENARIOS/COMPARISON_SCENARIOS order drifted"
                );
                (scenario, comparison)
            })
            .collect()
    })
}

fn comparison_for(name: &str) -> Option<&'static ComparisonScenario> {
    comparison_scenarios()
        .iter()
        .find(|(scenario, _)| scenario.name == name)
        .map(|(_, comparison)| *comparison)
}

#[derive(Clone, Copy)]
struct Prepared {
    run: fn(&str) -> usize,
    input: &'static str,
    expected: usize,
}

fn prepare(index: usize, regexity: bool) -> Prepared {
    let scenario = all_scenarios()[index];
    let function = if regexity { "regexity" } else { "regex-crate" };
    record_instruction_label(
        function,
        &if regexity {
            CASE_IDS[index].to_owned()
        } else {
            format!("{}_competitive", CASE_IDS[index])
        },
        scenario.name,
    );
    let input = (scenario.input)();
    let ours = (scenario.ours)(input);
    let theirs = (scenario.theirs)(input);
    assert_eq!(ours, theirs, "{} disagrees with regex", scenario.name);
    if let Some((_, expected)) = corpus::EXPECTED_COUNTS
        .iter()
        .find(|(name, _)| *name == scenario.name)
    {
        assert_eq!(
            ours, *expected,
            "{} disagrees with its recorded answer",
            scenario.name
        );
    }
    Prepared {
        run: if regexity {
            scenario.ours
        } else {
            scenario.theirs
        },
        input,
        expected: ours,
    }
}

fn setup_regexity(index: usize) -> Prepared {
    prepare(index, true)
}

fn setup_reference(index: usize) -> Prepared {
    prepare(index, false)
}

fn setup_comparison(index: usize, engine: &str, arm: EngineArm) -> Prepared {
    let scenario = all_scenarios()[index];
    record_instruction_label(engine, CASE_IDS[index], scenario.name);
    let EngineArm::Supported(run) = arm else {
        panic!("{} is unsupported for {engine}", scenario.name);
    };
    let input = (scenario.input)();
    let expected = (scenario.ours)(input);
    let actual = run(input);
    assert_eq!(
        actual, expected,
        "{}: {engine} disagrees: {engine}={actual} regexity={expected}",
        scenario.name
    );
    Prepared {
        run,
        input,
        expected,
    }
}

fn setup_pcre2(index: usize) -> Prepared {
    let scenario = all_scenarios()[index];
    let comparison = comparison_for(scenario.name).unwrap();
    setup_comparison(index, "pcre2", comparison.pcre2)
}

#[cfg(have_re2)]
fn setup_re2(index: usize) -> Prepared {
    let scenario = all_scenarios()[index];
    let comparison = comparison_for(scenario.name).unwrap();
    setup_comparison(index, "re2", comparison.re2)
}

#[metabench::benchmark(PERFORMANCE_REGEXITY, "performance", "workload")]
#[bench::redact_stream_100(args = (0usize), setup = setup_regexity)]
#[bench::redact_stream_10k(args = (1usize), setup = setup_regexity)]
#[bench::redact_stream_400k(args = (2usize), setup = setup_regexity)]
#[bench::log_extract_short(args = (3usize), setup = setup_regexity)]
#[bench::log_extract_long(args = (4usize), setup = setup_regexity)]
#[bench::validate_email_accept(args = (5usize), setup = setup_regexity)]
#[bench::validate_email_reject(args = (6usize), setup = setup_regexity)]
#[bench::validate_uuid_accept(args = (7usize), setup = setup_regexity)]
#[bench::validate_uuid_reject(args = (8usize), setup = setup_regexity)]
#[bench::validate_url_accept(args = (9usize), setup = setup_regexity)]
#[bench::tokenise_short(args = (10usize), setup = setup_regexity)]
#[bench::tokenise_long(args = (11usize), setup = setup_regexity)]
#[bench::template_short(args = (12usize), setup = setup_regexity)]
#[bench::template_long(args = (13usize), setup = setup_regexity)]
#[bench::split_short(args = (14usize), setup = setup_regexity)]
#[bench::split_long(args = (15usize), setup = setup_regexity)]
#[bench::route_hit(args = (16usize), setup = setup_regexity)]
#[bench::route_miss(args = (17usize), setup = setup_regexity)]
#[bench::corpus_01_literal_sherlock_en(args = (18usize), setup = setup_regexity)]
#[bench::corpus_01_literal_sherlock_casei_en(args = (19usize), setup = setup_regexity)]
#[bench::corpus_01_literal_sherlock_ru(args = (20usize), setup = setup_regexity)]
#[bench::corpus_01_literal_sherlock_casei_ru(args = (21usize), setup = setup_regexity)]
#[bench::corpus_01_literal_sherlock_zh(args = (22usize), setup = setup_regexity)]
#[bench::corpus_02_literal_alternate_sherlock_en(args = (23usize), setup = setup_regexity)]
#[bench::corpus_02_literal_alternate_sherlock_casei_en(args = (24usize), setup = setup_regexity)]
#[bench::corpus_02_literal_alternate_sherlock_ru(args = (25usize), setup = setup_regexity)]
#[bench::corpus_02_literal_alternate_sherlock_casei_ru(args = (26usize), setup = setup_regexity)]
#[bench::corpus_02_literal_alternate_sherlock_zh(args = (27usize), setup = setup_regexity)]
#[bench::corpus_03_date_ascii(args = (28usize), setup = setup_regexity)]
#[bench::corpus_03_date_unicode(args = (29usize), setup = setup_regexity)]
#[bench::corpus_04_ruff_noqa_real(args = (30usize), setup = setup_regexity)]
#[bench::corpus_04_ruff_noqa_tweaked(args = (31usize), setup = setup_regexity)]
#[bench::corpus_05_lexer_veryl_single(args = (32usize), setup = setup_regexity)]
#[bench::corpus_06_cloud_flare_redos_original(args = (33usize), setup = setup_regexity)]
#[bench::corpus_06_cloud_flare_redos_simplified_short(args = (34usize), setup = setup_regexity)]
#[bench::corpus_06_cloud_flare_redos_simplified_long(args = (35usize), setup = setup_regexity)]
#[bench::corpus_07_unicode_character_data_parse_line(args = (36usize), setup = setup_regexity)]
#[bench::corpus_08_words_all_english(args = (37usize), setup = setup_regexity)]
#[bench::corpus_08_words_all_russian(args = (38usize), setup = setup_regexity)]
#[bench::corpus_08_words_long_english(args = (39usize), setup = setup_regexity)]
#[bench::corpus_08_words_long_russian(args = (40usize), setup = setup_regexity)]
#[bench::corpus_09_aws_keys_full(args = (41usize), setup = setup_regexity)]
#[bench::corpus_09_aws_keys_quick(args = (42usize), setup = setup_regexity)]
#[bench::corpus_10_bounded_repeat_letters_en(args = (43usize), setup = setup_regexity)]
#[bench::corpus_10_bounded_repeat_letters_ru(args = (44usize), setup = setup_regexity)]
#[bench::corpus_10_bounded_repeat_context(args = (45usize), setup = setup_regexity)]
#[bench::corpus_10_bounded_repeat_capitals(args = (46usize), setup = setup_regexity)]
#[bench::corpus_11_unstructured_to_json_extract(args = (47usize), setup = setup_regexity)]
#[bench::corpus_12_dictionary_single(args = (48usize), setup = setup_regexity)]
#[bench::corpus_13_noseyparker_single(args = (49usize), setup = setup_regexity)]
#[bench::corpus_14_quadratic_1x(args = (50usize), setup = setup_regexity)]
#[bench::corpus_14_quadratic_2x(args = (51usize), setup = setup_regexity)]
#[bench::corpus_14_quadratic_10x(args = (52usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_class_suffix_256(args = (53usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_class_suffix_4k(args = (54usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_class_suffix_64k(args = (55usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_nul_pairs_256(args = (56usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_nul_pairs_4k(args = (57usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_nul_pairs_64k(args = (58usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_extension_filter_256(args = (59usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_extension_filter_4k(args = (60usize), setup = setup_regexity)]
#[bench::corpus_15_end_anchored_extension_filter_64k(args = (61usize), setup = setup_regexity)]
#[bench::corpus_15_candidate_dense_ideos_build(args = (62usize), setup = setup_regexity)]
fn bench_regexity(input: Prepared) -> usize {
    let count = (input.run)(black_box(input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

#[metabench::benchmark(PERFORMANCE_REGEX, "performance", "workload")]
#[bench::redact_stream_100_competitive(args = (0usize), setup = setup_reference)]
#[bench::redact_stream_10k_competitive(args = (1usize), setup = setup_reference)]
#[bench::redact_stream_400k_competitive(args = (2usize), setup = setup_reference)]
#[bench::log_extract_short_competitive(args = (3usize), setup = setup_reference)]
#[bench::log_extract_long_competitive(args = (4usize), setup = setup_reference)]
#[bench::validate_email_accept_competitive(args = (5usize), setup = setup_reference)]
#[bench::validate_email_reject_competitive(args = (6usize), setup = setup_reference)]
#[bench::validate_uuid_accept_competitive(args = (7usize), setup = setup_reference)]
#[bench::validate_uuid_reject_competitive(args = (8usize), setup = setup_reference)]
#[bench::validate_url_accept_competitive(args = (9usize), setup = setup_reference)]
#[bench::tokenise_short_competitive(args = (10usize), setup = setup_reference)]
#[bench::tokenise_long_competitive(args = (11usize), setup = setup_reference)]
#[bench::template_short_competitive(args = (12usize), setup = setup_reference)]
#[bench::template_long_competitive(args = (13usize), setup = setup_reference)]
#[bench::split_short_competitive(args = (14usize), setup = setup_reference)]
#[bench::split_long_competitive(args = (15usize), setup = setup_reference)]
#[bench::route_hit_competitive(args = (16usize), setup = setup_reference)]
#[bench::route_miss_competitive(args = (17usize), setup = setup_reference)]
#[bench::corpus_01_literal_sherlock_en_competitive(args = (18usize), setup = setup_reference)]
#[bench::corpus_01_literal_sherlock_casei_en_competitive(args = (19usize), setup = setup_reference)]
#[bench::corpus_01_literal_sherlock_ru_competitive(args = (20usize), setup = setup_reference)]
#[bench::corpus_01_literal_sherlock_casei_ru_competitive(args = (21usize), setup = setup_reference)]
#[bench::corpus_01_literal_sherlock_zh_competitive(args = (22usize), setup = setup_reference)]
#[bench::corpus_02_literal_alternate_sherlock_en_competitive(args = (23usize), setup = setup_reference)]
#[bench::corpus_02_literal_alternate_sherlock_casei_en_competitive(args = (24usize), setup = setup_reference)]
#[bench::corpus_02_literal_alternate_sherlock_ru_competitive(args = (25usize), setup = setup_reference)]
#[bench::corpus_02_literal_alternate_sherlock_casei_ru_competitive(args = (26usize), setup = setup_reference)]
#[bench::corpus_02_literal_alternate_sherlock_zh_competitive(args = (27usize), setup = setup_reference)]
#[bench::corpus_03_date_ascii_competitive(args = (28usize), setup = setup_reference)]
#[bench::corpus_03_date_unicode_competitive(args = (29usize), setup = setup_reference)]
#[bench::corpus_04_ruff_noqa_real_competitive(args = (30usize), setup = setup_reference)]
#[bench::corpus_04_ruff_noqa_tweaked_competitive(args = (31usize), setup = setup_reference)]
#[bench::corpus_05_lexer_veryl_single_competitive(args = (32usize), setup = setup_reference)]
#[bench::corpus_06_cloud_flare_redos_original_competitive(args = (33usize), setup = setup_reference)]
#[bench::corpus_06_cloud_flare_redos_simplified_short_competitive(args = (34usize), setup = setup_reference)]
#[bench::corpus_06_cloud_flare_redos_simplified_long_competitive(args = (35usize), setup = setup_reference)]
#[bench::corpus_07_unicode_character_data_parse_line_competitive(args = (36usize), setup = setup_reference)]
#[bench::corpus_08_words_all_english_competitive(args = (37usize), setup = setup_reference)]
#[bench::corpus_08_words_all_russian_competitive(args = (38usize), setup = setup_reference)]
#[bench::corpus_08_words_long_english_competitive(args = (39usize), setup = setup_reference)]
#[bench::corpus_08_words_long_russian_competitive(args = (40usize), setup = setup_reference)]
#[bench::corpus_09_aws_keys_full_competitive(args = (41usize), setup = setup_reference)]
#[bench::corpus_09_aws_keys_quick_competitive(args = (42usize), setup = setup_reference)]
#[bench::corpus_10_bounded_repeat_letters_en_competitive(args = (43usize), setup = setup_reference)]
#[bench::corpus_10_bounded_repeat_letters_ru_competitive(args = (44usize), setup = setup_reference)]
#[bench::corpus_10_bounded_repeat_context_competitive(args = (45usize), setup = setup_reference)]
#[bench::corpus_10_bounded_repeat_capitals_competitive(args = (46usize), setup = setup_reference)]
#[bench::corpus_11_unstructured_to_json_extract_competitive(args = (47usize), setup = setup_reference)]
#[bench::corpus_12_dictionary_single_competitive(args = (48usize), setup = setup_reference)]
#[bench::corpus_13_noseyparker_single_competitive(args = (49usize), setup = setup_reference)]
#[bench::corpus_14_quadratic_1x_competitive(args = (50usize), setup = setup_reference)]
#[bench::corpus_14_quadratic_2x_competitive(args = (51usize), setup = setup_reference)]
#[bench::corpus_14_quadratic_10x_competitive(args = (52usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_class_suffix_256_competitive(args = (53usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_class_suffix_4k_competitive(args = (54usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_class_suffix_64k_competitive(args = (55usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_nul_pairs_256_competitive(args = (56usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_nul_pairs_4k_competitive(args = (57usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_nul_pairs_64k_competitive(args = (58usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_extension_filter_256_competitive(args = (59usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_extension_filter_4k_competitive(args = (60usize), setup = setup_reference)]
#[bench::corpus_15_end_anchored_extension_filter_64k_competitive(args = (61usize), setup = setup_reference)]
#[bench::corpus_15_candidate_dense_ideos_build_competitive(args = (62usize), setup = setup_reference)]
fn bench_regex_crate(input: Prepared) -> usize {
    let count = (input.run)(black_box(input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

fn setup_binary() -> &'static [u8] {
    let input = binary_haystack();
    let expected = bytes_ours(input);
    assert_eq!(expected, bytes_theirs(input));
    assert_eq!(expected, bytes_pcre2(input));
    #[cfg(have_re2)]
    assert_eq!(expected, bytes_re2(input));
    input
}

#[metabench::benchmark(PERFORMANCE_PCRE2, "performance", "pcre2")]
#[bench::redact_stream_100(args = (0usize), setup = setup_pcre2)]
#[bench::redact_stream_10k(args = (1usize), setup = setup_pcre2)]
#[bench::redact_stream_400k(args = (2usize), setup = setup_pcre2)]
#[bench::log_extract_short(args = (3usize), setup = setup_pcre2)]
#[bench::log_extract_long(args = (4usize), setup = setup_pcre2)]
#[bench::validate_email_accept(args = (5usize), setup = setup_pcre2)]
#[bench::validate_email_reject(args = (6usize), setup = setup_pcre2)]
#[bench::validate_uuid_accept(args = (7usize), setup = setup_pcre2)]
#[bench::validate_uuid_reject(args = (8usize), setup = setup_pcre2)]
#[bench::validate_url_accept(args = (9usize), setup = setup_pcre2)]
#[bench::tokenise_short(args = (10usize), setup = setup_pcre2)]
#[bench::tokenise_long(args = (11usize), setup = setup_pcre2)]
#[bench::template_short(args = (12usize), setup = setup_pcre2)]
#[bench::template_long(args = (13usize), setup = setup_pcre2)]
#[bench::split_short(args = (14usize), setup = setup_pcre2)]
#[bench::split_long(args = (15usize), setup = setup_pcre2)]
#[bench::corpus_01_literal_sherlock_en(args = (18usize), setup = setup_pcre2)]
#[bench::corpus_01_literal_sherlock_casei_en(args = (19usize), setup = setup_pcre2)]
#[bench::corpus_01_literal_sherlock_ru(args = (20usize), setup = setup_pcre2)]
#[bench::corpus_01_literal_sherlock_casei_ru(args = (21usize), setup = setup_pcre2)]
#[bench::corpus_01_literal_sherlock_zh(args = (22usize), setup = setup_pcre2)]
#[bench::corpus_02_literal_alternate_sherlock_en(args = (23usize), setup = setup_pcre2)]
#[bench::corpus_02_literal_alternate_sherlock_casei_en(args = (24usize), setup = setup_pcre2)]
#[bench::corpus_02_literal_alternate_sherlock_ru(args = (25usize), setup = setup_pcre2)]
#[bench::corpus_02_literal_alternate_sherlock_casei_ru(args = (26usize), setup = setup_pcre2)]
#[bench::corpus_02_literal_alternate_sherlock_zh(args = (27usize), setup = setup_pcre2)]
#[bench::corpus_03_date_ascii(args = (28usize), setup = setup_pcre2)]
#[bench::corpus_03_date_unicode(args = (29usize), setup = setup_pcre2)]
#[bench::corpus_04_ruff_noqa_real(args = (30usize), setup = setup_pcre2)]
#[bench::corpus_04_ruff_noqa_tweaked(args = (31usize), setup = setup_pcre2)]
#[bench::corpus_05_lexer_veryl_single(args = (32usize), setup = setup_pcre2)]
#[bench::corpus_06_cloud_flare_redos_original(args = (33usize), setup = setup_pcre2)]
#[bench::corpus_06_cloud_flare_redos_simplified_short(args = (34usize), setup = setup_pcre2)]
#[bench::corpus_06_cloud_flare_redos_simplified_long(args = (35usize), setup = setup_pcre2)]
#[bench::corpus_07_unicode_character_data_parse_line(args = (36usize), setup = setup_pcre2)]
#[bench::corpus_08_words_all_english(args = (37usize), setup = setup_pcre2)]
#[bench::corpus_08_words_all_russian(args = (38usize), setup = setup_pcre2)]
#[bench::corpus_08_words_long_english(args = (39usize), setup = setup_pcre2)]
#[bench::corpus_08_words_long_russian(args = (40usize), setup = setup_pcre2)]
#[bench::corpus_09_aws_keys_full(args = (41usize), setup = setup_pcre2)]
#[bench::corpus_09_aws_keys_quick(args = (42usize), setup = setup_pcre2)]
#[bench::corpus_10_bounded_repeat_letters_en(args = (43usize), setup = setup_pcre2)]
#[bench::corpus_10_bounded_repeat_letters_ru(args = (44usize), setup = setup_pcre2)]
#[bench::corpus_10_bounded_repeat_context(args = (45usize), setup = setup_pcre2)]
#[bench::corpus_10_bounded_repeat_capitals(args = (46usize), setup = setup_pcre2)]
#[bench::corpus_11_unstructured_to_json_extract(args = (47usize), setup = setup_pcre2)]
#[bench::corpus_13_noseyparker_single(args = (49usize), setup = setup_pcre2)]
#[bench::corpus_14_quadratic_1x(args = (50usize), setup = setup_pcre2)]
#[bench::corpus_14_quadratic_2x(args = (51usize), setup = setup_pcre2)]
#[bench::corpus_14_quadratic_10x(args = (52usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_class_suffix_256(args = (53usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_class_suffix_4k(args = (54usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_class_suffix_64k(args = (55usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_nul_pairs_256(args = (56usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_nul_pairs_4k(args = (57usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_nul_pairs_64k(args = (58usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_extension_filter_256(args = (59usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_extension_filter_4k(args = (60usize), setup = setup_pcre2)]
#[bench::corpus_15_end_anchored_extension_filter_64k(args = (61usize), setup = setup_pcre2)]
#[bench::corpus_15_candidate_dense_ideos_build(args = (62usize), setup = setup_pcre2)]
fn bench_pcre2(input: Prepared) -> usize {
    let count = (input.run)(black_box(input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

#[cfg(have_re2)]
#[metabench::benchmark(PERFORMANCE_RE2, "performance", "re2")]
#[bench::redact_stream_100(args = (0usize), setup = setup_re2)]
#[bench::redact_stream_10k(args = (1usize), setup = setup_re2)]
#[bench::redact_stream_400k(args = (2usize), setup = setup_re2)]
#[bench::log_extract_short(args = (3usize), setup = setup_re2)]
#[bench::log_extract_long(args = (4usize), setup = setup_re2)]
#[bench::validate_email_accept(args = (5usize), setup = setup_re2)]
#[bench::validate_email_reject(args = (6usize), setup = setup_re2)]
#[bench::validate_uuid_accept(args = (7usize), setup = setup_re2)]
#[bench::validate_uuid_reject(args = (8usize), setup = setup_re2)]
#[bench::validate_url_accept(args = (9usize), setup = setup_re2)]
#[bench::tokenise_short(args = (10usize), setup = setup_re2)]
#[bench::tokenise_long(args = (11usize), setup = setup_re2)]
#[bench::template_short(args = (12usize), setup = setup_re2)]
#[bench::template_long(args = (13usize), setup = setup_re2)]
#[bench::split_short(args = (14usize), setup = setup_re2)]
#[bench::split_long(args = (15usize), setup = setup_re2)]
#[bench::corpus_01_literal_sherlock_en(args = (18usize), setup = setup_re2)]
#[bench::corpus_01_literal_sherlock_casei_en(args = (19usize), setup = setup_re2)]
#[bench::corpus_01_literal_sherlock_ru(args = (20usize), setup = setup_re2)]
#[bench::corpus_01_literal_sherlock_casei_ru(args = (21usize), setup = setup_re2)]
#[bench::corpus_01_literal_sherlock_zh(args = (22usize), setup = setup_re2)]
#[bench::corpus_02_literal_alternate_sherlock_en(args = (23usize), setup = setup_re2)]
#[bench::corpus_02_literal_alternate_sherlock_casei_en(args = (24usize), setup = setup_re2)]
#[bench::corpus_02_literal_alternate_sherlock_ru(args = (25usize), setup = setup_re2)]
#[bench::corpus_02_literal_alternate_sherlock_casei_ru(args = (26usize), setup = setup_re2)]
#[bench::corpus_02_literal_alternate_sherlock_zh(args = (27usize), setup = setup_re2)]
#[bench::corpus_03_date_ascii(args = (28usize), setup = setup_re2)]
#[bench::corpus_04_ruff_noqa_real(args = (30usize), setup = setup_re2)]
#[bench::corpus_04_ruff_noqa_tweaked(args = (31usize), setup = setup_re2)]
#[bench::corpus_05_lexer_veryl_single(args = (32usize), setup = setup_re2)]
#[bench::corpus_06_cloud_flare_redos_original(args = (33usize), setup = setup_re2)]
#[bench::corpus_06_cloud_flare_redos_simplified_short(args = (34usize), setup = setup_re2)]
#[bench::corpus_06_cloud_flare_redos_simplified_long(args = (35usize), setup = setup_re2)]
#[bench::corpus_07_unicode_character_data_parse_line(args = (36usize), setup = setup_re2)]
#[bench::corpus_08_words_all_english(args = (37usize), setup = setup_re2)]
#[bench::corpus_08_words_long_english(args = (39usize), setup = setup_re2)]
#[bench::corpus_09_aws_keys_full(args = (41usize), setup = setup_re2)]
#[bench::corpus_09_aws_keys_quick(args = (42usize), setup = setup_re2)]
#[bench::corpus_10_bounded_repeat_letters_en(args = (43usize), setup = setup_re2)]
#[bench::corpus_10_bounded_repeat_letters_ru(args = (44usize), setup = setup_re2)]
#[bench::corpus_10_bounded_repeat_context(args = (45usize), setup = setup_re2)]
#[bench::corpus_10_bounded_repeat_capitals(args = (46usize), setup = setup_re2)]
#[bench::corpus_11_unstructured_to_json_extract(args = (47usize), setup = setup_re2)]
#[bench::corpus_12_dictionary_single(args = (48usize), setup = setup_re2)]
#[bench::corpus_14_quadratic_1x(args = (50usize), setup = setup_re2)]
#[bench::corpus_14_quadratic_2x(args = (51usize), setup = setup_re2)]
#[bench::corpus_14_quadratic_10x(args = (52usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_class_suffix_256(args = (53usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_class_suffix_4k(args = (54usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_class_suffix_64k(args = (55usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_nul_pairs_256(args = (56usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_nul_pairs_4k(args = (57usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_nul_pairs_64k(args = (58usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_extension_filter_256(args = (59usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_extension_filter_4k(args = (60usize), setup = setup_re2)]
#[bench::corpus_15_end_anchored_extension_filter_64k(args = (61usize), setup = setup_re2)]
#[bench::corpus_15_candidate_dense_ideos_build(args = (62usize), setup = setup_re2)]
fn bench_re2(input: Prepared) -> usize {
    let count = (input.run)(black_box(input.input));
    assert_eq!(count, input.expected);
    black_box(count)
}

#[metabench::benchmark(PERFORMANCE_REGEXITY_BINARY, "performance", "workload")]
#[bench::png_signature_64k(setup = setup_binary)]
fn bench_regexity_binary(input: &'static [u8]) -> usize {
    black_box(bytes_ours(black_box(input)))
}

#[metabench::benchmark(PERFORMANCE_REGEX_BINARY, "performance", "workload")]
#[bench::png_signature_64k_competitive(setup = setup_binary)]
fn bench_regex_crate_binary(input: &'static [u8]) -> usize {
    black_box(bytes_theirs(black_box(input)))
}

#[metabench::benchmark(PERFORMANCE_PCRE2_BINARY, "performance", "pcre2")]
#[bench::png_signature_64k(setup = setup_binary)]
fn bench_pcre2_binary(input: &'static [u8]) -> usize {
    black_box(bytes_pcre2(black_box(input)))
}

#[cfg(have_re2)]
#[metabench::benchmark(PERFORMANCE_RE2_BINARY, "performance", "re2")]
#[bench::png_signature_64k(setup = setup_binary)]
fn bench_re2_binary(input: &'static [u8]) -> usize {
    black_box(bytes_re2(black_box(input)))
}

fn criterion_benchmarks(c: &mut Criterion) {
    if env::var_os("REGEXITY_LIST_SCENARIOS").is_some() {
        list_scenarios();
        return;
    }

    let mut group = c.benchmark_group(PERFORMANCE_REGEXITY.group_name());
    for (index, scenario) in all_scenarios().iter().enumerate() {
        let input = (scenario.input)();
        group.throughput(Throughput::Bytes(input.len() as u64));

        let ours = setup_regexity(index);
        let theirs = setup_reference(index);
        let case_id = CASE_IDS[index];
        group.bench_function(
            BenchmarkId::new(
                PERFORMANCE_REGEX.benchmark_name(),
                format!("{case_id}_competitive"),
            ),
            |bencher| bencher.iter(|| bench_regex_crate(theirs)),
        );
        group.bench_function(
            BenchmarkId::new(PERFORMANCE_REGEXITY.benchmark_name(), case_id),
            |bencher| bencher.iter(|| bench_regexity(ours)),
        );

        if let Some(comparison) = comparison_for(scenario.name) {
            if let EngineArm::Supported(run) = comparison.pcre2 {
                let pcre2 = run(input);
                assert_eq!(
                    pcre2, ours.expected,
                    "{}: PCRE2 disagrees: pcre2={pcre2} regexity={}",
                    scenario.name, ours.expected
                );
                group.bench_function(BenchmarkId::new("pcre2", case_id), |bencher| {
                    bencher.iter(|| run(black_box(input)));
                });
            }
            if let EngineArm::Supported(run) = comparison.re2 {
                let re2 = run(input);
                assert_eq!(
                    re2, ours.expected,
                    "{}: RE2 disagrees: re2={re2} regexity={}",
                    scenario.name, ours.expected
                );
                group.bench_function(BenchmarkId::new("re2", case_id), |bencher| {
                    bencher.iter(|| run(black_box(input)));
                });
            }
        }
    }

    let bin = setup_binary();
    group.throughput(Throughput::Bytes(bin.len() as u64));
    group.bench_function(
        BenchmarkId::new(
            PERFORMANCE_REGEX_BINARY.benchmark_name(),
            "png_signature_64k_competitive",
        ),
        |bencher| bencher.iter(|| bench_regex_crate_binary(bin)),
    );
    group.bench_function(
        BenchmarkId::new(
            PERFORMANCE_REGEXITY_BINARY.benchmark_name(),
            "png_signature_64k",
        ),
        |bencher| bencher.iter(|| bench_regexity_binary(bin)),
    );
    group.bench_function(
        BenchmarkId::new(
            PERFORMANCE_PCRE2_BINARY.benchmark_name(),
            "png_signature_64k",
        ),
        |bencher| bencher.iter(|| bench_pcre2_binary(bin)),
    );
    #[cfg(have_re2)]
    group.bench_function(
        BenchmarkId::new(PERFORMANCE_RE2_BINARY.benchmark_name(), "png_signature_64k"),
        |bencher| bencher.iter(|| bench_re2_binary(bin)),
    );
    group.finish();
}

fn arm_status(arm: &EngineArm) -> String {
    match arm {
        EngineArm::Supported(_) => "supported".to_owned(),
        EngineArm::Unsupported(reason) => {
            format!(
                "unsupported: {}",
                reason.split_whitespace().collect::<Vec<_>>().join(" ")
            )
        }
    }
}

fn list_scenarios() {
    for scenario in all_scenarios() {
        let (pcre2, re2) = comparison_for(scenario.name).map_or_else(
            || ("n/a".to_owned(), "n/a".to_owned()),
            |comparison| (arm_status(&comparison.pcre2), arm_status(&comparison.re2)),
        );
        println!(
            "{}\t{}\t{}\t{}\t{pcre2}\t{re2}",
            scenario.group, scenario.name, scenario.size, scenario.about
        );
    }
    #[cfg(have_re2)]
    let binary_re2 = "supported".to_owned();
    #[cfg(not(have_re2))]
    let binary_re2 = format!("unsupported: {RE2_UNAVAILABLE}");
    println!(
        "Non-UTF-8 scanning\tbytes/png-signature\tlong\tfind a PNG signature in 64 KB of binary\tsupported\t{binary_re2}"
    );
}

#[cfg(have_re2)]
metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    groups = {
        PERFORMANCE {
            benchmarks = [
                PERFORMANCE_REGEXITY,
                PERFORMANCE_REGEX,
                PERFORMANCE_PCRE2,
                PERFORMANCE_RE2,
                PERFORMANCE_REGEXITY_BINARY,
                PERFORMANCE_REGEX_BINARY,
                PERFORMANCE_PCRE2_BINARY,
                PERFORMANCE_RE2_BINARY,
            ],
            gungraun_compare_by_id = true,
        },
    },
);

#[cfg(not(have_re2))]
metabench::main!(
    criterion = criterion_benchmarks,
    gungraun = {
        config = instruction_config();
    },
    groups = {
        PERFORMANCE {
            benchmarks = [
                PERFORMANCE_REGEXITY,
                PERFORMANCE_REGEX,
                PERFORMANCE_PCRE2,
                PERFORMANCE_REGEXITY_BINARY,
                PERFORMANCE_REGEX_BINARY,
                PERFORMANCE_PCRE2_BINARY,
            ],
            gungraun_compare_by_id = true,
        },
    },
);
