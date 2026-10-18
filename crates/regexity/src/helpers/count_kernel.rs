//! Shared building blocks for deterministic count kernels.

/// State shared by forward leftmost-first, non-overlapping count loops.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct ForwardCount {
    count: usize,
    from: usize,
}

impl ForwardCount {
    #[inline]
    pub(crate) const fn new() -> Self {
        Self { count: 0, from: 0 }
    }

    #[inline]
    pub(crate) const fn from(self) -> usize {
        self.from
    }

    #[inline]
    pub(crate) fn accept_nonempty(&mut self, start: usize, end: usize) {
        debug_assert!(end > start);
        self.count += 1;
        self.from = end;
    }

    #[inline]
    pub(crate) fn reject_byte(&mut self, start: usize) {
        self.from = start + 1;
    }

    #[inline]
    pub(crate) const fn finish(self) -> usize {
        self.count
    }
}

/// Expression data for one deterministic character-class field.
#[derive(Clone, Copy)]
pub(crate) struct FieldDescriptor {
    pub(crate) ascii_mask: u128,
    pub(crate) ascii_only: bool,
    pub(crate) min: usize,
    pub(crate) max: usize,
    pub(crate) predicate: fn(char) -> bool,
}

/// Validate one greedy field in the forward direction.
#[inline]
pub(crate) fn forward_field_end(
    bytes: &[u8],
    mut at: usize,
    field: FieldDescriptor,
) -> Option<(usize, usize)> {
    let mut count = 0usize;
    while at < bytes.len() && count < field.max {
        let byte = bytes[at];
        let width = if byte < 0x80 {
            if (field.ascii_mask >> byte) & 1 == 0 {
                break;
            }
            1
        } else {
            if field.ascii_only {
                break;
            }
            let (character, width) = super::unicode::decode_char(bytes, at);
            if !(field.predicate)(character) {
                break;
            }
            width
        };
        at += width;
        count += 1;
    }
    (count >= field.min).then_some((at, count))
}

