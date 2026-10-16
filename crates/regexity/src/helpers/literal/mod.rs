//! Literal and literal-set scanners used as prefilters and as whole matchers.

mod ci_literal_set;
mod folded_prefix_set;
mod literal_set;
mod prefilter;
mod set_prefilter;
mod substring;

pub use ci_literal_set::{
    CiFoldedLiteralSet, CiLiteralSet, count_folded_bare_suffix_literals,
    count_folded_punctuated_literals,
};
pub use folded_prefix_set::FoldedPrefixSet;
pub use literal_set::{LiteralSet, MergedLiteralSet};
pub use prefilter::{AhoLiteralSet, FoldedPrefilter, PartitionedCandidateSet, Prefilter};
pub use set_prefilter::SetPrefilter;
pub use substring::{
    AnchoredWhitespaceField, AsciiEdgePairAlternative, AsciiEdgePairTable,
    BoundaryFixedClassBranch, CommonPrefixClassSuffix, DelimitedField, DelimitedSpanBranch,
    DeterministicDelimitedAtom, DeterministicDelimitedBranch, DeterministicPhraseBranch,
    DeterministicPhraseSet, FixedAsciiFieldPiece, FixedFieldBranch, FixedFieldPiece,
    FoldedBoundaryLiteralSet, FoldedPrefixBranch, FoldedPrefixSearcher, FoldedPrefixedAsciiTail,
    KeywordClassRecordSet, KeywordPhraseBranch, KeywordPhraseCandidateSet, KeywordPhrasePiece,
    LabeledNumericField, LiteralRunSearcher, MarkupOpenerPiece, NumericTokenField,
    NumericTokenTail, PlaceholderBranch, PlaceholderScanner, PlaceholderTail, PrefixedClassTail,
    ReverseLiteralRecord, SharedSuffixPhraseSet, StableBoundaryLiteralSet, Substring,
    contains_boundary_class_run, contains_byte, contains_class_run, contains_folded_ascii_lead,
    count_alternate_prefix_class_runs, count_anchored_class_segments,
    count_anchored_fixed_numeric_sequence, count_anchored_folded_marker,
    count_anchored_greedy_path, count_anchored_identifier_assignment,
    count_anchored_identifier_list, count_anchored_list_marker, count_anchored_numeric_product,
    count_anchored_optional_assignment, count_anchored_prefixed_fixed_sequences,
    count_anchored_requirement, count_anchored_segmented_path, count_anchored_whitespace_record,
    count_any, count_ascii_boundary_word_runs, count_ascii_edge_pairs, count_boundary_class_runs,
    count_boundary_class_runs_scanned, count_boundary_fixed_class_branches,
    count_boundary_literals, count_bounded_ascii_letter_context, count_candidate_path_fields,
    count_capitalized_token_sequences, count_capitalized_token_sequences_with_whitespace,
    count_centered_fixed_numeric_sequences, count_class_runs,
    count_class_segments, count_command_context, count_command_token_grammar,
    count_common_prefix_class_suffixes, count_delimited, count_delimited_fields,
    count_delimited_spans, count_delimited_word_lists, count_delimiter_lines,
    count_deterministic_delimited, count_deterministic_phrases, count_disjoint_suffix_literals,
    count_edge_path_literal, count_end_wrapped_numeric, count_escaped_delimited_class,
    count_exact_labeled_numeric_identifiers, count_finite_keyword_phrases,
    count_fixed_ascii_field_sequences, count_fixed_byte_run_class, count_fixed_command_record,
    count_fixed_field_sequence, count_fixed_field_sequences, count_fixed_label_field,
    count_fixed_marker_record, count_fixed_numeric_field_sequences,
    count_fixed_opener_field_sequences, count_fixed_prefix_tails, count_fixed_routes,
    count_fixed_single_fields, count_fixed_single_fields_reverse, count_fixed_two_fields,
    count_fixed_whitespace_literal, count_fixed_word_record, count_folded_boundary_class_tokens,
    count_folded_boundary_literals, count_folded_fixed_numeric_record,
    count_folded_keyword_delimited, count_folded_keyword_suffixes,
    count_folded_labeled_numeric_tokens, count_folded_opened_ascii_tails,
    count_folded_prefixed_ascii_tails, count_folded_tag_attributes,
    count_greedy_negated_ascii_range_or_range, count_grouped_numeric_fields,
    count_keyword_class_records, count_keyword_phrase_sequences, count_labeled_numeric_identifiers,
    count_line_identifier_fields, count_line_prefix_digits, count_line_record,
    count_line_start_any, count_line_start_byte, count_markup_excluded_fields,
    count_markup_lazy_blocks, count_merged_fixed_field_sequences, count_nested_delimited,
    count_newline_bounded_class, count_nonempty_delimited, count_numeric_token_sequences,
    count_optional_numeric_field_sequences, count_paired_block_delimiters, count_paired_tags,
    count_parenthesized_identifier_fields, count_placeholders, count_placeholders_fixed,
    count_prefix_any_end_fields, count_prefixed_class_tails, count_prefixed_class_tails2,
    count_quoted_delimited, count_required_class_delimited, count_required_inner_fields,
    count_reverse_literal_records, count_shared_suffix_phrases, count_stable_boundary_literals,
    count_stable_folded_boundary_literals, count_suffix_class_fields, count_suffix_decimal_fields,
    count_suffix_decimal_fields_simple, count_three_ascii_fields, count_token_alternation,
    count_two_ascii_fields, count_two_delimited_fields, count_two_excluded_fields,
    count_two_fixed_unicode_fields, count_whitespace_delimited_suffix,
    count_whitespace_numeric_trailers, count_whitespace_separated_delimited_fields,
    find_anchored_prefix_word, find_ascii_boundary_word_run, find_boundary_class_run,
    find_bounded_delimited_punctuation, find_class_run, find_class_run_suffix, find_class_segments,
    find_end_captured_word_record, find_end_description_record, find_end_prefixed_class_run,
    find_folded_prefix, find_greedy_any, find_optional_path, find_template_placeholder,
    find_word_ending_literal, find_word_or_punctuation_run, find_word_space_literal,
    find_word_space_literal_between, last_byte_from, matches_anchored_segmented_word, scan_back_to,
    scan_to,
};
