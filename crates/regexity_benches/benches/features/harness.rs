use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, Throughput};
#[path = "../support/benchmark_case.rs"]
mod benchmark_case;
include!("cases.rs");
include!("../support/gungraun_config.rs");
include!("../support/instruction_label.rs");
include!("competitive.rs");

#[derive(Clone, Copy)]
struct FeatureInput {
    case: &'static Feature,
}

fn setup_feature(index: usize) -> FeatureInput {
    let case = &FEATURES[index];
    assert_eq!(
        FEATURE_CASE_IDS[index],
        benchmark_case::name(&format!("{}_{}", case.operation, case.name))
    );
    record_instruction_label("feature", FEATURE_CASE_IDS[index], case.name);
    let _ = case.corpus.materialize();
    assert_eq!((case.run)(case.corpus), case.expected, "{}", case.name);
    FeatureInput { case }
}

#[metabench::benchmark(FEATURE, "features", "feature")]
#[bench::count_prefilter_substring_hit(args = (0usize), setup = setup_feature)]
#[bench::count_prefilter_substring_miss(args = (1usize), setup = setup_feature)]
#[bench::count_prefilter_ci_substring_hit(args = (2usize), setup = setup_feature)]
#[bench::count_prefilter_ci_substring_miss(args = (3usize), setup = setup_feature)]
#[bench::count_prefilter_ci_substring_uuid(args = (4usize), setup = setup_feature)]
#[bench::count_prefilter_ci_substring_logs(args = (5usize), setup = setup_feature)]
#[bench::count_prefilter_teddy_hit(args = (6usize), setup = setup_feature)]
#[bench::count_prefilter_teddy_miss(args = (7usize), setup = setup_feature)]
#[bench::count_prefilter_ci_teddy_hit(args = (8usize), setup = setup_feature)]
#[bench::count_prefilter_ci_teddy_miss(args = (9usize), setup = setup_feature)]
#[bench::count_prefilter_literal_set_hit(args = (10usize), setup = setup_feature)]
#[bench::count_prefilter_literal_set_miss(args = (11usize), setup = setup_feature)]
#[bench::count_prefilter_none_hit(args = (12usize), setup = setup_feature)]
#[bench::count_prefilter_none_miss(args = (13usize), setup = setup_feature)]
#[bench::count_prefilter_inner_literal(args = (14usize), setup = setup_feature)]
#[bench::count_prefilter_substring_short(args = (15usize), setup = setup_feature)]
#[bench::count_prefilter_line_literal_miss(args = (16usize), setup = setup_feature)]
#[bench::count_class_stop_1(args = (17usize), setup = setup_feature)]
#[bench::count_class_stop_2(args = (18usize), setup = setup_feature)]
#[bench::count_class_stop_3(args = (19usize), setup = setup_feature)]
#[bench::count_class_stop_4(args = (20usize), setup = setup_feature)]
#[bench::count_class_range_ascii(args = (21usize), setup = setup_feature)]
#[bench::count_class_range_high(args = (22usize), setup = setup_feature)]
#[bench::count_class_dense(args = (23usize), setup = setup_feature)]
#[bench::count_class_sparse(args = (24usize), setup = setup_feature)]
#[bench::count_class_many_ranges(args = (25usize), setup = setup_feature)]
#[bench::count_class_scattered(args = (26usize), setup = setup_feature)]
#[bench::count_class_scattered_15(args = (27usize), setup = setup_feature)]
#[bench::count_class_scattered_25(args = (28usize), setup = setup_feature)]
#[bench::count_class_scattered_32(args = (29usize), setup = setup_feature)]
#[bench::count_class_range_ascii_short(args = (30usize), setup = setup_feature)]
#[bench::count_class_mixed_ascii_nonascii(args = (31usize), setup = setup_feature)]
#[bench::count_class_mixed_scattered_33(args = (32usize), setup = setup_feature)]
#[bench::count_class_nonascii_8(args = (33usize), setup = setup_feature)]
#[bench::count_class_nonascii_16(args = (34usize), setup = setup_feature)]
#[bench::count_class_nonascii_32(args = (35usize), setup = setup_feature)]
#[bench::count_run_min_2(args = (36usize), setup = setup_feature)]
#[bench::count_run_min_4(args = (37usize), setup = setup_feature)]
#[bench::count_run_min_8(args = (38usize), setup = setup_feature)]
#[bench::count_run_min_16(args = (39usize), setup = setup_feature)]
#[bench::count_run_min_32(args = (40usize), setup = setup_feature)]
#[bench::count_run_word_8(args = (41usize), setup = setup_feature)]
#[bench::count_loop_single_greedy(args = (42usize), setup = setup_feature)]
#[bench::count_loop_single_lazy(args = (43usize), setup = setup_feature)]
#[bench::count_loop_single_atomic(args = (44usize), setup = setup_feature)]
#[bench::count_loop_failed_run_skip(args = (45usize), setup = setup_feature)]
#[bench::count_loop_general(args = (46usize), setup = setup_feature)]
#[bench::count_loop_bounded_large(args = (47usize), setup = setup_feature)]
#[bench::count_loop_auto_atomic_hit(args = (48usize), setup = setup_feature)]
#[bench::count_loop_auto_atomic_miss(args = (49usize), setup = setup_feature)]
#[bench::count_loop_nested(args = (50usize), setup = setup_feature)]
#[bench::count_unicode_category(args = (51usize), setup = setup_feature)]
#[bench::count_unicode_script(args = (52usize), setup = setup_feature)]
#[bench::count_unicode_general(args = (53usize), setup = setup_feature)]
#[bench::count_unicode_block(args = (54usize), setup = setup_feature)]
#[bench::count_unicode_category_prose(args = (55usize), setup = setup_feature)]
#[bench::count_unicode_bool_property(args = (56usize), setup = setup_feature)]
#[bench::count_unicode_case_fold(args = (57usize), setup = setup_feature)]
#[bench::count_unicode_word(args = (58usize), setup = setup_feature)]
#[bench::count_unicode_ascii_word(args = (59usize), setup = setup_feature)]
#[bench::count_unicode_boundary(args = (60usize), setup = setup_feature)]
#[bench::count_unicode_digit(args = (61usize), setup = setup_feature)]
#[bench::count_backtrack_backref(args = (62usize), setup = setup_feature)]
#[bench::count_backtrack_backref_casei(args = (63usize), setup = setup_feature)]
#[bench::count_backtrack_backref_casei_long(args = (64usize), setup = setup_feature)]
#[bench::count_backtrack_lookahead(args = (65usize), setup = setup_feature)]
#[bench::count_backtrack_lookahead_neg(args = (66usize), setup = setup_feature)]
#[bench::count_backtrack_lookbehind(args = (67usize), setup = setup_feature)]
#[bench::count_backtrack_atomic_group(args = (68usize), setup = setup_feature)]
#[bench::count_backtrack_possessive(args = (69usize), setup = setup_feature)]
#[bench::is_match_surface_is_match(args = (70usize), setup = setup_feature)]
#[bench::find_iter_surface_find_iter(args = (71usize), setup = setup_feature)]
#[bench::captures_surface_captures(args = (72usize), setup = setup_feature)]
#[bench::captures_read_surface_captures_read(args = (73usize), setup = setup_feature)]
#[bench::captures_by_name_surface_captures_by_name(args = (74usize), setup = setup_feature)]
#[bench::replace_surface_replace_all(args = (75usize), setup = setup_feature)]
#[bench::replace_template_surface_replace_template(args = (76usize), setup = setup_feature)]
#[bench::split_surface_split(args = (77usize), setup = setup_feature)]
#[bench::captures_caps_groups_2(args = (78usize), setup = setup_feature)]
#[bench::captures_caps_groups_8(args = (79usize), setup = setup_feature)]
#[bench::captures_caps_groups_16(args = (80usize), setup = setup_feature)]
#[bench::captures_caps_groups_32(args = (81usize), setup = setup_feature)]
#[bench::captures_caps_reset_24(args = (82usize), setup = setup_feature)]
#[bench::captures_caps_reset_26(args = (83usize), setup = setup_feature)]
#[bench::captures_caps_reset_confirmed_24(args = (84usize), setup = setup_feature)]
#[bench::captures_caps_reset_confirmed_26(args = (85usize), setup = setup_feature)]
#[bench::captures_caps_reset_rtl_24(args = (86usize), setup = setup_feature)]
#[bench::captures_caps_reset_rtl_26(args = (87usize), setup = setup_feature)]
#[bench::find_iter_rtl_find_dense_1k(args = (88usize), setup = setup_feature)]
#[bench::find_iter_rtl_find_dense_64k(args = (89usize), setup = setup_feature)]
#[bench::find_iter_rtl_find_sparse_1k(args = (90usize), setup = setup_feature)]
#[bench::find_iter_rtl_find_sparse_64k(args = (91usize), setup = setup_feature)]
#[bench::captures_rtl_caps_dense_1k(args = (92usize), setup = setup_feature)]
#[bench::captures_rtl_caps_dense_64k(args = (93usize), setup = setup_feature)]
#[bench::captures_rtl_caps_sparse_1k(args = (94usize), setup = setup_feature)]
#[bench::captures_rtl_caps_sparse_64k(args = (95usize), setup = setup_feature)]
#[bench::replace_rtl_replace_dense_1k(args = (96usize), setup = setup_feature)]
#[bench::replace_rtl_replace_dense_64k(args = (97usize), setup = setup_feature)]
#[bench::replace_rtl_replace_sparse_1k(args = (98usize), setup = setup_feature)]
#[bench::replace_rtl_replace_sparse_64k(args = (99usize), setup = setup_feature)]
#[bench::count_anchor_start(args = (100usize), setup = setup_feature)]
#[bench::count_anchor_multiline(args = (101usize), setup = setup_feature)]
#[bench::count_anchor_multiline_js(args = (102usize), setup = setup_feature)]
#[bench::count_anchor_end_multi(args = (103usize), setup = setup_feature)]
#[bench::count_anchor_word(args = (104usize), setup = setup_feature)]
#[bench::count_anchor_in_alternation(args = (105usize), setup = setup_feature)]
#[bench::count_alt_distinct_first_byte(args = (106usize), setup = setup_feature)]
#[bench::count_alt_shared_first_byte(args = (107usize), setup = setup_feature)]
#[bench::count_alt_unicode_wide_switch(args = (108usize), setup = setup_feature)]
#[bench::count_alt_shared_suffix(args = (109usize), setup = setup_feature)]
#[bench::count_alt_shared_wide(args = (110usize), setup = setup_feature)]
#[bench::byte_count_bytes_non_ascii_literal_hit(args = (111usize), setup = setup_feature)]
#[bench::byte_count_bytes_non_ascii_literal_miss(args = (112usize), setup = setup_feature)]
#[bench::byte_count_bytes_ascii_literal(args = (113usize), setup = setup_feature)]
#[bench::byte_count_bytes_binary_signature(args = (114usize), setup = setup_feature)]
#[bench::push_blocks_push_narrow_window(args = (115usize), setup = setup_feature)]
#[bench::push_blocks_push_wide_window(args = (116usize), setup = setup_feature)]
#[bench::push_replace_4k_io_push_replace_4k(args = (117usize), setup = setup_feature)]
#[bench::push_replace_64k_io_push_replace_64k(args = (118usize), setup = setup_feature)]
#[bench::push_replace_256k_io_push_replace_256k(args = (119usize), setup = setup_feature)]
#[bench::io_replace_io_replace_all(args = (120usize), setup = setup_feature)]
#[bench::push_split_4k_split_stream_push_dense_4k(args = (121usize), setup = setup_feature)]
#[bench::push_split_64k_split_stream_push_dense_64k(args = (122usize), setup = setup_feature)]
#[bench::push_split_4k_split_stream_push_sparse_4k(args = (123usize), setup = setup_feature)]
#[bench::push_split_64k_split_stream_push_sparse_64k(args = (124usize), setup = setup_feature)]
#[bench::io_split_4k_split_stream_io_dense_4k(args = (125usize), setup = setup_feature)]
#[bench::io_split_64k_split_stream_io_dense_64k(args = (126usize), setup = setup_feature)]
#[bench::io_split_4k_split_stream_io_sparse_4k(args = (127usize), setup = setup_feature)]
#[bench::io_split_64k_split_stream_io_sparse_64k(args = (128usize), setup = setup_feature)]
#[bench::validate_length_uuid_accept(args = (129usize), setup = setup_feature)]
#[bench::validate_length_uuid_reject(args = (130usize), setup = setup_feature)]
#[bench::validate_length_unanchored_no_gate(args = (131usize), setup = setup_feature)]
#[bench::count_rebar_words_all_en(args = (132usize), setup = setup_feature)]
#[bench::count_rebar_words_long_en(args = (133usize), setup = setup_feature)]
#[bench::count_rebar_letters_en(args = (134usize), setup = setup_feature)]
#[bench::count_rebar_letters_ru(args = (135usize), setup = setup_feature)]
#[bench::count_rebar_capitals(args = (136usize), setup = setup_feature)]
#[bench::count_rebar_lit_casei_en(args = (137usize), setup = setup_feature)]
#[bench::count_rebar_lit_casei_ru(args = (138usize), setup = setup_feature)]
#[bench::count_rebar_alt_casei_en(args = (139usize), setup = setup_feature)]
#[bench::count_rebar_alt_casei_ru(args = (140usize), setup = setup_feature)]
#[bench::count_rebar_noqa_real(args = (141usize), setup = setup_feature)]
#[bench::count_rebar_noqa_tweaked(args = (142usize), setup = setup_feature)]
#[bench::count_rebar_redos_short(args = (143usize), setup = setup_feature)]
#[bench::count_rebar_redos_long(args = (144usize), setup = setup_feature)]
#[bench::count_dfa_wide_alternation(args = (145usize), setup = setup_feature)]
#[bench::count_dfa_wide_alternation_boundary(args = (146usize), setup = setup_feature)]
#[bench::count_dfa_captured_date(args = (147usize), setup = setup_feature)]
#[bench::byte_count_dfa_captured_date_bytes(args = (148usize), setup = setup_feature)]
fn feature(input: FeatureInput) -> usize {
    let mut result = 0;
    for _ in 0..input.case.reps {
        result = (input.case.run)(black_box(input.case.corpus));
        assert_eq!(result, input.case.expected);
    }
    black_box(result)
}

