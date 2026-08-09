//! Shared building blocks for deterministic count kernels.

/// State shared by forward leftmost-first, non-overlapping count loops.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ForwardCount {
    count: usize,
    from: usize,
}

impl ForwardCount {
    #[inline]
    pub(super) const fn new() -> Self {
        Self { count: 0, from: 0 }
    }

    #[inline]
    pub(super) const fn from(self) -> usize {
        self.from
    }

    #[inline]
    pub(super) fn accept_nonempty(&mut self, start: usize, end: usize) {
        debug_assert!(end > start);
        self.count += 1;
        self.from = end;
    }

    #[inline]
    pub(super) fn reject_byte(&mut self, start: usize) {
        self.from = start + 1;
    }

    #[inline]
    pub(super) const fn finish(self) -> usize {
        self.count
    }
}

/// Expression data for one deterministic character-class field.
#[derive(Clone, Copy)]
pub(super) struct FieldDescriptor {
    pub(super) ascii_mask: u128,
    pub(super) ascii_only: bool,
    pub(super) min: usize,
    pub(super) max: usize,
    pub(super) predicate: fn(char) -> bool,
}

/// Two-instruction ASCII membership check (`u64` word select + bit shift),
/// avoiding a wide `u128` shift in hot character-class loops.
#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
#[inline(always)]
pub(super) const fn in_ascii_mask(mask: u128, byte: u8) -> bool {
    let word = if byte < 64 {
        mask as u64
    } else {
        (mask >> 64) as u64
    };
    (word >> (byte & 63)) & 1 != 0
}

#[expect(
    clippy::inline_always,
    reason = "hot matcher leaf operations must inline into their specialized caller"
)]
/// Validate one greedy field in the forward direction.
#[inline(always)]
pub(super) fn forward_field_end(
    bytes: &[u8],
    mut at: usize,
    field: FieldDescriptor,
) -> Option<(usize, usize)> {
    if field.max == 1 && field.min <= 1 {
        if let Some(&byte) = bytes.get(at) {
            if byte < 0x80 {
                if in_ascii_mask(field.ascii_mask, byte) {
                    return Some((at + 1, 1));
                }
            } else if !field.ascii_only {
                let (character, width) = super::unicode::decode_char(bytes, at);
                if (field.predicate)(character) {
                    return Some((at + width, 1));
                }
            }
        }
        return (field.min == 0).then_some((at, 0));
    }
    let mut count = 0usize;
    let limit = bytes.len().min(at.saturating_add(field.max));
    let span = limit.saturating_sub(at);
    let excluded = !field.ascii_mask;
    if excluded.is_power_of_two() {
        let excluded_byte = excluded.trailing_zeros() as u8;
        if span >= 128 {
            let ascii_len = ascii_prefix_len(&bytes[at..limit]);
            if let Some(hit) = super::simd::memchr(excluded_byte, &bytes[at..at + ascii_len]) {
                at += hit;
                count += hit;
                return (count >= field.min).then_some((at, count));
            }
            at += ascii_len;
            count += ascii_len;
        } else {
            let hit = super::simd::find_non_ascii_or_byte(excluded_byte, &bytes[at..limit]);
            at += hit;
            count += hit;
            if at == limit || bytes[at] == excluded_byte {
                return (count >= field.min).then_some((at, count));
            }
        }
    } else if span >= 64 && bytes[at] < 0x80 && in_ascii_mask(field.ascii_mask, bytes[at]) {
        let extra = super::simd::ascii_mask_prefix_len(&bytes[at..limit], field.ascii_mask);
        at += extra;
        count += extra;
    }
    while at < bytes.len() && count < field.max {
        let byte = bytes[at];
        if byte < 0x80 {
            if !in_ascii_mask(field.ascii_mask, byte) {
                break;
            }
            at += 1;
        } else {
            if field.ascii_only {
                break;
            }
            let (character, width) = super::unicode::decode_char(bytes, at);
            if !(field.predicate)(character) {
                break;
            }
            at += width;
        }
        count += 1;
    }
    (count >= field.min).then_some((at, count))
}

