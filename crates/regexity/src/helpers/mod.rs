//! Internal runtime helpers invoked by generated matchers.
//!
//! Everything in this module is plumbing the generated code calls directly. It
//! is not part of the public API and may change without notice; it is hidden
//! from the documentation via `#[doc(hidden)]` on the module declaration.

// SIMD primitives are the only code in the crate that uses `unsafe`; it is
// confined to this module (gated with `#[allow(unsafe_code)]`) while the rest of
// the crate stays `#![deny(unsafe_code)]`. Within the module it is down to three
// leaf loads, each taking a `&[u8; N]` so the "N in-bounds bytes" precondition is
// discharged by the type; see the module docs for why nothing else needs it.
#[expect(
    unsafe_code,
    reason = "the simd module is the sole place permitted unsafe; gated and property-tested"
)]
mod simd;

mod anchor;
mod backref;
mod case_fold;
mod count_kernel;
mod dfa;
mod frames;
mod general_category;
mod lazydfa;
mod literal;
mod memo;
mod nfa;
mod onepass;
mod pattern_bits;
mod rollback;
mod search;
mod shift_and;
mod trail;
mod unicode;
mod work_budget;

pub use anchor::{
    is_bol, is_bol_any, is_bol_any_paired, is_bol_crlf, is_end_z, is_end_z_any, is_eol, is_eol_any,
    is_eol_any_paired, is_eol_crlf,
};
pub use backref::{
    backref_backward, backref_backward_ci, backref_backward_ci_ascii, backref_forward,
    backref_forward_ci, backref_forward_ci_ascii,
};
pub use dfa::{
    DFA_DEAD, DFA_MATCH_FLAG, DfaOutcome, DfaSession, DfaSpanOutcome, DfaTables, decode_classes, decode_flags,
    decode_u16s, find_any_end, find_any_start as dfa_find_any_start, find_end,
    find_end_accelerated, find_end_dispatched, find_end_prefiltered, find_span, find_start, is_match as dfa_is_match,
    try_find_span,
};
pub use frames::Frames;
pub use lazydfa::{
    LazyDirTables, LazyOutcome, LazySession, LazySpanOutcome, LazyTables, MAX_LAZY_CACHE_STATES,
    decode_classes as lazydfa_decode_classes, decode_u32s as lazydfa_decode_u32s,
    find_any_start as lazydfa_find_any_start, find_end as lazydfa_find_end,
    find_span as lazydfa_find_span, find_start as lazydfa_find_start,
    try_find_span as lazydfa_try_find_span,
};
pub use literal::FoldedPrefixSet;
pub use literal::{
    AhoLiteralSet, AnchoredWhitespaceField, AsciiEdgePairAlternative, AsciiEdgePairTable,
    BoundaryFixedClassBranch, CiFoldedLiteralSet, CiLiteralSet, CommonPrefixClassSuffix,
    DelimitedField, DelimitedSpanBranch, DeterministicDelimitedAtom, DeterministicDelimitedBranch,
    DeterministicPhraseBranch, DeterministicPhraseSet, FixedAsciiFieldPiece, FixedFieldBranch,
    FixedFieldPiece, FoldedBoundaryLiteralSet, FoldedPrefilter, FoldedPrefixBranch,
    FoldedPrefixSearcher, FoldedPrefixedAsciiTail, KeywordClassRecordSet, KeywordPhraseBranch,
    KeywordPhraseCandidateSet, KeywordPhrasePiece, LabeledNumericField, LiteralRunSearcher,
    LiteralSet, MarkupOpenerPiece, MergedLiteralSet, NumericTokenField, NumericTokenTail,
    PartitionedCandidateSet, PlaceholderBranch, PlaceholderScanner, PlaceholderTail, Prefilter,
    PrefixedClassTail, ReverseLiteralRecord, SetPrefilter, SharedSuffixPhraseSet,
    StableBoundaryLiteralSet, Substring, contains_boundary_class_run, contains_byte,
    contains_class_run, contains_folded_ascii_lead, count_alternate_prefix_class_runs,
    count_anchored_class_segments, count_anchored_fixed_numeric_sequence,
    count_anchored_folded_marker, count_anchored_greedy_path, count_anchored_identifier_assignment,
    count_anchored_identifier_list, count_anchored_list_marker, count_anchored_numeric_product,
    count_anchored_optional_assignment, count_anchored_prefixed_fixed_sequences,
    count_anchored_requirement, count_anchored_segmented_path, count_anchored_whitespace_record,
    count_any, count_ascii_boundary_word_runs, count_ascii_edge_pairs, count_boundary_class_runs,
    count_boundary_class_runs_scanned, count_boundary_fixed_class_branches,
    count_boundary_literals, count_bounded_ascii_letter_context, count_candidate_path_fields,
    count_capitalized_token_sequences, count_capitalized_token_sequences_with_whitespace,
    count_centered_fixed_numeric_sequences, count_class_runs, count_class_segments,
    count_command_context, count_command_token_grammar, count_common_prefix_class_suffixes,
    count_delimited, count_delimited_fields, count_delimited_spans, count_delimited_word_lists,
    count_delimiter_lines, count_deterministic_delimited, count_deterministic_phrases,
    count_disjoint_suffix_literals, count_edge_path_literal, count_end_wrapped_numeric,
    count_escaped_delimited_class, count_exact_labeled_numeric_identifiers,
    count_finite_keyword_phrases, count_fixed_ascii_field_sequences, count_fixed_byte_run_class,
    count_fixed_command_record, count_fixed_field_sequence, count_fixed_field_sequences,
    count_fixed_label_field, count_fixed_marker_record, count_fixed_numeric_field_sequences,
    count_fixed_opener_field_sequences, count_fixed_prefix_tails, count_fixed_routes,
    count_fixed_single_fields, count_fixed_single_fields_reverse, count_fixed_two_fields,
    count_fixed_whitespace_literal, count_fixed_word_record, count_folded_bare_suffix_literals,
    count_folded_boundary_class_tokens, count_folded_boundary_literals,
    count_folded_fixed_numeric_record, count_folded_keyword_delimited,
    count_folded_keyword_suffixes, count_folded_labeled_numeric_tokens,
    count_folded_opened_ascii_tails, count_folded_prefixed_ascii_tails,
    count_folded_punctuated_literals, count_folded_tag_attributes,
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
pub use memo::Memo;
pub use nfa::{
    LOOK_END, LOOK_END_LINE, LOOK_END_LINE_ANY, LOOK_END_LINE_CRLF, LOOK_END_Z, LOOK_END_Z_ANY,
    LOOK_NOT_DOTNET_WORD_BOUNDARY, LOOK_NOT_JAVA_WORD_BOUNDARY,
    LOOK_NOT_PYTHON_ASCII_WORD_BOUNDARY, LOOK_NOT_PYTHON_WORD_BOUNDARY,
    LOOK_NOT_UNICODE_WORD_BOUNDARY, LOOK_NOT_WORD_BOUNDARY, LOOK_START, LOOK_START_LINE,
    LOOK_START_LINE_ANY, LOOK_START_LINE_CRLF, LOOK_UNICODE_WORD_BOUNDARY, LOOK_UNICODE_WORD_END,
    LOOK_UNICODE_WORD_START, LOOK_WORD_BOUNDARY, LOOK_WORD_BOUNDARY_DOTNET,
    LOOK_WORD_BOUNDARY_JAVA, LOOK_WORD_BOUNDARY_PYTHON, LOOK_WORD_END, LOOK_WORD_START, PIKE_BYTE,
    PIKE_BYTE_SPLIT, PIKE_LOOK, PIKE_MATCH, PIKE_SAVE, PIKE_SPLIT, PikeTables, decode_u32s,
    find_span as pike_find_span, find_span_captures as pike_find_span_captures,
    find_span_captures_indexed as pike_find_span_captures_indexed,
    find_span_captures_static as pike_find_span_captures_static,
    find_span_indexed as pike_find_span_indexed, find_span_static as pike_find_span_static,
    find_start as pike_find_start, find_start_indexed as pike_find_start_indexed,
};
pub use onepass::{
    ONEPASS_ABSENT, OnePassTables, decode_u32s as onepass_decode_u32s, find as onepass_find,
    find_span as onepass_find_span, find_unanchored as onepass_find_unanchored,
    is_match as onepass_is_match, is_match_unanchored as onepass_is_match_unanchored,
    next_start as onepass_next_start,
};
pub use pattern_bits::{INLINE_PATTERNS, PatternBits};
pub use rollback::Rollback;
pub use search::{
    Caps, IndexedSpanShortcut, build_captures, check_start, count_matches, count_matches_rtl,
    count_spans, count_spans_indexed as pike_count_spans_indexed,
    count_spans_indexed_prefix_shortcut as pike_count_spans_indexed_prefix_shortcut,
    count_spans_indexed_shortcut as pike_count_spans_indexed_shortcut, fill_locations,
    reset_match_start, run_backward_from, run_forward, run_forward_confirmed, run_forward_skip_run,
    sum_capture_span_bytes, sum_span_bytes, too_short,
};
pub(crate) use search::{captures_all, find_all, is_empty_match};
pub use shift_and::{
    shift_and_any, shift_and_any_utf8, shift_and_count, shift_and_count_lines, shift_and_find,
    shift_and_find_line, shift_and_find_prefiltered, shift_and_matches, shift_and_matches_utf8,
    shift_and_next_line,
};
pub(crate) use simd::find_ascii_long_word;
#[cfg(regexity_backend)]
pub use simd::selected_backend_name;
pub use simd::{
    AlternationCandidates, AsciiPairSet, BranchNeedle, CiSubstring, CiTeddy, FixedByteSetMatches,
    FixedByteSetScanner, RangeScanner, count_byte, count_byte_set, count_repeated_byte_runs,
    find_ascii_base64_32, find_ascii_word_end, find_byte_set,
};
pub use trail::Trail;
pub(crate) use unicode::step_forward;
pub use unicode::{
    ascii_case_folded_any, case_folded_any, classify_unicode_letter, count_unicode_word_runs,
    decode_char, find_letter_number_pairs, find_unicode_word_run, find_word_runs, in_category_mask,
    in_unicode_category, is_boundary, is_boundary_ascii, is_boundary_dotnet, is_boundary_java,
    is_boundary_python, is_digit, is_space, is_space_python, is_word_char, is_word_char_dotnet,
    is_word_char_python, is_word_end, is_word_end_ascii, is_word_start, is_word_start_ascii,
    prev_char_boundary, prev_pos,
};
pub use work_budget::{CPS_STEP_LIMIT, WorkBudget};