#[derive(Clone, Copy)]
struct SetFeatureInput {
    case: &'static SetFeature,
}

fn setup_set_feature(index: usize) -> SetFeatureInput {
    let case = &SET_FEATURES[index];
    record_instruction_label("set", SET_CASE_IDS[index], case.name);
    let _ = case.corpus.text();
    assert_eq!(
        (case.run)(case.corpus.text()),
        case.expected,
        "{}",
        case.name
    );
    SetFeatureInput { case }
}

#[metabench::benchmark(SET_FEATURE, "features", "set")]
#[bench::set_literal_rich_hit(args = (0usize), setup = setup_set_feature)]
#[bench::set_literal_rich_miss(args = (1usize), setup = setup_set_feature)]
#[bench::set_literal_poor_hit(args = (2usize), setup = setup_set_feature)]
#[bench::set_literal_poor_miss(args = (3usize), setup = setup_set_feature)]
#[bench::set_literal_dense(args = (4usize), setup = setup_set_feature)]
#[bench::set_is_match(args = (5usize), setup = setup_set_feature)]
fn set_feature(input: SetFeatureInput) -> usize {
    let result = (input.case.run)(black_box(input.case.corpus.text()));
    assert_eq!(result, input.case.expected);
    black_box(result)
}

const FEATURE_CASE_IDS: [&str; 149] = [
    "count_prefilter_substring_hit",
    "count_prefilter_substring_miss",
    "count_prefilter_ci_substring_hit",
    "count_prefilter_ci_substring_miss",
    "count_prefilter_ci_substring_uuid",
    "count_prefilter_ci_substring_logs",
    "count_prefilter_teddy_hit",
    "count_prefilter_teddy_miss",
    "count_prefilter_ci_teddy_hit",
    "count_prefilter_ci_teddy_miss",
    "count_prefilter_literal_set_hit",
    "count_prefilter_literal_set_miss",
    "count_prefilter_none_hit",
    "count_prefilter_none_miss",
    "count_prefilter_inner_literal",
    "count_prefilter_substring_short",
    "count_prefilter_line_literal_miss",
    "count_class_stop_1",
    "count_class_stop_2",
    "count_class_stop_3",
    "count_class_stop_4",
    "count_class_range_ascii",
    "count_class_range_high",
    "count_class_dense",
    "count_class_sparse",
    "count_class_many_ranges",
    "count_class_scattered",
    "count_class_scattered_15",
    "count_class_scattered_25",
    "count_class_scattered_32",
    "count_class_range_ascii_short",
    "count_class_mixed_ascii_nonascii",
    "count_class_mixed_scattered_33",
    "count_class_nonascii_8",
    "count_class_nonascii_16",
    "count_class_nonascii_32",
    "count_run_min_2",
    "count_run_min_4",
    "count_run_min_8",
    "count_run_min_16",
    "count_run_min_32",
    "count_run_word_8",
    "count_loop_single_greedy",
    "count_loop_single_lazy",
    "count_loop_single_atomic",
    "count_loop_failed_run_skip",
    "count_loop_general",
    "count_loop_bounded_large",
    "count_loop_auto_atomic_hit",
    "count_loop_auto_atomic_miss",
    "count_loop_nested",
    "count_unicode_category",
    "count_unicode_script",
    "count_unicode_general",
    "count_unicode_block",
    "count_unicode_category_prose",
    "count_unicode_bool_property",
    "count_unicode_case_fold",
    "count_unicode_word",
    "count_unicode_ascii_word",
    "count_unicode_boundary",
    "count_unicode_digit",
    "count_backtrack_backref",
    "count_backtrack_backref_casei",
    "count_backtrack_backref_casei_long",
    "count_backtrack_lookahead",
    "count_backtrack_lookahead_neg",
    "count_backtrack_lookbehind",
    "count_backtrack_atomic_group",
    "count_backtrack_possessive",
    "is_match_surface_is_match",
    "find_iter_surface_find_iter",
    "captures_surface_captures",
    "captures_read_surface_captures_read",
    "captures_by_name_surface_captures_by_name",
    "replace_surface_replace_all",
    "replace_template_surface_replace_template",
    "split_surface_split",
    "captures_caps_groups_2",
    "captures_caps_groups_8",
    "captures_caps_groups_16",
    "captures_caps_groups_32",
    "captures_caps_reset_24",
    "captures_caps_reset_26",
    "captures_caps_reset_confirmed_24",
    "captures_caps_reset_confirmed_26",
    "captures_caps_reset_rtl_24",
    "captures_caps_reset_rtl_26",
    "find_iter_rtl_find_dense_1k",
    "find_iter_rtl_find_dense_64k",
    "find_iter_rtl_find_sparse_1k",
    "find_iter_rtl_find_sparse_64k",
    "captures_rtl_caps_dense_1k",
    "captures_rtl_caps_dense_64k",
    "captures_rtl_caps_sparse_1k",
    "captures_rtl_caps_sparse_64k",
    "replace_rtl_replace_dense_1k",
    "replace_rtl_replace_dense_64k",
    "replace_rtl_replace_sparse_1k",
    "replace_rtl_replace_sparse_64k",
    "count_anchor_start",
    "count_anchor_multiline",
    "count_anchor_multiline_js",
    "count_anchor_end_multi",
    "count_anchor_word",
    "count_anchor_in_alternation",
    "count_alt_distinct_first_byte",
    "count_alt_shared_first_byte",
    "count_alt_unicode_wide_switch",
    "count_alt_shared_suffix",
    "count_alt_shared_wide",
    "byte_count_bytes_non_ascii_literal_hit",
    "byte_count_bytes_non_ascii_literal_miss",
    "byte_count_bytes_ascii_literal",
    "byte_count_bytes_binary_signature",
    "push_blocks_push_narrow_window",
    "push_blocks_push_wide_window",
    "push_replace_4k_io_push_replace_4k",
    "push_replace_64k_io_push_replace_64k",
    "push_replace_256k_io_push_replace_256k",
    "io_replace_io_replace_all",
    "push_split_4k_split_stream_push_dense_4k",
    "push_split_64k_split_stream_push_dense_64k",
    "push_split_4k_split_stream_push_sparse_4k",
    "push_split_64k_split_stream_push_sparse_64k",
    "io_split_4k_split_stream_io_dense_4k",
    "io_split_64k_split_stream_io_dense_64k",
    "io_split_4k_split_stream_io_sparse_4k",
    "io_split_64k_split_stream_io_sparse_64k",
    "validate_length_uuid_accept",
    "validate_length_uuid_reject",
    "validate_length_unanchored_no_gate",
    "count_rebar_words_all_en",
    "count_rebar_words_long_en",
    "count_rebar_letters_en",
    "count_rebar_letters_ru",
    "count_rebar_capitals",
    "count_rebar_lit_casei_en",
    "count_rebar_lit_casei_ru",
    "count_rebar_alt_casei_en",
    "count_rebar_alt_casei_ru",
    "count_rebar_noqa_real",
    "count_rebar_noqa_tweaked",
    "count_rebar_redos_short",
    "count_rebar_redos_long",
    "count_dfa_wide_alternation",
    "count_dfa_wide_alternation_boundary",
    "count_dfa_captured_date",
    "byte_count_dfa_captured_date_bytes",
];
const SET_CASE_IDS: [&str; 6] = [
    "set_literal_rich_hit",
    "set_literal_rich_miss",
    "set_literal_poor_hit",
    "set_literal_poor_miss",
    "set_literal_dense",
    "set_is_match",
];
const COMPETITIVE_FEATURE_INDICES: [usize; 124] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
    26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 45, 46, 47, 48, 49, 50,
    51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82,
    83, 84, 85, 100, 101, 103, 104, 105, 106, 107, 109, 110, 111, 112, 113, 114, 115, 116, 117,
    118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136,
    137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148,
];
#[metabench::benchmark(FEATURE_COMPETITIVE, "features", "feature")]
#[bench::count_prefilter_substring_hit_competitive(args = (0usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_substring_miss_competitive(args = (1usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_ci_substring_hit_competitive(args = (2usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_ci_substring_miss_competitive(args = (3usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_ci_substring_uuid_competitive(args = (4usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_ci_substring_logs_competitive(args = (5usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_teddy_hit_competitive(args = (6usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_teddy_miss_competitive(args = (7usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_ci_teddy_hit_competitive(args = (8usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_ci_teddy_miss_competitive(args = (9usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_literal_set_hit_competitive(args = (10usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_literal_set_miss_competitive(args = (11usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_none_hit_competitive(args = (12usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_none_miss_competitive(args = (13usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_inner_literal_competitive(args = (14usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_substring_short_competitive(args = (15usize), setup = setup_competitive_feature)]
#[bench::count_prefilter_line_literal_miss_competitive(args = (16usize), setup = setup_competitive_feature)]
#[bench::count_class_stop_1_competitive(args = (17usize), setup = setup_competitive_feature)]
#[bench::count_class_stop_2_competitive(args = (18usize), setup = setup_competitive_feature)]
#[bench::count_class_stop_3_competitive(args = (19usize), setup = setup_competitive_feature)]
#[bench::count_class_stop_4_competitive(args = (20usize), setup = setup_competitive_feature)]
#[bench::count_class_range_ascii_competitive(args = (21usize), setup = setup_competitive_feature)]
#[bench::count_class_range_high_competitive(args = (22usize), setup = setup_competitive_feature)]
#[bench::count_class_dense_competitive(args = (23usize), setup = setup_competitive_feature)]
#[bench::count_class_sparse_competitive(args = (24usize), setup = setup_competitive_feature)]
#[bench::count_class_many_ranges_competitive(args = (25usize), setup = setup_competitive_feature)]
#[bench::count_class_scattered_competitive(args = (26usize), setup = setup_competitive_feature)]
#[bench::count_class_scattered_15_competitive(args = (27usize), setup = setup_competitive_feature)]
#[bench::count_class_scattered_25_competitive(args = (28usize), setup = setup_competitive_feature)]
#[bench::count_class_scattered_32_competitive(args = (29usize), setup = setup_competitive_feature)]
#[bench::count_class_range_ascii_short_competitive(args = (30usize), setup = setup_competitive_feature)]
#[bench::count_class_mixed_ascii_nonascii_competitive(args = (31usize), setup = setup_competitive_feature)]
#[bench::count_class_mixed_scattered_33_competitive(args = (32usize), setup = setup_competitive_feature)]
#[bench::count_class_nonascii_8_competitive(args = (33usize), setup = setup_competitive_feature)]
#[bench::count_class_nonascii_16_competitive(args = (34usize), setup = setup_competitive_feature)]
#[bench::count_class_nonascii_32_competitive(args = (35usize), setup = setup_competitive_feature)]
#[bench::count_run_min_2_competitive(args = (36usize), setup = setup_competitive_feature)]
#[bench::count_run_min_4_competitive(args = (37usize), setup = setup_competitive_feature)]
#[bench::count_run_min_8_competitive(args = (38usize), setup = setup_competitive_feature)]
#[bench::count_run_min_16_competitive(args = (39usize), setup = setup_competitive_feature)]
#[bench::count_run_min_32_competitive(args = (40usize), setup = setup_competitive_feature)]
#[bench::count_run_word_8_competitive(args = (41usize), setup = setup_competitive_feature)]
#[bench::count_loop_single_greedy_competitive(args = (42usize), setup = setup_competitive_feature)]
#[bench::count_loop_single_lazy_competitive(args = (43usize), setup = setup_competitive_feature)]
#[bench::count_loop_failed_run_skip_competitive(args = (45usize), setup = setup_competitive_feature)]
#[bench::count_loop_general_competitive(args = (46usize), setup = setup_competitive_feature)]
#[bench::count_loop_bounded_large_competitive(args = (47usize), setup = setup_competitive_feature)]
#[bench::count_loop_auto_atomic_hit_competitive(args = (48usize), setup = setup_competitive_feature)]
#[bench::count_loop_auto_atomic_miss_competitive(args = (49usize), setup = setup_competitive_feature)]
#[bench::count_loop_nested_competitive(args = (50usize), setup = setup_competitive_feature)]
#[bench::count_unicode_category_competitive(args = (51usize), setup = setup_competitive_feature)]
#[bench::count_unicode_script_competitive(args = (52usize), setup = setup_competitive_feature)]
#[bench::count_unicode_general_competitive(args = (53usize), setup = setup_competitive_feature)]
#[bench::count_unicode_block_competitive(args = (54usize), setup = setup_competitive_feature)]
#[bench::count_unicode_category_prose_competitive(args = (55usize), setup = setup_competitive_feature)]
#[bench::count_unicode_bool_property_competitive(args = (56usize), setup = setup_competitive_feature)]
#[bench::count_unicode_case_fold_competitive(args = (57usize), setup = setup_competitive_feature)]
#[bench::count_unicode_word_competitive(args = (58usize), setup = setup_competitive_feature)]
#[bench::count_unicode_ascii_word_competitive(args = (59usize), setup = setup_competitive_feature)]
#[bench::count_unicode_boundary_competitive(args = (60usize), setup = setup_competitive_feature)]
#[bench::count_unicode_digit_competitive(args = (61usize), setup = setup_competitive_feature)]
#[bench::is_match_surface_is_match_competitive(args = (70usize), setup = setup_competitive_feature)]
#[bench::find_iter_surface_find_iter_competitive(args = (71usize), setup = setup_competitive_feature)]
#[bench::captures_surface_captures_competitive(args = (72usize), setup = setup_competitive_feature)]
#[bench::captures_read_surface_captures_read_competitive(args = (73usize), setup = setup_competitive_feature)]
#[bench::captures_by_name_surface_captures_by_name_competitive(args = (74usize), setup = setup_competitive_feature)]
#[bench::replace_surface_replace_all_competitive(args = (75usize), setup = setup_competitive_feature)]
#[bench::replace_template_surface_replace_template_competitive(args = (76usize), setup = setup_competitive_feature)]
#[bench::split_surface_split_competitive(args = (77usize), setup = setup_competitive_feature)]
#[bench::captures_caps_groups_2_competitive(args = (78usize), setup = setup_competitive_feature)]
#[bench::captures_caps_groups_8_competitive(args = (79usize), setup = setup_competitive_feature)]
#[bench::captures_caps_groups_16_competitive(args = (80usize), setup = setup_competitive_feature)]
#[bench::captures_caps_groups_32_competitive(args = (81usize), setup = setup_competitive_feature)]
#[bench::captures_caps_reset_24_competitive(args = (82usize), setup = setup_competitive_feature)]
#[bench::captures_caps_reset_26_competitive(args = (83usize), setup = setup_competitive_feature)]
#[bench::captures_caps_reset_confirmed_24_competitive(args = (84usize), setup = setup_competitive_feature)]
#[bench::captures_caps_reset_confirmed_26_competitive(args = (85usize), setup = setup_competitive_feature)]
#[bench::count_anchor_start_competitive(args = (100usize), setup = setup_competitive_feature)]
#[bench::count_anchor_multiline_competitive(args = (101usize), setup = setup_competitive_feature)]
#[bench::count_anchor_end_multi_competitive(args = (103usize), setup = setup_competitive_feature)]
#[bench::count_anchor_word_competitive(args = (104usize), setup = setup_competitive_feature)]
#[bench::count_anchor_in_alternation_competitive(args = (105usize), setup = setup_competitive_feature)]
#[bench::count_alt_distinct_first_byte_competitive(args = (106usize), setup = setup_competitive_feature)]
#[bench::count_alt_shared_first_byte_competitive(args = (107usize), setup = setup_competitive_feature)]
#[bench::count_alt_shared_suffix_competitive(args = (109usize), setup = setup_competitive_feature)]
#[bench::count_alt_shared_wide_competitive(args = (110usize), setup = setup_competitive_feature)]
#[bench::byte_count_bytes_non_ascii_literal_hit_competitive(args = (111usize), setup = setup_competitive_feature)]
#[bench::byte_count_bytes_non_ascii_literal_miss_competitive(args = (112usize), setup = setup_competitive_feature)]
#[bench::byte_count_bytes_ascii_literal_competitive(args = (113usize), setup = setup_competitive_feature)]
#[bench::byte_count_bytes_binary_signature_competitive(args = (114usize), setup = setup_competitive_feature)]
#[bench::push_blocks_push_narrow_window_competitive(args = (115usize), setup = setup_competitive_feature)]
#[bench::push_blocks_push_wide_window_competitive(args = (116usize), setup = setup_competitive_feature)]
#[bench::push_replace_4k_io_push_replace_4k_competitive(args = (117usize), setup = setup_competitive_feature)]
#[bench::push_replace_64k_io_push_replace_64k_competitive(args = (118usize), setup = setup_competitive_feature)]
#[bench::push_replace_256k_io_push_replace_256k_competitive(args = (119usize), setup = setup_competitive_feature)]
#[bench::io_replace_io_replace_all_competitive(args = (120usize), setup = setup_competitive_feature)]
#[bench::push_split_4k_split_stream_push_dense_4k_competitive(args = (121usize), setup = setup_competitive_feature)]
#[bench::push_split_64k_split_stream_push_dense_64k_competitive(args = (122usize), setup = setup_competitive_feature)]
#[bench::push_split_4k_split_stream_push_sparse_4k_competitive(args = (123usize), setup = setup_competitive_feature)]
#[bench::push_split_64k_split_stream_push_sparse_64k_competitive(args = (124usize), setup = setup_competitive_feature)]
#[bench::io_split_4k_split_stream_io_dense_4k_competitive(args = (125usize), setup = setup_competitive_feature)]
#[bench::io_split_64k_split_stream_io_dense_64k_competitive(args = (126usize), setup = setup_competitive_feature)]
#[bench::io_split_4k_split_stream_io_sparse_4k_competitive(args = (127usize), setup = setup_competitive_feature)]
#[bench::io_split_64k_split_stream_io_sparse_64k_competitive(args = (128usize), setup = setup_competitive_feature)]
#[bench::validate_length_uuid_accept_competitive(args = (129usize), setup = setup_competitive_feature)]
#[bench::validate_length_uuid_reject_competitive(args = (130usize), setup = setup_competitive_feature)]
#[bench::validate_length_unanchored_no_gate_competitive(args = (131usize), setup = setup_competitive_feature)]
#[bench::count_rebar_words_all_en_competitive(args = (132usize), setup = setup_competitive_feature)]
#[bench::count_rebar_words_long_en_competitive(args = (133usize), setup = setup_competitive_feature)]
#[bench::count_rebar_letters_en_competitive(args = (134usize), setup = setup_competitive_feature)]
#[bench::count_rebar_letters_ru_competitive(args = (135usize), setup = setup_competitive_feature)]
#[bench::count_rebar_capitals_competitive(args = (136usize), setup = setup_competitive_feature)]
#[bench::count_rebar_lit_casei_en_competitive(args = (137usize), setup = setup_competitive_feature)]
#[bench::count_rebar_lit_casei_ru_competitive(args = (138usize), setup = setup_competitive_feature)]
#[bench::count_rebar_alt_casei_en_competitive(args = (139usize), setup = setup_competitive_feature)]
#[bench::count_rebar_alt_casei_ru_competitive(args = (140usize), setup = setup_competitive_feature)]
#[bench::count_rebar_noqa_real_competitive(args = (141usize), setup = setup_competitive_feature)]
#[bench::count_rebar_noqa_tweaked_competitive(args = (142usize), setup = setup_competitive_feature)]
#[bench::count_rebar_redos_short_competitive(args = (143usize), setup = setup_competitive_feature)]
#[bench::count_rebar_redos_long_competitive(args = (144usize), setup = setup_competitive_feature)]
#[bench::count_dfa_wide_alternation_competitive(args = (145usize), setup = setup_competitive_feature)]
#[bench::count_dfa_wide_alternation_boundary_competitive(args = (146usize), setup = setup_competitive_feature)]
#[bench::count_dfa_captured_date_competitive(args = (147usize), setup = setup_competitive_feature)]
#[bench::byte_count_dfa_captured_date_bytes_competitive(args = (148usize), setup = setup_competitive_feature)]
fn feature_competitive(input: &'static CompetitiveFeatureInput) -> usize {
    let mut result = 0;
    for _ in 0..input.case.reps {
        result = run_competitive_feature(input);
        assert_eq!(result, input.case.expected);
    }
    black_box(result)
}