/// Validate a greedy field that accepts every ASCII byte. It skips ASCII
/// bytes eight at a time and checks only the non-ASCII characters.
#[inline]
pub(super) fn forward_any_ascii_field_end(
    bytes: &[u8],
    mut at: usize,
    field: FieldDescriptor,
) -> Option<(usize, usize)> {
    let mut count = 0usize;
    while at < bytes.len() && count < field.max {
        let limit = bytes.len().min(at.saturating_add(field.max - count));
        let run = ascii_prefix_len(&bytes[at..limit]);
        at += run;
        count += run;
        if at == limit || field.ascii_only {
            break;
        }
        let (character, width) = super::unicode::decode_char(bytes, at);
        if !(field.predicate)(character) {
            break;
        }
        at += width;
        count += 1;
    }
    (count >= field.min).then_some((at, count))
}

/// Length of the leading run of ASCII bytes, eight bytes at a time.
#[inline]
fn ascii_prefix_len(bytes: &[u8]) -> usize {
    let mut chunks = bytes.chunks_exact(8);
    let mut len = 0;
    for chunk in &mut chunks {
        let high = u64::from_le_bytes(chunk.try_into().expect("an eight-byte chunk"))
            & 0x8080_8080_8080_8080;
        if high != 0 {
            return len + (high.trailing_zeros() / 8) as usize;
        }
        len += 8;
    }
    len + chunks
        .remainder()
        .iter()
        .take_while(|byte| byte.is_ascii())
        .count()
}