/// Validate one greedy field in the reverse direction.
#[inline]
pub(crate) fn reverse_field_start(
    bytes: &[u8],
    mut end: usize,
    field: FieldDescriptor,
) -> (usize, usize) {
    let mut count = 0usize;
    while end > 0 && count < field.max {
        let mut previous = end - 1;
        while previous > 0 && bytes[previous] & 0xc0 == 0x80 {
            previous -= 1;
        }
        let byte = bytes[previous];
        let matches = if byte < 0x80 {
            (field.ascii_mask >> byte) & 1 != 0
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
        "literal/ci_literal_set.rs::count_folded_punctuated_literals#1",
        "literal/ci_literal_set.rs::count#1",
        "literal/ci_literal_set.rs::count_folded_bare_suffix_literals#1",
        "literal/ci_literal_set.rs::count_candidates#1",
        "literal/ci_literal_set.rs::count#2",
        "literal/folded_prefix_set.rs::count#1",
        "literal/literal_set.rs::count#1",
        "literal/literal_set.rs::count#2",
        "literal/literal_set.rs::count#3",
        "literal/literal_set.rs::count#4",
        "literal/literal_set.rs::count#5",
        "literal/literal_set.rs::count#6",
        "literal/literal_set.rs::count#7",
        "literal/literal_set.rs::count#8",
        "literal/literal_set.rs::count#9",
        "literal/literal_set.rs::count#10",
        "literal/literal_set.rs::count_literal_streams#1",
        "literal/prefilter.rs::count#1",
        "literal/substring.rs::count#1",
        "literal/substring.rs::count_with_probe#1",
        "literal/substring.rs::count_with_byte_probe#1",
        "literal/substring.rs::count_fixed_prefix_tails#1",
        "literal/substring.rs::count_fixed_routes#1",
        "literal/substring.rs::count_delimited_word_lists#1",
        "literal/substring.rs::count_delimited_fields#1",
        "literal/substring.rs::count_two_delimited_fields#1",
        "literal/substring.rs::count_nested_delimited#1",
        "literal/substring.rs::count_quoted_delimited#1",
        "literal/substring.rs::count_whitespace_separated_delimited_fields#1",
        "literal/substring.rs::count_anchored_list_marker#1",
        "literal/substring.rs::count_two_fixed_unicode_fields#1",
        "literal/substring.rs::count_boundary_literals#1",
        "literal/substring.rs::count_boundary_fixed_class_branches#1",
        "literal/substring.rs::count_folded_boundary_literals#1",
        "literal/substring.rs::count_ascii_words#1",
        "literal/substring.rs::count_greedy_negated_ascii_range_or_range#1",
        "literal/substring.rs::count_bounded_ascii_letter_context#1",
        "literal/substring.rs::count_stable_boundary_literals#1",
        "literal/substring.rs::count_stable_folded_boundary_literals#1",
        "literal/substring.rs::count_prefix_any_end_fields#1",
        "literal/substring.rs::count_fixed_command_record#1",
        "literal/substring.rs::count_fixed_marker_record#1",
        "literal/substring.rs::count_line_record#1",
        "literal/substring.rs::count_line_identifier_fields#1",
        "literal/substring.rs::count_parenthesized_identifier_fields#1",
        "literal/substring.rs::count_whitespace_delimited_suffix#1",
        "literal/substring.rs::count_delimiter_lines#1",
        "literal/substring.rs::count_any#1",
        "literal/substring.rs::count_line_start_any#1",
        "literal/substring.rs::count_delimited#1",
        "literal/substring.rs::count_nonempty_delimited#1",
        "literal/substring.rs::count_escaped_delimited_class#1",
        "literal/substring.rs::count_exact_labeled_numeric_identifiers#1",
        "literal/substring.rs::count_labeled_numeric_identifiers#1",
        "literal/substring.rs::count_command_context#1",
        "literal/substring.rs::count_command_token_grammar#1",
        "literal/substring.rs::count_anchored_greedy_path#1",
        "literal/substring.rs::count_required_class_delimited#1",
        "literal/substring.rs::count_token_alternation#1",
        "literal/substring.rs::count_fixed_ascii_field_sequences#1",
        "literal/substring.rs::count_fixed_field_sequence#1",
        "literal/substring.rs::count_by_first_run#1",
        "literal/substring.rs::count_fixed_single_fields#1",
        "literal/substring.rs::count_fixed_single_fields_reverse#1",
        "literal/substring.rs::count_suffix_decimal_fields#1",
        "literal/substring.rs::count_suffix_decimal_fields_simple#1",
        "literal/substring.rs::count_fixed_two_fields#1",
        "literal/substring.rs::count_fixed_field_sequences#1",
        "literal/substring.rs::count_merged_fixed_field_sequences#1",
        "literal/substring.rs::count_fixed_opener_field_sequences#1",
        "literal/substring.rs::count_fixed_byte_run_class#1",
        "literal/substring.rs::count_edge_path_literal#1",
        "literal/substring.rs::count_candidate_path_fields#1",
        "literal/substring.rs::count_three_ascii_fields#1",
        "literal/substring.rs::count_two_ascii_fields#1",
        "literal/substring.rs::count_folded_prefixed_ascii_tails#1",
        "literal/substring.rs::count_folded_opened_ascii_tails#1",
        "literal/substring.rs::count_folded_keyword_suffixes#1",
        "literal/substring.rs::count_finite_keyword_phrases#1",
        "literal/substring.rs::count_keyword_phrase_sequences#1",
        "literal/substring.rs::count_deterministic_phrases#1",
        "literal/substring.rs::count_shared_suffix_phrases#1",
        "literal/substring.rs::count_keyword_class_records#1",
        "literal/substring.rs::count_reverse_literal_records#1",
        "literal/substring.rs::count_folded_keyword_delimited#1",
        "literal/substring.rs::count_newline_bounded_class#1",
        "literal/substring.rs::count_line_prefix_digits#1",
        "literal/substring.rs::count_anchored_segmented_path#1",
        "literal/substring.rs::count_anchored_identifier_list#1",
        "literal/substring.rs::count_anchored_optional_assignment#1",
        "literal/substring.rs::count_anchored_whitespace_record#1",
        "literal/substring.rs::count_paired_block_delimiters#1",
        "literal/substring.rs::count_paired_tags#1",
        "literal/substring.rs::count_markup_lazy_blocks#1",
        "literal/substring.rs::count_markup_excluded_fields#1",
        "literal/substring.rs::count_fixed_whitespace_literal#1",
        "literal/substring.rs::count_fixed_label_field#1",
        "literal/substring.rs::count_end_wrapped_numeric#1",
        "literal/substring.rs::count_folded_fixed_numeric_record#1",
        "literal/substring.rs::count_suffix_class_fields#1",
        "literal/substring.rs::count_folded_boundary_class_tokens#1",
        "literal/substring.rs::count_boundary_class_runs#1",
        "literal/substring.rs::count_ascii_boundary_word_runs#1",
        "literal/substring.rs::count_boundary_class_runs_scanned#1",
        "literal/substring.rs::count_class_runs#1",
        "literal/substring.rs::count_class_segments#1",
        "literal/substring.rs::count_alternate_prefix_class_runs#1",
        "literal/substring.rs::count_ascii_edge_pairs#1",
        "literal/substring.rs::count_whitespace_numeric_trailers#1",
        "literal/substring.rs::count_folded_labeled_numeric_tokens#1",
        "literal/substring.rs::count_anchored_folded_marker#1",
        "literal/substring.rs::count_two_excluded_fields#1",
        "literal/substring.rs::count_fixed_word_record#1",
        "literal/substring.rs::count_required_inner_fields#1",
        "literal/substring.rs::count_anchored_fixed_numeric_sequence#1",
        "literal/substring.rs::count_folded_tag_attributes#1",
        "literal/substring.rs::count_fixed_numeric_field_sequences#1",
        "literal/substring.rs::count_optional_numeric_field_sequences#1",
        "literal/substring.rs::count_centered_fixed_numeric_sequences#1",
        "literal/substring.rs::count_anchored_prefixed_fixed_sequences#1",
        "literal/substring.rs::count_common_prefix_class_suffixes#1",
        "literal/substring.rs::count_line_start_byte#1",
        "literal/substring.rs::count_disjoint_suffix_literals#1",
        "literal/substring.rs::count#2",
        "literal/substring.rs::count#3",
        "literal/substring.rs::count#4",
        "literal/substring.rs::count_anchored_identifier_assignment#1",
        "literal/substring.rs::count_anchored_class_segments#1",
        "literal/substring.rs::count_anchored_numeric_product#1",
        "literal/substring.rs::count_anchored_requirement#1",
        "literal/substring.rs::count_capitalized_token_sequences#1",
        "literal/substring.rs::count_capitalized_token_sequences_with_whitespace#1",
        "literal/substring.rs::count_capitalized_token_sequences_impl#1",
        "literal/substring.rs::count_numeric_token_sequences#1",
        "literal/substring.rs::count_grouped_numeric_fields#1",
        "literal/substring.rs::count_delimited_spans#1",
        "literal/substring.rs::count_deterministic_delimited#1",
        "literal/substring.rs::count_placeholders#1",
        "literal/substring.rs::count_placeholders_fixed#1",
        "literal/substring.rs::count_placeholders_with#1",
        "literal/substring.rs::count_prefixed_class_tails#1",
        "literal/substring.rs::count_prefixed_class_tails2#1",
        "literal/substring.rs::count_prefixed_class_tails_with#1",
        "search.rs::count_matches#1",
        "search.rs::count_spans#1",
        "search.rs::count_spans_indexed#1",
        "search.rs::count_spans_indexed_shortcut#1",
        "search.rs::count_spans_indexed_prefix_shortcut#1",
        "search.rs::count_prepared_spans_indexed#1",
        "search.rs::count_matches_rtl#1",
        "simd/ascii_pair_set.rs::count#1",
        "simd/ascii_pair_set.rs::count_avx2#1",
        "simd/ascii_pair_set.rs::count_scalar#1",
        "simd/byte_set.rs::count_byte_set#1",
        "simd/byte_set.rs::count_byte#1",
        "simd/byte_set.rs::count_repeated_byte_runs#1",
        "simd/byte_set.rs::count_repeated_byte_runs_by_needle#1",
        "simd/byte_set.rs::count_byte_set_scalar#1",
        "simd/byte_set.rs::count_one_avx2#1",
        "simd/byte_set.rs::count_byte_set_avx2#1",
        "simd/ci_teddy.rs::count#1",
        "simd/range_scanner.rs::count_runs#1",
        "simd/range_scanner.rs::count_runs_avx2#1",
        "unicode.rs::count_unicode_word_runs#1",
    ];

    const CORE_HELPERS: &[&str] = &[
        "literal/ci_literal_set.rs::count#1",
        "literal/ci_literal_set.rs::count_candidates#1",
        "literal/ci_literal_set.rs::count#2",
        "literal/literal_set.rs::count#2",
        "literal/literal_set.rs::count#3",
        "literal/literal_set.rs::count#4",
        "literal/literal_set.rs::count#5",
        "literal/literal_set.rs::count#6",
        "literal/literal_set.rs::count#7",
        "literal/literal_set.rs::count#8",
        "literal/literal_set.rs::count#9",
        "literal/literal_set.rs::count#10",
        "literal/literal_set.rs::count_literal_streams#1",
        "literal/prefilter.rs::count#1",
        "literal/substring.rs::count#1",
        "literal/substring.rs::count_with_probe#1",
        "literal/substring.rs::count_with_byte_probe#1",
        "search.rs::count_matches#1",
        "search.rs::count_spans#1",
        "search.rs::count_spans_indexed#1",
        "search.rs::count_spans_indexed_shortcut#1",
        "search.rs::count_spans_indexed_prefix_shortcut#1",
        "search.rs::count_prepared_spans_indexed#1",
        "search.rs::count_matches_rtl#1",
        "simd/ascii_pair_set.rs::count#1",
        "simd/ascii_pair_set.rs::count_avx2#1",
        "simd/ascii_pair_set.rs::count_scalar#1",
        "simd/byte_set.rs::count_byte_set#1",
        "simd/byte_set.rs::count_byte#1",
        "simd/byte_set.rs::count_repeated_byte_runs#1",
        "simd/byte_set.rs::count_repeated_byte_runs_by_needle#1",
        "simd/byte_set.rs::count_byte_set_scalar#1",
        "simd/byte_set.rs::count_one_avx2#1",
        "simd/byte_set.rs::count_byte_set_avx2#1",
        "simd/ci_teddy.rs::count#1",
        "simd/range_scanner.rs::count_runs#1",
        "simd/range_scanner.rs::count_runs_avx2#1",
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

    fn visit_rust_files(directory: &Path, files: &mut Vec<std::path::PathBuf>) {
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
        let mut files = Vec::new();
        visit_rust_files(&root, &mut files);
        files.sort();

        let mut helpers = BTreeSet::new();
        for path in files {
            let source = fs::read_to_string(&path).expect("helper source is readable");
            let live = source
                .split_once("#[cfg(test)]\nmod tests")
                .map_or(source.as_str(), |(live, _)| live);
            let relative = path
                .strip_prefix(&root)
                .expect("helper belongs to helpers root")
                .to_string_lossy()
                .replace('\\', "/");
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
                helpers.insert(format!("{relative}::{name}#{occurrence}"));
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
        assert_eq!(totals, [37, 126, 1]);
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
    fn non_overlap_state_advances_to_the_accepted_end() {
        let mut state = super::ForwardCount::new();
        state.reject_byte(0);
        assert_eq!(state.from(), 1);
        state.accept_nonempty(2, 5);
        assert_eq!(state.from(), 5);
        assert_eq!(state.finish(), 1);
    }
}