#[metabench::benchmark(SET_FEATURE_COMPETITIVE, "features", "set")]
#[bench::set_literal_rich_hit_competitive(args = (0usize), setup = setup_competitive_set)]
#[bench::set_literal_rich_miss_competitive(args = (1usize), setup = setup_competitive_set)]
#[bench::set_literal_poor_hit_competitive(args = (2usize), setup = setup_competitive_set)]
#[bench::set_literal_poor_miss_competitive(args = (3usize), setup = setup_competitive_set)]
#[bench::set_literal_dense_competitive(args = (4usize), setup = setup_competitive_set)]
#[bench::set_is_match_competitive(args = (5usize), setup = setup_competitive_set)]
fn set_feature_competitive(input: &'static CompetitiveSetInput) -> usize {
    let result = run_competitive_set(input);
    assert_eq!(result, input.case.expected);
    black_box(result)
}

fn criterion_benchmarks(c: &mut Criterion) {
    let mut group = c.benchmark_group(FEATURE.group_name());
    group.sample_size(20);
    group.warm_up_time(Duration::from_millis(500));
    group.measurement_time(Duration::from_secs(2));

    for (index, &case_id) in FEATURE_CASE_IDS.iter().enumerate() {
        let input = setup_feature(index);
        group.throughput(Throughput::Bytes(
            input.case.corpus.bytes().len() as u64 * u64::from(input.case.reps),
        ));
        group.bench_function(
            BenchmarkId::new(FEATURE.benchmark_name(), case_id),
            |bencher| bencher.iter(|| feature(input)),
        );
    }

    for (index, &case_id) in SET_CASE_IDS.iter().enumerate() {
        let input = setup_set_feature(index);
        group.throughput(Throughput::Bytes(input.case.corpus.text().len() as u64));
        group.bench_function(
            BenchmarkId::new(SET_FEATURE.benchmark_name(), case_id),
            |bencher| bencher.iter(|| set_feature(input)),
        );
    }

    for &index in &COMPETITIVE_FEATURE_INDICES {
        let input = setup_competitive_feature(index);
        group.throughput(Throughput::Bytes(
            input.case.corpus.bytes().len() as u64 * u64::from(input.case.reps),
        ));
        group.bench_function(
            BenchmarkId::new(
                FEATURE_COMPETITIVE.benchmark_name(),
                format!("{}_competitive", FEATURE_CASE_IDS[index]),
            ),
            |bencher| bencher.iter(|| feature_competitive(input)),
        );
    }
    for (index, &case_id) in SET_CASE_IDS.iter().enumerate() {
        let input = setup_competitive_set(index);
        group.throughput(Throughput::Bytes(input.case.corpus.text().len() as u64));
        group.bench_function(
            BenchmarkId::new(
                SET_FEATURE_COMPETITIVE.benchmark_name(),
                format!("{case_id}_competitive"),
            ),
            |bencher| bencher.iter(|| set_feature_competitive(input)),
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
        FEATURES {
            benchmarks = [FEATURE, SET_FEATURE, FEATURE_COMPETITIVE, SET_FEATURE_COMPETITIVE],
        },
    },
);