/// Validate one greedy field in the reverse direction.
#[inline]
pub(super) fn reverse_field_start(
    bytes: &[u8],
    mut end: usize,
    field: FieldDescriptor,
) -> (usize, usize) {
    let mut count = 0usize;
    while end > 0 && count < field.max {
        let last = bytes[end - 1];
        if last < 0x80 {
            if !in_ascii_mask(field.ascii_mask, last) {
                break;
            }
            end -= 1;
            count += 1;
            continue;
        }
        let mut previous = end - 1;
        while previous > 0 && bytes[previous] & 0xc0 == 0x80 {
            previous -= 1;
        }
        let byte = bytes[previous];
        let matches = if byte < 0x80 {
            in_ascii_mask(field.ascii_mask, byte)
        } else if field.ascii_only {
            false
        } else {
            (field.predicate)(super::unicode::decode_char(bytes, previous).0)
        };
        if !matches {
            break;
        }
        end = previous;
        count += 1;
    }
    (end, count)
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::path::Path;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum HelperClass {
        CoreKernel,
        DescriptorAdapter,
        MeasuredException,
    }

    #[derive(Clone, Copy)]
    struct Classification {
        class: HelperClass,
        rationale: &'static str,
    }

    const EXPECTED_HELPERS: &[&str] = &[
        "literal/ci_folded_literal_set.rs::count_folded_punctuated_literals#1",
        "literal/ci_literal_set.rs::count#1",
        "literal/ci_folded_literal_set.rs::count_folded_bare_suffix_literals#1",
        "literal/ci_folded_literal_set.rs::count_candidates#1",
        "literal/ci_folded_literal_set.rs::count#1",
        "literal/folded_prefix_set.rs::count#1",
        "literal/literal_set.rs::count#1",
        "literal/literal_set.rs::count#2",
        "literal/merged_literal_set.rs::count#1",
        "literal/literal_set.rs::count#3",
        "literal/literal_set.rs::count#4",
        "literal/literal_set.rs::count#5",
        "literal/literal_set.rs::count#6",
        "literal/literal_set.rs::count#7",
        "literal/literal_set.rs::count#8",
        "literal/literal_set.rs::count#9",
        "literal/literal_set.rs::count_literal_streams#1",
        "literal/aho_literal_set.rs::count#1",
        "literal/substring.rs::count#1",
        "literal/substring.rs::count_with_probe_scanner#1",
        "literal/substring.rs::count_with_byte_probe#1",
        "literal/fixed_field_scans.rs::count_fixed_prefix_tails#1",
        "literal/fixed_field_scans.rs::count_fixed_routes#1",
        "literal/delimited_scans.rs::count_delimited_word_lists#1",
        "literal/delimited_scans.rs::count_delimited_fields#1",
        "literal/delimited_scans.rs::count_two_delimited_fields#1",
        "literal/delimited_scans.rs::count_nested_delimited#1",
        "literal/delimited_scans.rs::count_quoted_delimited#1",
        "literal/delimited_scans.rs::count_whitespace_separated_delimited_fields#1",
        "literal/record_scans.rs::count_anchored_list_marker#1",
        "literal/fixed_field_scans.rs::count_two_fixed_unicode_fields#1",
        "literal/record_scans.rs::count_boundary_literals#1",
        "literal/fixed_field_scans.rs::count_boundary_fixed_class_branches#1",
        "literal/folded_boundary_literal_set.rs::count_folded_boundary_literals#1",
        "literal/stable_boundary_literal_set.rs::count_ascii_words#1",
        "literal/record_scans.rs::count_greedy_negated_ascii_range_or_range#1",
        "literal/record_scans.rs::count_bounded_ascii_letter_context#1",
        "literal/stable_boundary_literal_set.rs::count_stable_boundary_literals#1",
        "literal/stable_boundary_literal_set.rs::count_stable_folded_boundary_literals#1",
        "literal/record_scans.rs::count_prefix_any_end_fields#1",
        "literal/fixed_field_scans.rs::count_fixed_command_record#1",
        "literal/fixed_field_scans.rs::count_fixed_marker_record#1",
        "literal/record_scans.rs::count_line_record#1",
        "literal/record_scans.rs::count_line_identifier_fields#1",
        "literal/record_scans.rs::count_parenthesized_identifier_fields#1",
        "literal/delimited_scans.rs::count_whitespace_delimited_suffix#1",
        "literal/delimited_scans.rs::count_delimiter_lines#1",
        "literal/record_scans.rs::count_any#1",
        "literal/record_scans.rs::count_line_start_any#1",
        "literal/delimited_scans.rs::count_delimited#1",
        "literal/delimited_scans.rs::count_nonempty_delimited#1",
        "literal/delimited_scans.rs::count_escaped_delimited_class#1",
        "literal/numeric_scans.rs::count_exact_labeled_numeric_identifiers#1",
        "literal/numeric_scans.rs::count_labeled_numeric_identifiers#1",
        "literal/record_scans.rs::count_command_context#1",
        "literal/record_scans.rs::count_anchored_greedy_path#1",
        "literal/delimited_scans.rs::count_required_class_delimited#1",
        "literal/record_scans.rs::count_token_alternation#1",
        "literal/fixed_field_scans.rs::count_fixed_ascii_field_sequences#1",
        "literal/fixed_field_scans.rs::count_fixed_field_sequence#1",
        "literal/fixed_field_scans.rs::count_by_first_run#1",
        "literal/fixed_field_scans.rs::count_by_filter#1",
        "literal/fixed_field_scans.rs::count_fixed_single_fields#1",
        "literal/fixed_field_scans.rs::count_fixed_single_fields_reverse#1",
        "literal/numeric_scans.rs::count_suffix_decimal_fields#1",
        "literal/numeric_scans.rs::count_suffix_decimal_fields_simple#1",
        "literal/fixed_field_scans.rs::count_fixed_two_fields#1",
        "literal/fixed_field_scans.rs::count_fixed_field_sequences#1",
        "literal/fixed_field_scans.rs::count_merged_fixed_field_sequences#1",
        "literal/fixed_field_scans.rs::count_fixed_opener_field_sequences#1",
        "literal/fixed_field_scans.rs::count_fixed_byte_run_class#1",
        "literal/record_scans.rs::count_edge_path_literal#1",
        "literal/record_scans.rs::count_candidate_path_fields#1",
        "literal/record_scans.rs::count_three_ascii_fields#1",
        "literal/record_scans.rs::count_two_ascii_fields#1",
        "literal/fixed_field_scans.rs::count_folded_prefixed_ascii_tails#1",
        "literal/record_scans.rs::count_folded_opened_ascii_tails#1",
        "literal/class_scans.rs::count_folded_keyword_suffixes#1",
        "literal/keyword_phrase_candidate_set.rs::count_finite_keyword_phrases#1",
        "literal/keyword_phrase_candidate_set.rs::count_keyword_phrase_sequences#1",
        "literal/deterministic_phrase_set.rs::count_deterministic_phrases#1",
        "literal/shared_suffix_phrase_set.rs::count_shared_suffix_phrases#1",
        "literal/keyword_class_record_set.rs::count_keyword_class_records#1",
        "literal/reverse_literal_record.rs::count_reverse_literal_records#1",
        "literal/delimited_scans.rs::count_folded_keyword_delimited#1",
        "literal/class_scans.rs::count_newline_bounded_class#1",
        "literal/record_scans.rs::count_line_prefix_digits#1",
        "literal/record_scans.rs::count_anchored_segmented_path#1",
        "literal/record_scans.rs::count_anchored_identifier_list#1",
        "literal/record_scans.rs::count_anchored_optional_assignment#1",
        "literal/record_scans.rs::count_anchored_whitespace_record#1",
        "literal/delimited_scans.rs::count_paired_block_delimiters#1",
        "literal/record_scans.rs::count_paired_tags#1",
        "literal/record_scans.rs::count_markup_lazy_blocks#1",
        "literal/record_scans.rs::count_markup_excluded_fields#1",
        "literal/fixed_field_scans.rs::count_fixed_whitespace_literal#1",
        "literal/fixed_field_scans.rs::count_fixed_label_field#1",
        "literal/numeric_scans.rs::count_end_wrapped_numeric#1",
        "literal/numeric_scans.rs::count_folded_fixed_numeric_record#1",
        "literal/class_scans.rs::count_suffix_class_fields#1",
        "literal/class_scans.rs::count_folded_boundary_class_tokens#1",
        "literal/class_scans.rs::count_boundary_class_runs#1",
        "literal/class_scans.rs::count_ascii_boundary_word_runs#1",
        "literal/class_scans.rs::count_ascii_boundary_class_runs#1",
        "literal/class_scans.rs::count_ascii_word_class_runs#1",
        "literal/class_scans.rs::count_word_boundary_positions#1",
        "literal/class_scans.rs::count_boundary_class_runs_scanned#1",
        "literal/class_scans.rs::count_class_runs#1",
        "literal/class_scans.rs::count_class_segments#1",
        "literal/class_scans.rs::count_alternate_prefix_class_runs#1",
        "literal/ascii_edge_pair_table.rs::count_ascii_edge_pairs#1",
        "literal/numeric_scans.rs::count_whitespace_numeric_trailers#1",
        "literal/numeric_scans.rs::count_folded_labeled_numeric_tokens#1",
        "literal/record_scans.rs::count_anchored_folded_marker#1",
        "literal/record_scans.rs::count_two_excluded_fields#1",
        "literal/fixed_field_scans.rs::count_fixed_word_record#1",
        "literal/record_scans.rs::count_required_inner_fields#1",
        "literal/numeric_scans.rs::count_anchored_fixed_numeric_sequence#1",
        "literal/record_scans.rs::count_folded_tag_attributes#1",
        "literal/numeric_scans.rs::count_fixed_numeric_field_sequences#1",
        "literal/numeric_scans.rs::count_optional_numeric_field_sequences#1",
        "literal/numeric_scans.rs::count_centered_fixed_numeric_sequences#1",
        "literal/fixed_field_scans.rs::count_anchored_prefixed_fixed_sequences#1",
        "literal/class_scans.rs::count_common_prefix_class_suffixes#1",
        "literal/class_scans.rs::count_line_start_byte#1",
        "literal/record_scans.rs::count_disjoint_suffix_literals#1",
        "literal/disjoint_suffix_literals.rs::count#1",
        "literal/disjoint_suffix_literals.rs::count_literal#1",
        "literal/disjoint_suffix_literals.rs::count_shared_suffix#1",
        "literal/disjoint_suffix_literals.rs::count_with_shared_suffix#1",
        "literal/folded_prefix_searcher.rs::count#1",
        "literal/literal_run_searcher.rs::count#1",
        "literal/record_scans.rs::count_anchored_identifier_assignment#1",
        "literal/class_scans.rs::count_anchored_class_segments#1",
        "literal/numeric_scans.rs::count_anchored_numeric_product#1",
        "literal/record_scans.rs::count_anchored_requirement#1",
        "literal/class_scans.rs::count_capitalized_token_sequences#1",
        "literal/class_scans.rs::count_capitalized_token_sequences_with_whitespace#1",
        "literal/class_scans.rs::count_capitalized_token_sequences_impl#1",
        "literal/numeric_scans.rs::count_numeric_token_sequences#1",
        "literal/numeric_scans.rs::count_grouped_numeric_fields#1",
        "literal/delimited_scans.rs::count_delimited_spans#1",
        "literal/delimited_scans.rs::count_deterministic_delimited#1",
        "literal/placeholder_scanner.rs::count_placeholders#1",
        "literal/placeholder_scanner.rs::count_placeholders_fixed#1",
        "literal/placeholder_scanner.rs::count_placeholders_with#1",
        "literal/fixed_field_scans.rs::count_prefixed_class_tails#1",
        "literal/fixed_field_scans.rs::count_prefixed_class_tails2#1",
        "literal/fixed_field_scans.rs::count_prefixed_class_tails_with#1",
        "search.rs::count_matches#1",
        "search.rs::count_spans#1",
        "search.rs::count_spans_from#1",
        "search.rs::count_matches_rtl#1",
        "search.rs::count_match_ends#1",
        "simd/ascii_pair_set.rs::count#1",
        "simd/ascii_pair_set.rs::count_avx2#1",
        "simd/ascii_pair_set.rs::count_scalar#1",
        "simd/fixed_byte_set_scanner.rs::count_byte_set#1",
        "simd/fixed_byte_set_scanner.rs::count_byte#1",
        "simd/fixed_byte_set_scanner.rs::count_repeated_byte_runs#1",
        "simd/fixed_byte_set_scanner.rs::count_repeated_byte_runs_by_needle#1",
        "simd/fixed_byte_set_scanner.rs::count_byte_set_scalar#1",
        "simd/fixed_byte_set_scanner.rs::count_one_avx2#1",
        "simd/fixed_byte_set_scanner.rs::count_byte_set_avx2#1",
        "simd/fixed_byte_set_scanner.rs::count_byte_set_lanes_avx2#1",
        "simd/ci_teddy.rs::count#1",
        "simd/range_scanner.rs::count_runs#1",
        "simd/range_scanner.rs::count_runs_avx2#1",
        "simd/range_scanner.rs::count_qualified_runs#1",
        "simd/range_scanner.rs::count_qualified_runs_avx2#1",
        "simd/byte_class.rs::count_runs#1",
        "simd/byte_class.rs::count_runs_scalar#1",
        "simd/byte_class.rs::count_runs_avx2#1",
        "simd/class_counter.rs::count#1",
        "simd/class_counter.rs::count_scalar#1",
        "simd/class_counter.rs::count_avx2#1",
        "core/unicode.rs::count_unicode_word_runs#1",
        "core/dfa.rs::count_reverse_inner#1",
        "literal/deterministic_phrase_set.rs::count#1",
        "literal/deterministic_phrase_set.rs::count_out_of_line#1",
        "literal/literal_set.rs::count_dense_packed#1",
        "literal/literal_set.rs::count_from#1",
        "literal/literal_set.rs::count_pair_set#1",
        "literal/literal_set.rs::count_paired#1",
        "literal/literal_set.rs::count_single_prefix#1",
        "literal/literal_set.rs::count_single_probed#1",
        "literal/literal_set.rs::count_by_dense_suffix#1",
        "literal/merged_literal_set.rs::count_by_leads#1",
        "literal/merged_literal_set.rs::count_streams#1",
        "simd/class_counter.rs::count_dense#1",
        "simd/class_counter.rs::count_sparse#1",
        "simd/class_counter.rs::count_sparse_avx2#1",
        "simd/fixed_byte_set_scanner.rs::count_ascii_set_avx2#1",
    ];

    const CORE_HELPERS: &[&str] = &[
        "literal/ci_literal_set.rs::count#1",
        "literal/ci_folded_literal_set.rs::count_candidates#1",
        "literal/ci_folded_literal_set.rs::count#1",
        "literal/literal_set.rs::count#2",
        "literal/merged_literal_set.rs::count#1",
        "literal/literal_set.rs::count#3",
        "literal/literal_set.rs::count#4",
        "literal/literal_set.rs::count#5",
        "literal/literal_set.rs::count#6",
        "literal/literal_set.rs::count#7",
        "literal/literal_set.rs::count#8",
        "literal/literal_set.rs::count#9",
        "literal/literal_set.rs::count_literal_streams#1",
        "literal/aho_literal_set.rs::count#1",
        "literal/substring.rs::count#1",
        "literal/substring.rs::count_with_probe_scanner#1",
        "literal/substring.rs::count_with_byte_probe#1",
        "search.rs::count_matches#1",
        "search.rs::count_spans#1",
        "search.rs::count_spans_from#1",
        "search.rs::count_matches_rtl#1",
        "search.rs::count_match_ends#1",
        "simd/ascii_pair_set.rs::count#1",
        "simd/ascii_pair_set.rs::count_avx2#1",
        "simd/ascii_pair_set.rs::count_scalar#1",
        "simd/fixed_byte_set_scanner.rs::count_byte_set#1",
        "simd/fixed_byte_set_scanner.rs::count_byte#1",
        "simd/fixed_byte_set_scanner.rs::count_repeated_byte_runs#1",
        "simd/fixed_byte_set_scanner.rs::count_repeated_byte_runs_by_needle#1",
        "simd/fixed_byte_set_scanner.rs::count_byte_set_scalar#1",
        "simd/fixed_byte_set_scanner.rs::count_one_avx2#1",
        "simd/fixed_byte_set_scanner.rs::count_byte_set_avx2#1",
        "simd/fixed_byte_set_scanner.rs::count_byte_set_lanes_avx2#1",
        "simd/ci_teddy.rs::count#1",
        "simd/range_scanner.rs::count_runs#1",
        "simd/range_scanner.rs::count_runs_avx2#1",
        "simd/range_scanner.rs::count_qualified_runs#1",
        "simd/range_scanner.rs::count_qualified_runs_avx2#1",
        "simd/byte_class.rs::count_runs#1",
        "simd/byte_class.rs::count_runs_scalar#1",
        "simd/byte_class.rs::count_runs_avx2#1",
        "simd/class_counter.rs::count#1",
        "simd/class_counter.rs::count_scalar#1",
        "simd/class_counter.rs::count_avx2#1",
        "literal/deterministic_phrase_set.rs::count#1",
        "literal/deterministic_phrase_set.rs::count_out_of_line#1",
        "literal/literal_set.rs::count_dense_packed#1",
        "literal/literal_set.rs::count_from#1",
        "literal/literal_set.rs::count_pair_set#1",
        "literal/literal_set.rs::count_paired#1",
        "literal/literal_set.rs::count_single_prefix#1",
        "literal/literal_set.rs::count_single_probed#1",
        "literal/literal_set.rs::count_by_dense_suffix#1",
        "literal/merged_literal_set.rs::count_by_leads#1",
        "literal/merged_literal_set.rs::count_streams#1",
        "simd/class_counter.rs::count_dense#1",
        "simd/class_counter.rs::count_sparse#1",
        "simd/class_counter.rs::count_sparse_avx2#1",
        "simd/fixed_byte_set_scanner.rs::count_ascii_set_avx2#1",
        "core/dfa.rs::count_reverse_inner#1",
    ];

    const MEASURED_EXCEPTIONS: &[&str] = &["literal/literal_set.rs::count#1"];

    fn classification(helper: &str) -> Classification {
        if CORE_HELPERS.contains(&helper) {
            Classification {
                class: HelperClass::CoreKernel,
                rationale: "Reusable candidate, validation, SIMD, or non-overlap kernel selected by multiple count plans.",
            }
        } else if MEASURED_EXCEPTIONS.contains(&helper) {
            Classification {
                class: HelperClass::MeasuredException,
                rationale: "Retained direct LiteralSet find loop saves about ten retired instructions per match over iterator composition.",
            }
        } else {
            Classification {
                class: HelperClass::DescriptorAdapter,
                rationale: "Expression-data adapter for a deterministic grammar composed from shared search, field, boundary, or advancement primitives.",
            }
        }
    }

    fn visit_rust_files(directory: &Path, files: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(directory).expect("helpers directory is readable") {
            let path = entry.expect("helpers entry is readable").path();
            if path.is_dir() {
                visit_rust_files(&path, files);
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                files.push(path);
            }
        }
    }

    fn discovered_helpers() -> BTreeSet<String> {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/helpers");
        let core = Path::new(env!("CARGO_MANIFEST_DIR")).join("../regexity_core/src");
        let mut files = Vec::new();
        visit_rust_files(&root, &mut files);
        visit_rust_files(&core, &mut files);
        files.sort();

        let mut helpers = BTreeSet::new();
        for path in files {
            let source = fs::read_to_string(&path).expect("helper source is readable");
            let live = source
                .split_once("#[cfg(test)]\nmod tests")
                .map_or(source.as_str(), |(live, _)| live);
            let (source_prefix, relative) = match path.strip_prefix(&root) {
                Ok(relative) => ("", relative),
                Err(_) => (
                    "core/",
                    path.strip_prefix(&core)
                        .expect("helper belongs to core root"),
                ),
            };
            let relative = relative.to_string_lossy().replace('\\', "/");
            let mut occurrences = BTreeMap::<&str, usize>::new();
            for line in live.lines() {
                let Some(function) = line.find("fn count") else {
                    continue;
                };
                let prefix = line[..function].trim();
                if !prefix.is_empty()
                    && !prefix.split_whitespace().all(|token| {
                        token == "pub"
                            || token.starts_with("pub(")
                            || matches!(token, "const" | "unsafe" | "async")
                    })
                {
                    continue;
                }
                let name = line[function + 3..]
                    .split(|character: char| {
                        !(character.is_ascii_alphanumeric() || character == '_')
                    })
                    .next()
                    .expect("function name follows fn");
                let occurrence = occurrences.entry(name).or_default();
                *occurrence += 1;
                helpers.insert(format!("{source_prefix}{relative}::{name}#{occurrence}"));
            }
        }
        helpers
    }

    #[test]
    fn count_helper_inventory_is_exhaustive_and_classified() {
        let expected = EXPECTED_HELPERS
            .iter()
            .map(|helper| (*helper).to_owned())
            .collect::<BTreeSet<_>>();
        let discovered = discovered_helpers();
        let missing = expected.difference(&discovered).collect::<Vec<_>>();
        let unclassified = discovered.difference(&expected).collect::<Vec<_>>();
        assert!(
            missing.is_empty() && unclassified.is_empty(),
            "count helper inventory drifted; missing={missing:?}, unclassified={unclassified:?}"
        );

        let mut totals = [0usize; 3];
        for helper in &discovered {
            let classification = classification(helper);
            assert!(!classification.rationale.is_empty(), "{helper}");
            totals[match classification.class {
                HelperClass::CoreKernel => 0,
                HelperClass::DescriptorAdapter => 1,
                HelperClass::MeasuredException => 2,
            }] += 1;
        }
        assert_eq!(totals, [60, 132, 1]);
    }

    #[test]
    fn forward_and_reverse_field_kernels_preserve_scalar_bounds() {
        fn is_letter(character: char) -> bool {
            character.is_alphabetic()
        }

        let descriptor = super::FieldDescriptor {
            ascii_mask: ((1u128 << b'a') - (1u128 << b'A')) | ((1u128 << b'{') - (1u128 << b'a')),
            ascii_only: false,
            min: 2,
            max: 3,
            predicate: is_letter,
        };
        let bytes = "xéZ!".as_bytes();
        assert_eq!(super::forward_field_end(bytes, 0, descriptor), Some((4, 3)));
        assert_eq!(super::reverse_field_start(bytes, 4, descriptor), (0, 3));
        assert_eq!(super::forward_field_end(b"x!", 0, descriptor), None);
    }

    #[test]
    fn vector_field_prefixes_preserve_unicode_and_character_limits() {
        let ascii_mask = (0u8..=127)
            .filter(|byte| !byte.is_ascii_whitespace())
            .fold(0u128, |mask, byte| mask | (1 << byte));
        for len in [0, 7, 8, 15, 16, 17, 31, 32, 33, 47, 48, 49, 63, 64, 65] {
            for middle in ["", "éЖ界", " ", "\u{2003}", "é\u{2003}"] {
                let text = format!("{}{middle}tail", "a".repeat(len));
                for ascii_only in [false, true] {
                    for max in [0, 1, 7, 8, 15, 16, 17, 31, 32, 33, 65, usize::MAX] {
                        for min in [0, 2, 33] {
                            let descriptor = super::FieldDescriptor {
                                ascii_mask,
                                ascii_only,
                                min,
                                max,
                                predicate: |character| !character.is_whitespace(),
                            };
                            for from in [0, 1, 7, len, len + 2] {
                                if !text.is_char_boundary(from) {
                                    continue;
                                }
                                let mut end = from;
                                let mut count = 0;
                                for character in text[from..].chars().take(max) {
                                    if (ascii_only && !character.is_ascii())
                                        || character.is_whitespace()
                                    {
                                        break;
                                    }
                                    end += character.len_utf8();
                                    count += 1;
                                }
                                assert_eq!(
                                    super::forward_field_end(text.as_bytes(), from, descriptor),
                                    (count >= min).then_some((end, count)),
                                    "{len}, {middle:?}, {ascii_only}, {min}, {max}, {from}",
                                );
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn non_overlap_state_advances_to_the_accepted_end() {
        let mut state = super::ForwardCount::new();
        state.reject_byte(0);
        assert_eq!(state.from(), 1);
        state.accept_nonempty(2, 5);
        assert_eq!(state.from(), 5);
        assert_eq!(state.finish(), 1);
    }
}
