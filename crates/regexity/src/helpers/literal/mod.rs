//! Literal and literal-set scanners used as prefilters and as whole matchers.

mod aho_literal_set;
mod ci_folded_literal_set;
mod ci_literal_set;
mod folded_prefilter;
mod folded_prefix_set;
mod folded_start;
mod literal_set;
mod merged_literal_set;
mod packed_buckets;
mod partitioned_candidate_set;
mod prefilter;
mod prefix_candidates;
mod rare_probe;
mod set_prefilter;
mod substring;

pub(crate) use substring::find_literal;

pub use ci_literal_set::{
    CiFoldedLiteralSet, CiLiteralSet, count_folded_bare_suffix_literals,
    count_folded_punctuated_literals,
};
pub use folded_prefix_set::FoldedPrefixSet;
pub use folded_start::find_folded_start;
pub(crate) use literal_set::literal_probe_frequency;
pub use literal_set::{LiteralSet, MergedLiteralSet};
pub use prefilter::{AhoLiteralSet, FoldedPrefilter, PartitionedCandidateSet, Prefilter};
pub(crate) use rare_probe::RareProbe;
pub use set_prefilter::SetPrefilter;

mod ascii_edge_pair_table;
mod class_scans;
mod delimited_scans;
mod deterministic_phrase_set;
mod disjoint_suffix_literals;
mod fixed_field_scans;
mod folded_boundary_literal_set;
mod folded_prefix_searcher;
mod keyword_class_record_set;
mod keyword_phrase_candidate_set;
mod literal_run_searcher;
mod numeric_scans;
mod placeholder_scanner;
mod record_scans;
mod required_literals;
mod reverse_literal_record;
mod shared_suffix_phrase_set;
mod stable_boundary_literal_set;
pub use ascii_edge_pair_table::{
    AsciiEdgePairAlternative, AsciiEdgePairTable, count_ascii_edge_pairs,
};
pub use class_scans::{
    BoundaryFixedClassBranch, contains_boundary_class_run, contains_byte, contains_class_run,
    count_alternate_prefix_class_runs, count_anchored_class_segments,
    count_ascii_boundary_class_runs, count_ascii_boundary_word_runs, count_ascii_word_class_runs,
    count_boundary_class_runs, count_boundary_class_runs_scanned,
    count_capitalized_token_sequences, count_capitalized_token_sequences_with_whitespace,
    count_class_runs, count_class_segments, count_common_prefix_class_suffixes,
    count_folded_boundary_class_tokens, count_folded_keyword_suffixes, count_line_start_byte,
    count_newline_bounded_class, count_suffix_class_fields, count_word_boundary_positions,
    find_anchored_prefix_word, find_ascii_boundary_word_run, find_boundary_class_run,
    find_class_run, find_class_run_suffix, find_class_segments, find_end_captured_word_record,
    find_end_description_record, find_optional_path, find_word_ending_literal,
    find_word_or_punctuation_run, find_word_space_literal, find_word_space_literal_between,
    last_byte_from, matches_anchored_segmented_word,
};
pub use delimited_scans::{
    DelimitedField, DelimitedSpanBranch, DeterministicDelimitedAtom, DeterministicDelimitedBranch,
    count_delimited, count_delimited_fields, count_delimited_spans, count_delimited_word_lists,
    count_delimiter_lines, count_deterministic_delimited, count_escaped_delimited_class,
    count_folded_keyword_delimited, count_nested_delimited, count_nonempty_delimited,
    count_paired_block_delimiters, count_quoted_delimited, count_required_class_delimited,
    count_two_delimited_fields, count_whitespace_delimited_suffix,
    count_whitespace_separated_delimited_fields, find_bounded_delimited_punctuation, scan_back_to,
    scan_to, stop_prefix,
};
pub use deterministic_phrase_set::{
    DeterministicPhraseBranch, DeterministicPhraseSet, count_deterministic_phrases,
};
pub use disjoint_suffix_literals::DisjointSuffixLiterals;
pub use fixed_field_scans::{
    FixedAsciiFieldPiece, FixedFieldBranch, FixedFieldPiece, FoldedPrefixedAsciiTail,
    PrefixedClassTail, count_anchored_prefixed_fixed_sequences,
    count_boundary_fixed_class_branches, count_fixed_ascii_field_sequences,
    count_fixed_byte_run_class, count_fixed_command_record, count_fixed_field_sequence,
    count_fixed_field_sequences, count_fixed_label_field, count_fixed_marker_record,
    count_fixed_opener_field_sequences, count_fixed_prefix_tails, count_fixed_routes,
    count_fixed_single_fields, count_fixed_single_fields_reverse, count_fixed_two_fields,
    count_fixed_whitespace_literal, count_fixed_word_record, count_folded_prefixed_ascii_tails,
    count_merged_fixed_field_sequences, count_prefixed_class_tails, count_prefixed_class_tails2,
    count_two_fixed_unicode_fields, find_end_prefixed_class_run,
};
pub use folded_boundary_literal_set::{FoldedBoundaryLiteralSet, count_folded_boundary_literals};
pub use folded_prefix_searcher::{FoldedPrefixBranch, FoldedPrefixSearcher, find_folded_prefix};
pub use keyword_class_record_set::{KeywordClassRecordSet, count_keyword_class_records};
pub use keyword_phrase_candidate_set::{
    KeywordPhraseBranch, KeywordPhraseCandidateSet, KeywordPhrasePiece, WordRunSkip,
    ascii_word_run_end, count_finite_keyword_phrases, count_keyword_phrase_sequences,
    skip_word_run_candidates,
};
pub use literal_run_searcher::LiteralRunSearcher;
pub use numeric_scans::{
    LabeledNumericField, NumericTokenField, NumericTokenTail,
    count_anchored_fixed_numeric_sequence, count_anchored_numeric_product,
    count_centered_fixed_numeric_sequences, count_end_wrapped_numeric,
    count_exact_labeled_numeric_identifiers, count_fixed_numeric_field_sequences,
    count_folded_fixed_numeric_record, count_folded_labeled_numeric_tokens,
    count_grouped_numeric_fields, count_labeled_numeric_identifiers, count_numeric_token_sequences,
    count_optional_numeric_field_sequences, count_suffix_decimal_fields,
    count_suffix_decimal_fields_simple, count_whitespace_numeric_trailers,
};
pub use placeholder_scanner::{
    PlaceholderBranch, PlaceholderScanner, PlaceholderTail, count_placeholders,
    count_placeholders_fixed,
};
pub use record_scans::{
    AnchoredWhitespaceField, CommonPrefixClassSuffix, MarkupOpenerPiece,
    contains_folded_ascii_lead, count_anchored_folded_marker, count_anchored_greedy_path,
    count_anchored_identifier_assignment, count_anchored_identifier_list,
    count_anchored_list_marker, count_anchored_optional_assignment, count_anchored_requirement,
    count_anchored_segmented_path, count_anchored_whitespace_record, count_any,
    count_boundary_literals, count_bounded_ascii_letter_context, count_candidate_path_fields,
    count_command_context, count_disjoint_suffix_literals, count_edge_path_literal,
    count_folded_opened_ascii_tails, count_folded_tag_attributes,
    count_greedy_negated_ascii_range_or_range, count_line_identifier_fields,
    count_line_prefix_digits, count_line_record, count_line_start_any,
    count_markup_excluded_fields, count_markup_lazy_blocks, count_paired_tags,
    count_parenthesized_identifier_fields, count_prefix_any_end_fields,
    count_required_inner_fields, count_three_ascii_fields, count_token_alternation,
    count_two_ascii_fields, count_two_excluded_fields, find_greedy_any,
    find_greedy_any_literal_line, find_template_placeholder, find_whitespace_delimiter,
};
pub use required_literals::RequiredLiterals;
pub use reverse_literal_record::{ReverseLiteralRecord, count_reverse_literal_records};
pub use shared_suffix_phrase_set::{SharedSuffixPhraseSet, count_shared_suffix_phrases};
pub use stable_boundary_literal_set::{
    StableBoundaryLiteralSet, count_stable_boundary_literals, count_stable_folded_boundary_literals,
};

pub use substring::{
    Substring, SubstringRev, contains_short_literal_probe, contains_short_literal_probe_edges,
    rfind_byte, substring_probe_offset,
};
