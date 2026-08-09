use super::{
    AlternatePrefixClassRunCount, AnchoredAlternativeCount, AnchoredBoundedClassCount,
    AnchoredBoundedRunCount, AnchoredClassEnvelopeCount, AnchoredClassSegmentsCount, AnchoredCount,
    AnchoredFieldValidatorCount, AnchoredFoldedMarkerCount, AnchoredGreedyPathCount,
    AnchoredIdentifierAssignmentCount, AnchoredNumericProductCount, AnchoredPrefixValidationCount,
    AnchoredRunTailCount, AnchoredSegmentedPathCount, BoundaryClassRunCount,
    BoundaryClassSuffixCount, BoundaryDigitMarkerSuffixCount, BoundaryFixedClassCount,
    BoundaryKind, BoundaryLiteralCount, BoundaryNumericFieldsCount, BoundaryPrefixedClassTailCount,
    BoundaryWordSuffixCount, BoundedAsciiLetterContextCount, BoundedNumericSuffixCount,
    BranchKeywordPhraseCount, CandidatePathFieldCount, CapitalizedTokenSequenceCount, CharClass,
    ClassNullableGreedySuffixCount, ClassRunCount, ClassRunSuffixCount, ClassSegmentsCount,
    CommandContextCount, CompactLiteralAlternationCount, CountLowering, DelimitedFieldCountPlan,
    DelimitedSpanCountPlan, DelimitedWordListCount, DelimiterLineCount,
    DeterministicDelimitedCountPlan, DeterministicIdentifierFieldCount,
    DeterministicNumericSequenceCount, DirectAnchoredStartCount, EdgePairAlternationCount,
    EdgePathLiteralCount, EmitContext, Emitter, EndClassLiteralCount, EndWrappedNumericCount,
    EscapedDelimitedClassCount, FiniteKeywordPhraseCount, FixedByteRunClassCount,
    FixedCommandRecordCount, FixedLabelFieldCount, FixedMarkerRecordCount, FixedOpenerFieldCount,
    FixedPrefixTailCount, FixedPrefixTwoFieldCount, FixedRouteCount, FixedWhitespaceLiteralCount,
    FixedWordRecordCount, FoldedBoundaryClassTokenCount, FoldedFixedNumericRecordCount,
    FoldedKeywordDelimitedCount, FoldedKeywordSuffixCount, FoldedLabeledNumericTokenCount,
    FoldedPrefixedAsciiTailCount, FoldedTagAttributeCount, GreedyAnyLiteralChainCount,
    GreedyAnyLiteralCount, GreedyClassSegmentCount, GreedyNegatedRangeAlternationCount,
    GuardedNullableGreedySuffixCount, HeterogeneousLiteralAlternationCount, Ident,
    IndependentEndLiteralCount, InnerAssignmentCount, KeywordTokenTailCount,
    LabeledNumericIdentifierCount, LineRecordCount, Literal, MarkupExcludedFieldsCount,
    MarkupLazyBlockCount, MaximalClassRunCount, MixedGapAlternationCount, MixedOpenerAtomCount,
    ModifiedKeywordCount, NestedDelimitedCountPlan, NewlineCandidateCount, Node,
    NullableGreedySuffixCount, PairedBlockDelimiterCount, PairedTagCount, PathOpenerCount,
    PlaceholderCount, PrefixAnyEndCount, PrefixSuffixClassAlternationCount, PrefixedClassTailCount,
    QuotedDelimitedCountPlan, Rc, RepeatedDelimitedCoreCount, RequiredClassDelimitedCount,
    RequiredInnerFieldCount, ReverseAlternativeRunCount, ReverseEndClassFieldCount,
    ReverseEndFiniteCount, ReverseEndWordCount, ReverseIdentifierParamCount,
    ReverseNumericFieldCount, SharedAnchoredPrefixCount, SuffixClassFieldCount,
    SuffixDecimalFieldCount, TokenAlternationCount, TokenStream, TwoExcludedFieldCount,
    UnicodeFoldedAlternationCount, UnicodeNullableGreedySuffixCount, UnitFallbackGreedySuffixCount,
    WhitespaceDelimitedSuffixCount, WhitespaceNumericTrailerCount,
    WhitespaceSeparatedDelimitedFieldsPlan, emit_disjoint_field_literal_count,
    emit_greedy_any_literal_chain_count, end_anchor_kind, end_count_terminal_guard,
    end_reverse_probe_guard, fixed_terminal_alternatives, format_ident,
    lower_alternate_prefix_class_run, lower_alternation_prefix, lower_anchored,
    lower_anchored_bounded_class, lower_anchored_bounded_run, lower_anchored_class_envelope,
    lower_anchored_class_segments, lower_anchored_field_validator, lower_anchored_folded_marker,
    lower_anchored_greedy_path, lower_anchored_identifier_assignment,
    lower_anchored_numeric_product, lower_anchored_prefix_validation, lower_anchored_run_tail,
    lower_anchored_segmented_path, lower_anchored_with_entry, lower_boundary_class_run,
    lower_boundary_class_suffix, lower_boundary_digit_marker_suffix, lower_boundary_fixed_class,
    lower_boundary_literal, lower_boundary_numeric_fields, lower_boundary_prefixed_class_tail,
    lower_boundary_word_suffix, lower_bounded_ascii_letter_context, lower_bounded_dfa,
    lower_bounded_numeric_suffix, lower_branch_keyword_phrase, lower_byte_run,
    lower_candidate_path_field, lower_capitalized_token_sequence, lower_captured_exact_literal_set,
    lower_class_greedy_suffix, lower_class_run, lower_class_run_suffix, lower_class_segments,
    lower_command_context, lower_compact_literal_alternation, lower_count_suffix, lower_custom_cps,
    lower_delimited, lower_delimited_field, lower_delimited_span, lower_delimited_word_list,
    lower_delimiter_line, lower_deterministic_delimited, lower_deterministic_identifier_field,
    lower_deterministic_numeric_sequence, lower_dfa_fallback, lower_direct_anchored_start,
    lower_disjoint_class_literals, lower_disjoint_fixed_class_runs, lower_edge_pair_alternation,
    lower_edge_path_literal, lower_end_anchored, lower_end_anchored_reverse,
    lower_end_class_literal, lower_end_wrapped_numeric, lower_end_z_anchored,
    lower_end_z_anchored_with_entry, lower_endpoint_classes, lower_escaped_delimited_class,
    lower_finite_keyword_phrase, lower_fixed_byte_run_class, lower_fixed_class_run,
    lower_fixed_command_record, lower_fixed_label_field, lower_fixed_marker_record,
    lower_fixed_opener_field, lower_fixed_prefix_tail, lower_fixed_prefix_two_field,
    lower_fixed_route, lower_fixed_whitespace_literal, lower_fixed_word_record,
    lower_folded_boundary_class_token, lower_folded_fixed_numeric_record,
    lower_folded_keyword_delimited, lower_folded_keyword_suffix,
    lower_folded_labeled_numeric_token, lower_folded_prefixed_ascii_tail,
    lower_folded_tag_attribute, lower_greedy_any_literal, lower_greedy_class_segment,
    lower_greedy_negated_range_alternation, lower_guarded_deterministic, lower_guarded_dfa,
    lower_guarded_nullable_greedy_suffix, lower_heterogeneous_literal_alternation,
    lower_independent_end_literal, lower_initial_class, lower_initial_empty_literals,
    lower_inner_assignment, lower_keyword_token_tail, lower_labeled_numeric_identifier,
    lower_line_record, lower_line_spanning, lower_line_start_class, lower_literal_span,
    lower_markup_excluded_fields, lower_markup_lazy_block, lower_maximal_class_run,
    lower_mixed_gap_alternation, lower_mixed_opener_atom, lower_modified_keyword,
    lower_multi_delimited, lower_nested_delimited, lower_newline_candidate,
    lower_nullable_greedy_suffix, lower_paired_block_delimiter, lower_paired_class,
    lower_paired_tag, lower_path_opener, lower_placeholder, lower_prefix_any_end,
    lower_prefix_suffix_class_alternation, lower_prefixed_class_tail, lower_quoted_delimited,
    lower_repeated_delimited_core, lower_required_class_delimited, lower_required_inner_field,
    lower_reverse_alternative_run, lower_reverse_end, lower_reverse_end_class_field,
    lower_reverse_end_finite, lower_reverse_end_word, lower_reverse_identifier_param,
    lower_reverse_numeric_field, lower_shared_anchored_prefix, lower_shared_span,
    lower_single_class, lower_small_ascii_run, lower_suffix_class_field,
    lower_suffix_decimal_field, lower_token_alternation, lower_two_excluded_field,
    lower_unicode_folded_alternation, lower_unicode_nullable_greedy_suffix,
    lower_unit_fallback_greedy_suffix, lower_whitespace_delimited_suffix,
    lower_whitespace_numeric_trailer, lower_whitespace_separated_delimited_fields,
    lower_zero_width_boundary, open_count_with, quote, renamed_count_entry,
    unconditional_end_match,
};

/// Every count family the general route can lower, as the analysis it would
/// lower *from* rather than as tokens it has already built (P7).
///
/// One variant per family, each carrying that family's own recognizer output
/// and nothing else, so a candidate costs a plan-sized allocation to offer
/// and produces tokens only when [`CountPortfolio`](super::CountPortfolio) selects it. The order
/// here is the enum's own; the order that decides ties is the order
/// `offer_count_plans!` offers them in.
pub(super) enum RegexCountBody {
    AnchoredAlternative(Box<AnchoredAlternativeCount>),
    CapturedExactLiteralSet(Vec<String>, bool),
    CapturedDisjointSuffixLiterals(Vec<u8>, Vec<u8>),
    DirectAnchoredStart(Box<DirectAnchoredStartCount>),
    AnchoredFoldedMarker(Box<AnchoredFoldedMarkerCount>),
    AnchoredBoundedRun(Box<AnchoredBoundedRunCount>),
    AnchoredBoundedClass(Box<AnchoredBoundedClassCount>),
    AnchoredClassEnvelope(Box<AnchoredClassEnvelopeCount>),
    AnchoredIdentifierAssignment(Box<AnchoredIdentifierAssignmentCount>),
    AnchoredClassSegments(Box<AnchoredClassSegmentsCount>),
    AnchoredNumericProduct(Box<AnchoredNumericProductCount>),
    AnchoredPrefixValidation(Box<AnchoredPrefixValidationCount>),
    SharedAnchoredPrefix(Box<SharedAnchoredPrefixCount>),
    AnchoredRunTail(Box<AnchoredRunTailCount>),
    AnchoredSegmentedPath(Box<AnchoredSegmentedPathCount>),
    AnchoredGreedyPath(Box<AnchoredGreedyPathCount>),
    AnchoredFieldValidator(Box<AnchoredFieldValidatorCount>),
    Anchored(AnchoredCount),
    EndAnchored,
    /// Unanchored pattern ending with `EndZ` or `EndZAny` (`$` outside
    /// multiline in `DotNet`, Java, Python, Perl, PCRE, Ruby), counted via the
    /// reverse DFA of its `AnchorKind::End` rewrite with exact handling for a
    /// trailing line terminator.
    EndZAnchored,
    /// [`RegexCountBody::EndAnchored`], but through the reverse backend
    /// (P10) rather than a forward scan from byte zero. The module is emitted
    /// only after this family wins the count portfolio, so an unselected
    /// reverse candidate contributes no production tokens. Its `is_match`
    /// walks the mirrored automaton backward from the fixed end the anchor
    /// implies instead of retrying `run_from` at every start position.
    EndAnchoredReverse(Ident),
    CountSuffix(Ident),
    LineSpanning,
    /// Delegates to the span-only module, with the body of that module's
    /// optimized count when it calls one.
    SharedSpan(Ident, Option<TokenStream>),
    GuardedDfa(Option<u8>),
    GuardedDeterministic,
    GreedyAnyLiteralChain(Box<GreedyAnyLiteralChainCount>),
    CustomCps,
    EndWrappedNumeric(Box<EndWrappedNumericCount>),
    IndependentEndLiteral(Box<IndependentEndLiteralCount>),
    ReverseEndFinite(Box<ReverseEndFiniteCount>),
    ReverseNumericField(Box<ReverseNumericFieldCount>),
    ReverseEndWord(Box<ReverseEndWordCount>),
    ReverseAlternativeRun(Box<ReverseAlternativeRunCount>),
    ReverseIdentifierParam(Box<ReverseIdentifierParamCount>),
    ReverseEndClassField(Box<ReverseEndClassFieldCount>),
    ReverseEnd,
    BoundaryLiteral(Box<BoundaryLiteralCount>),
    TokenAlternation(Box<TokenAlternationCount>),
    FiniteKeywordPhrase(Box<FiniteKeywordPhraseCount>),
    BranchKeywordPhrase(Box<BranchKeywordPhraseCount>),
    HeterogeneousLiteralAlternation(Box<HeterogeneousLiteralAlternationCount>),
    CompactLiteralAlternation(Box<CompactLiteralAlternationCount>),
    EdgePathLiteral(Box<EdgePathLiteralCount>),
    FixedWhitespaceLiteral(Box<FixedWhitespaceLiteralCount>),
    ByteRun(u8, u32),
    LineStartClass(Vec<u8>),
    ZeroWidthLine(u8),
    ZeroWidthBoundary(BoundaryKind),
    InitialEmptyLiterals(Vec<String>),
    NewlineCandidate(Box<NewlineCandidateCount>),
    CapitalizedTokenSequence(Box<CapitalizedTokenSequenceCount>),
    BoundaryFixedClass(Box<BoundaryFixedClassCount>),
    BoundaryClassSuffix(Box<BoundaryClassSuffixCount>),
    BoundaryWordSuffix(Box<BoundaryWordSuffixCount>),
    RepeatedDelimitedCore(Box<RepeatedDelimitedCoreCount>),
    BoundaryPrefixedClassTail(Box<BoundaryPrefixedClassTailCount>),
    FixedByteRunClass(Box<FixedByteRunClassCount>),
    MaximalClassRun(Box<MaximalClassRunCount>),
    FixedClassRun(Box<CharClass>, u32),
    DisjointFixedClassRuns(Vec<(CharClass, u32)>),
    DisjointClassLiterals(Box<CharClass>, Vec<String>),
    PairedClass(Box<CharClass>, [u8; 2]),
    ClassRunSuffix(Box<ClassRunSuffixCount>),
    SmallAsciiRun(Vec<u8>, u32),
    SingleClass(Box<CharClass>),
    InitialClass(Box<CharClass>, Box<CharClass>),
    EndpointClasses(Box<[Vec<CharClass>; 2]>),
    DeterministicNumericSequence(Box<DeterministicNumericSequenceCount>),
    BoundaryNumericFields(Box<BoundaryNumericFieldsCount>),
    EdgePairAlternation(Box<EdgePairAlternationCount>),
    LiteralSpan(Ident),
    Delimited(Vec<u8>, Vec<u8>),
    FoldedFixedNumericRecord(Box<FoldedFixedNumericRecordCount>),
    FoldedLabeledNumericToken(Box<FoldedLabeledNumericTokenCount>),
    FoldedBoundaryClassToken(Box<FoldedBoundaryClassTokenCount>),
    ClassRun(Box<ClassRunCount>),
    BoundaryClassRun(Box<BoundaryClassRunCount>),
    ClassSegments(Box<ClassSegmentsCount>),
    AsciiPrefixRuns(Box<super::super::count::ascii_prefix_runs::AsciiPrefixRunsCount>),
    WhitespaceNumericTrailer(Box<WhitespaceNumericTrailerCount>),
    AlternatePrefixClassRun(Box<AlternatePrefixClassRunCount>),
    SuffixClassField(Box<SuffixClassFieldCount>),
    FixedLabelField(Box<FixedLabelFieldCount>),
    TwoExcludedField(Box<TwoExcludedFieldCount>),
    FixedWordRecord(Box<FixedWordRecordCount>),
    WhitespaceSeparatedDelimitedFields(Box<WhitespaceSeparatedDelimitedFieldsPlan>),
    QuotedDelimited(Box<QuotedDelimitedCountPlan>),
    FixedRoute(Box<FixedRouteCount>),
    NestedDelimited(Box<NestedDelimitedCountPlan>),
    DelimitedWordList(Box<DelimitedWordListCount>),
    DelimitedField(Box<DelimitedFieldCountPlan>),
    PairedTag(Box<PairedTagCount>),
    MarkupLazyBlock(Box<MarkupLazyBlockCount>),
    MarkupExcludedFields(Box<MarkupExcludedFieldsCount>),
    FoldedTagAttribute(Box<FoldedTagAttributeCount>),
    RequiredInnerField(Box<RequiredInnerFieldCount>),
    InnerAssignment(Box<InnerAssignmentCount>),
    DelimiterLine(Box<DelimiterLineCount>),
    RequiredClassDelimited(Box<RequiredClassDelimitedCount>),
    MixedGapAlternation(Box<MixedGapAlternationCount>),
    ModifiedKeyword(Box<ModifiedKeywordCount>, Option<Ident>),
    PrefixAnyEnd(Box<PrefixAnyEndCount>),
    GreedyAnyLiteral(Box<GreedyAnyLiteralCount>),
    NullableGreedySuffix(NullableGreedySuffixCount),
    GuardedNullableGreedySuffix(GuardedNullableGreedySuffixCount),
    UnicodeNullableGreedySuffix(UnicodeNullableGreedySuffixCount),
    UnitFallbackGreedySuffix(Box<UnitFallbackGreedySuffixCount>),
    ClassNullableGreedySuffix(Box<ClassNullableGreedySuffixCount>),
    GreedyClassSegment(Box<GreedyClassSegmentCount>),
    GreedyNegatedRangeAlternation(Box<GreedyNegatedRangeAlternationCount>),
    BoundedAsciiLetterContext(Box<BoundedAsciiLetterContextCount>),
    EndClassLiteral(Box<EndClassLiteralCount>),
    PrefixSuffixClassAlternation(Box<PrefixSuffixClassAlternationCount>),
    MixedOpenerAtom(Box<MixedOpenerAtomCount>),
    EscapedDelimitedClass(Box<EscapedDelimitedClassCount>),
    CommandContext(Box<CommandContextCount>),
    Placeholder(Box<PlaceholderCount>),
    DelimitedSpan(Box<DelimitedSpanCountPlan>),
    DeterministicDelimited(Box<DeterministicDelimitedCountPlan>),
    CandidatePathField(Box<CandidatePathFieldCount>),
    FixedPrefixTail(Box<FixedPrefixTailCount>),
    FixedPrefixTwoField(Box<FixedPrefixTwoFieldCount>),
    PrefixedClassTail(Box<PrefixedClassTailCount>),
    MultiDelimited(Vec<String>, bool, Vec<u8>),
    PathOpener(Box<PathOpenerCount>),
    FixedCommandRecord(Box<FixedCommandRecordCount>),
    FixedMarkerRecord(Box<FixedMarkerRecordCount>),
    LineRecord(Box<LineRecordCount>),
    DeterministicIdentifierField(Box<DeterministicIdentifierFieldCount>),
    WhitespaceDelimitedSuffix(Box<WhitespaceDelimitedSuffixCount>),
    PairedBlockDelimiter(Box<PairedBlockDelimiterCount>),
    KeywordTokenTail(Box<KeywordTokenTailCount>),
    FoldedPrefixedAsciiTail(Box<FoldedPrefixedAsciiTailCount>),
    FoldedKeywordDelimited(Box<FoldedKeywordDelimitedCount>),
    FoldedKeywordSuffix(Box<FoldedKeywordSuffixCount>),
    LabeledNumericIdentifier(Box<LabeledNumericIdentifierCount>),
    BoundedNumericSuffix(Box<BoundedNumericSuffixCount>),
    AlternationPrefix(Vec<String>, bool),
    UnicodeFoldedAlternation(Box<UnicodeFoldedAlternationCount>),
    FixedOpenerField(Rc<FixedOpenerFieldCount>),
    BoundaryDigitMarkerSuffix(Box<BoundaryDigitMarkerSuffixCount>),
    SuffixDecimalField(Box<SuffixDecimalFieldCount>),
    DfaFallback,
    Empty,
    BoundedDfa,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "these independent semantic switches cannot be represented as exclusive states"
)]
/// Everything a selected count family's lowering may read.
///
/// A family reaches this only after it has won, so every field here is
/// analysis the emitter already had rather than tokens built on its behalf:
/// the shared emitter, the pattern's options, the guards the count entry
/// point opens with, and the route fragments the two families that call back
/// into the primary matcher splice.
pub(super) struct RegexCountContext<'a> {
    pub(super) emitter: &'a mut Emitter,
    pub(super) opts: &'a EmitContext,
    pub(super) budgeted: bool,
    pub(super) has_count_dfa: bool,
    pub(super) hybrid_quits: bool,
    pub(super) cps_count_prefix: Option<u8>,
    pub(super) guarded_forward_end: bool,
    /// The tree the reverse count family walks backward: the capture-erased
    /// copy when the pattern has groups, and `root` otherwise.
    pub(super) reverse_count_root: &'a Node,
    pub(super) end_class_count_guard: &'a TokenStream,
    pub(super) required_count_guard: &'a TokenStream,
    pub(super) span_required_count_guard: Option<&'a TokenStream>,
    /// The earliest candidate retained by the required prefix guard.
    pub(super) prefix_count_start: Option<&'a TokenStream>,
    /// Whether `required_count_guard` only scans for bytes or byte pairs up to
    /// a stop byte, which costs less than a walk over the same bytes.
    pub(super) required_count_guard_bounded: bool,
    /// Bytes that `required_count_guard` proves present once it passes.
    pub(super) required_count_present: &'a [u8],
    /// The part of `required_count_present` that the guard proves with a scan
    /// for the byte alone.
    pub(super) required_count_scanned: &'a [u8],
    /// The lone byte every match starts with, when the root is unanchored,
    /// and `required_count_guard` minus its tests for that byte.
    pub(super) count_guard_after_start: Option<(u8, &'a TokenStream)>,
    /// `required_count_guard` minus tests already proven by `COUNT_REQUIRED_CLASS`.
    pub(super) count_guard_after_class_start: Option<&'a TokenStream>,
    /// The byte that `next_start` searches for before anything else; see
    /// `NextStart::first_byte`.
    pub(super) start_scan_byte: Option<u8>,
    pub(super) branch_candidate_count_guard: Option<&'a TokenStream>,
    pub(super) required_search_guard: &'a TokenStream,
    /// The byte that `required_search_guard` tests for, when it is a lone
    /// byte presence test.
    pub(super) required_search_byte: Option<u8>,
    pub(super) anchored_prefix_count_guard: &'a TokenStream,
    pub(super) end_suffix_count_guard: &'a TokenStream,
    pub(super) nullable_count_guard: &'a TokenStream,
    pub(super) memo_decl: &'a TokenStream,
    pub(super) custom_memo_decl: &'a TokenStream,
    pub(super) length_gate: &'a TokenStream,
    pub(super) run_forward: &'a TokenStream,
    pub(super) next_start_arg: &'a TokenStream,
    pub(super) next_start_hoisted: bool,
    /// The CPS start scanner, when it rules out starts that a table walk would
    /// still visit: a leading class run skips every shorter run in one scan,
    /// where the table's first-byte acceleration stops at each of them.
    pub(super) count_start_gate: Option<&'a TokenStream>,
    /// `required_count_guard` with its test for the needle that
    /// `count_start_gate` searches for first limited to longer inputs, for a
    /// count that calls the gate before anything else.
    pub(super) gated_required_count_guard: Option<&'a TokenStream>,
    /// `required_count_guard` less its literal test, when `count_run_span_from`
    /// opens with the same test, for a count that calls it before anything
    /// else.
    pub(super) spanned_required_count_guard: Option<&'a TokenStream>,
    pub(super) run_forward_extra: &'a TokenStream,
    pub(super) custom_forward_entry_arg: &'a TokenStream,
    pub(super) k_map: &'a TokenStream,
    pub(super) entry_arg: &'a TokenStream,
    pub(super) nfa_anchored_count: Option<TokenStream>,
    pub(super) uses_dfa_count_tables: bool,
    pub(super) uses_guarded_generic_count: bool,
}

impl<'a> CountLowering<RegexCountContext<'a>> for RegexCountBody {
    fn lower(self, context: &mut RegexCountContext<'a>) -> TokenStream {
        if matches!(self, Self::ReverseEnd | Self::EndAnchoredReverse(_))
            && unconditional_end_match(context.reverse_count_root)
        {
            // All matches share EOF, and an unconditional empty path proves one exists.
            return quote! {
                #[inline]
                pub fn count(_bytes: &[u8]) -> usize {
                    1
                }
            };
        }
        // Families that do not place the end guards themselves still benefit:
        // every match ends at EOF, so a failed edge test proves a count of zero.
        let owns_end_guards = matches!(
            self,
            Self::Anchored(_)
                | Self::EndAnchored
                | Self::EndZAnchored
                | Self::EndAnchoredReverse(_)
                | Self::SharedSpan(..)
                | Self::CustomCps
                | Self::Empty
        );
        let owns_terminal_guard =
            matches!(self, Self::DirectAnchoredStart(_) | Self::ReverseEndWord(_));
        let edge_guard = if owns_end_guards || end_anchor_kind(context.reverse_count_root).is_none()
        {
            TokenStream::new()
        } else if owns_terminal_guard {
            context.end_suffix_count_guard.clone()
        } else {
            let end_suffix_count_guard = context.end_suffix_count_guard;
            let terminal_guard = end_count_terminal_guard(context);
            quote! { #end_suffix_count_guard #terminal_guard }
        };
        let probe = if self.walks_back_from_end() {
            TokenStream::new()
        } else {
            end_reverse_probe_guard(context)
        };
        let edge_guard = if probe.is_empty() {
            edge_guard
        } else if edge_guard.is_empty() {
            // The family tests the end itself, but only after this probe, so
            // its constant-time end tests run here first as well.
            let end_suffix_count_guard = context.end_suffix_count_guard;
            let terminal_guard = end_count_terminal_guard(context);
            quote! { #end_suffix_count_guard #terminal_guard #probe }
        } else {
            quote! { #edge_guard #probe }
        };
        let body = self.lower_family(context);
        if edge_guard.is_empty() {
            body
        } else {
            open_count_with(body, &edge_guard)
        }
    }
}

impl RegexCountBody {
    /// Whether this family already decides an end-anchored count by reading
    /// backward from the end, so a reverse probe would repeat its work.
    pub(super) fn walks_back_from_end(&self) -> bool {
        matches!(
            self,
            Self::EndAnchoredReverse(_)
                | Self::EndZAnchored
                | Self::ReverseEnd
                | Self::ReverseEndFinite(_)
                | Self::ReverseNumericField(_)
                | Self::ReverseEndWord(_)
                | Self::ReverseAlternativeRun(_)
                | Self::ReverseIdentifierParam(_)
                | Self::ReverseEndClassField(_)
                | Self::IndependentEndLiteral(_)
                | Self::EndWrappedNumeric(_)
                | Self::EndClassLiteral(_)
                | Self::CountSuffix(_)
        )
    }

    pub(super) fn lower_family(self, context: &mut RegexCountContext<'_>) -> TokenStream {
        match self {
            Self::AnchoredAlternative(plan) => match *plan {
                AnchoredAlternativeCount::Literals { prefixes, suffixes } => {
                    let prefixes = prefixes.iter().map(|s| Literal::byte_string(s.as_bytes()));
                    let suffixes = suffixes.iter().map(|s| Literal::byte_string(s.as_bytes()));
                    quote! {
                        #[inline]
                        pub fn count(bytes: &[u8]) -> usize {
                            let prefix_end = [#(#prefixes as &[u8]),*].iter().find_map(|prefix| {
                                bytes.starts_with(prefix).then_some(prefix.len())
                            });
                            let from = prefix_end.unwrap_or(0);
                            let suffix_matches = [#(#suffixes as &[u8]),*].iter().any(|suffix| {
                                bytes.ends_with(suffix) && bytes.len() - suffix.len() >= from
                            });
                            usize::from(prefix_end.is_some()) + usize::from(suffix_matches)
                        }
                    }
                }
                AnchoredAlternativeCount::Delimiters { prefix, suffix } => {
                    let rt = &context.opts.runtime_path;
                    let prefix = Literal::u8_suffixed(prefix);
                    let suffix = Literal::u8_suffixed(suffix);
                    // Keep extra stop sets out of the shared short scanners.
                    quote! {
                        #[inline]
                        pub fn count(bytes: &[u8]) -> usize {
                            // Keep match-only register pressure off the absence path.
                            #[inline(never)]
                            fn count_present(
                                bytes: &[u8],
                                first_delimiter: usize,
                                prefix_disabled: bool,
                            ) -> usize {
                                let Some(last) = #rt::scan_back_to(
                                    bytes, first_delimiter, bytes.len(), &[#prefix, #suffix],
                                ) else {
                                    return 0;
                                };
                                let prefix_matches = !prefix_disabled && bytes.get(
                                    #rt::scan_to(bytes, 0, &[#prefix, b'\n'])
                                ) == Some(&#prefix);
                                usize::from(prefix_matches)
                                    + usize::from(bytes[last] == #suffix)
                            }
                            let (first_delimiter, prefix_disabled) = if bytes.len() > 256 {
                                let Some(at) = #rt::find_byte_set(
                                    bytes, 0, &[#prefix, #suffix, b'\n'],
                                ) else {
                                    return 0;
                                };
                                if bytes[at] == b'\n' {
                                    (#rt::find_byte_set(bytes, at, &[#suffix]), true)
                                } else {
                                    (Some(at), false)
                                }
                            } else {
                                if bytes.is_empty() {
                                    return 0;
                                }
                                let prefix_disabled = bytes[0] == b'\n';
                                let first_delimiter = if prefix_disabled {
                                    #rt::find_byte_set(bytes, 0, &[#suffix])
                                } else if bytes.len() >= 64 {
                                    #rt::find_byte_set(bytes, 0, &[#prefix, #suffix])
                                } else {
                                    match (
                                        #rt::find_byte_set(bytes, 0, &[#prefix]),
                                        #rt::find_byte_set(bytes, 0, &[#suffix]),
                                    ) {
                                        (Some(left), Some(right)) => Some(left.min(right)),
                                        (Some(at), None) | (None, Some(at)) => Some(at),
                                        (None, None) => None,
                                    }
                                };
                                (first_delimiter, prefix_disabled)
                            };
                            let Some(first_delimiter) = first_delimiter else {
                                return 0;
                            };
                            count_present(bytes, first_delimiter, prefix_disabled)
                        }
                    }
                }
            },
            Self::BoundedDfa => lower_bounded_dfa(context),
            Self::CapturedExactLiteralSet(literals, case_insensitive) => {
                lower_captured_exact_literal_set(&literals, case_insensitive, context)
            }
            Self::CapturedDisjointSuffixLiterals(first, second) => {
                let rt = &context.opts.runtime_path;
                let field_count = emit_disjoint_field_literal_count(&first, &second, rt);
                let first_len = first.len();
                let second_len = second.len();
                let first = Literal::byte_string(&first);
                let second = Literal::byte_string(&second);
                quote! {
                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        const LITERALS: #rt::DisjointSuffixLiterals<'static, #first_len, #second_len> =
                            #rt::DisjointSuffixLiterals::new(#first, #second);
                        #field_count
                        LITERALS.count(bytes)
                    }
                }
            }
            Self::DirectAnchoredStart(plan) => lower_direct_anchored_start(*plan, context),
            Self::AnchoredFoldedMarker(plan) => lower_anchored_folded_marker(*plan, context),
            Self::AnchoredBoundedRun(plan) => lower_anchored_bounded_run(*plan, context),
            Self::AnchoredBoundedClass(plan) => lower_anchored_bounded_class(*plan, context),
            Self::AnchoredClassEnvelope(plan) => lower_anchored_class_envelope(*plan, context),
            Self::AnchoredIdentifierAssignment(plan) => {
                lower_anchored_identifier_assignment(*plan, context)
            }
            Self::AnchoredClassSegments(plan) => lower_anchored_class_segments(*plan, context),
            Self::AnchoredNumericProduct(plan) => lower_anchored_numeric_product(*plan, context),
            Self::AnchoredPrefixValidation(plan) => {
                lower_anchored_prefix_validation(*plan, context)
            }
            Self::SharedAnchoredPrefix(plan) => lower_shared_anchored_prefix(*plan, context),
            Self::AnchoredRunTail(plan) => lower_anchored_run_tail(*plan, context),
            Self::AnchoredSegmentedPath(plan) => lower_anchored_segmented_path(*plan, context),
            Self::AnchoredGreedyPath(plan) => lower_anchored_greedy_path(*plan, context),
            Self::AnchoredFieldValidator(plan) => lower_anchored_field_validator(*plan, context),
            Self::Anchored(plan) => {
                if context.opts.capture_count > 0 {
                    context.nfa_anchored_count = Some(lower_anchored_with_entry(
                        &plan,
                        context,
                        &quote! { run_span_from },
                    ));
                }
                lower_anchored(plan, context)
            }
            Self::EndAnchored => lower_end_anchored(context),
            Self::EndZAnchored => {
                if context.opts.capture_count > 0 {
                    context.nfa_anchored_count = Some(lower_end_z_anchored_with_entry(
                        context,
                        quote! { run_span_from },
                    ));
                }
                lower_end_z_anchored(context)
            }
            Self::EndAnchoredReverse(module) => lower_end_anchored_reverse(&module, context),
            Self::CountSuffix(count_module) => lower_count_suffix(&count_module),
            Self::LineSpanning => lower_line_spanning(context),
            Self::SharedSpan(span_module, span_count) => {
                lower_shared_span(&span_module, span_count.as_ref(), context)
            }
            Self::GuardedDfa(required) => lower_guarded_dfa(required, context),
            Self::GuardedDeterministic => lower_guarded_deterministic(context),
            Self::GreedyAnyLiteralChain(plan) => {
                emit_greedy_any_literal_chain_count(*plan, context.opts)
            }
            Self::CustomCps => lower_custom_cps(context),
            Self::EndWrappedNumeric(plan) => lower_end_wrapped_numeric(*plan, context),
            Self::IndependentEndLiteral(plan) => lower_independent_end_literal(*plan, context),
            Self::ReverseEndFinite(plan) => lower_reverse_end_finite(*plan, context),
            Self::ReverseNumericField(plan) => lower_reverse_numeric_field(*plan, context),
            Self::ReverseEndWord(plan) => lower_reverse_end_word(*plan, context),
            Self::ReverseAlternativeRun(plan) => lower_reverse_alternative_run(*plan, context),
            Self::ReverseIdentifierParam(plan) => lower_reverse_identifier_param(*plan, context),
            Self::ReverseEndClassField(plan) => lower_reverse_end_class_field(*plan, context),
            Self::ReverseEnd => lower_reverse_end(context),
            Self::BoundaryLiteral(plan) => lower_boundary_literal(*plan, context),
            Self::TokenAlternation(plan) => lower_token_alternation(*plan, context),
            Self::FiniteKeywordPhrase(plan) => lower_finite_keyword_phrase(*plan, context),
            Self::BranchKeywordPhrase(plan) => lower_branch_keyword_phrase(*plan, context),
            Self::HeterogeneousLiteralAlternation(plan) => {
                lower_heterogeneous_literal_alternation(*plan, context)
            }
            Self::CompactLiteralAlternation(plan) => {
                lower_compact_literal_alternation(*plan, context)
            }
            Self::EdgePathLiteral(plan) => lower_edge_path_literal(*plan, context),
            Self::FixedWhitespaceLiteral(plan) => lower_fixed_whitespace_literal(*plan, context),
            Self::ByteRun(byte, min) => lower_byte_run(byte, min, context),
            Self::LineStartClass(bytes) => lower_line_start_class(&bytes, context),
            Self::ZeroWidthLine(terminator) => {
                let rt = &context.opts.runtime_path;
                quote! {
                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        #rt::count_byte(bytes, #terminator) + 1
                    }
                }
            }
            Self::ZeroWidthBoundary(kind) => lower_zero_width_boundary(kind, context),
            Self::InitialEmptyLiterals(literals) => {
                lower_initial_empty_literals(&literals, context)
            }
            Self::NewlineCandidate(plan) => lower_newline_candidate(*plan, context),
            Self::CapitalizedTokenSequence(plan) => {
                lower_capitalized_token_sequence(*plan, context)
            }
            Self::BoundaryFixedClass(plan) => lower_boundary_fixed_class(*plan, context),
            Self::BoundaryClassSuffix(plan) => lower_boundary_class_suffix(*plan, context),
            Self::BoundaryWordSuffix(plan) => lower_boundary_word_suffix(*plan, context),
            Self::RepeatedDelimitedCore(plan) => lower_repeated_delimited_core(*plan, context),
            Self::BoundaryPrefixedClassTail(plan) => {
                lower_boundary_prefixed_class_tail(*plan, context)
            }
            Self::FixedByteRunClass(plan) => lower_fixed_byte_run_class(*plan, context),
            Self::MaximalClassRun(plan) => lower_maximal_class_run(*plan, context),
            Self::FixedClassRun(class, width) => lower_fixed_class_run(&class, width, context),
            Self::DisjointFixedClassRuns(runs) => lower_disjoint_fixed_class_runs(runs, context),
            Self::DisjointClassLiterals(class, literals) => {
                lower_disjoint_class_literals(*class, literals, context)
            }
            Self::PairedClass(class, pair) => lower_paired_class(*class, pair, context),
            Self::ClassRunSuffix(plan) => lower_class_run_suffix(*plan, context),
            Self::SmallAsciiRun(needles, min) => lower_small_ascii_run(&needles, min, context),
            Self::SingleClass(class) => lower_single_class(*class, context),
            Self::InitialClass(class, initial) => lower_initial_class(*class, *initial, context),
            Self::EndpointClasses(classes) => lower_endpoint_classes(*classes, context),
            Self::DeterministicNumericSequence(plan) => {
                lower_deterministic_numeric_sequence(*plan, context)
            }
            Self::BoundaryNumericFields(plan) => lower_boundary_numeric_fields(*plan, context),
            Self::EdgePairAlternation(plan) => lower_edge_pair_alternation(*plan, context),
            Self::LiteralSpan(span_module) => lower_literal_span(&span_module, context),
            Self::Delimited(openings, closings) => lower_delimited(&openings, &closings, context),
            Self::FoldedFixedNumericRecord(plan) => {
                lower_folded_fixed_numeric_record(*plan, context)
            }
            Self::FoldedLabeledNumericToken(plan) => {
                lower_folded_labeled_numeric_token(*plan, context)
            }
            Self::FoldedBoundaryClassToken(plan) => {
                lower_folded_boundary_class_token(*plan, context)
            }
            Self::ClassRun(plan) => lower_class_run(*plan, context),
            Self::ClassSegments(plan) => lower_class_segments(*plan, context),
            Self::AsciiPrefixRuns(plan) => plan.emit(context.opts),
            Self::BoundaryClassRun(plan) => lower_boundary_class_run(*plan, context),
            Self::WhitespaceNumericTrailer(plan) => {
                lower_whitespace_numeric_trailer(*plan, context)
            }
            Self::AlternatePrefixClassRun(plan) => lower_alternate_prefix_class_run(*plan, context),
            Self::SuffixClassField(plan) => lower_suffix_class_field(*plan, context),
            Self::FixedLabelField(plan) => lower_fixed_label_field(*plan, context),
            Self::TwoExcludedField(plan) => lower_two_excluded_field(*plan, context),
            Self::FixedWordRecord(plan) => lower_fixed_word_record(*plan, context),
            Self::WhitespaceSeparatedDelimitedFields(plan) => {
                lower_whitespace_separated_delimited_fields(*plan, context)
            }
            Self::QuotedDelimited(plan) => lower_quoted_delimited(*plan, context),
            Self::FixedRoute(plan) => lower_fixed_route(*plan, context),
            Self::NestedDelimited(plan) => lower_nested_delimited(*plan, context),
            Self::DelimitedWordList(plan) => lower_delimited_word_list(*plan, context),
            Self::DelimitedField(plan) => lower_delimited_field(*plan, context),
            Self::PairedTag(plan) => lower_paired_tag(*plan, context),
            Self::MarkupLazyBlock(plan) => lower_markup_lazy_block(*plan, context),
            Self::MarkupExcludedFields(plan) => lower_markup_excluded_fields(*plan, context),
            Self::FoldedTagAttribute(plan) => lower_folded_tag_attribute(*plan, context),
            Self::RequiredInnerField(plan) => lower_required_inner_field(*plan, context),
            Self::InnerAssignment(plan) => lower_inner_assignment(*plan, context),
            Self::DelimiterLine(plan) => lower_delimiter_line(*plan, context),
            Self::RequiredClassDelimited(plan) => lower_required_class_delimited(*plan, context),
            Self::MixedGapAlternation(plan) => lower_mixed_gap_alternation(*plan, context),
            Self::ModifiedKeyword(plan, span_module) => {
                lower_modified_keyword(*plan, span_module.as_ref(), context)
            }
            Self::PrefixAnyEnd(plan) => lower_prefix_any_end(*plan, context),
            Self::GreedyAnyLiteral(plan) => lower_greedy_any_literal(*plan, context),
            Self::NullableGreedySuffix(plan) => lower_nullable_greedy_suffix(plan, context),
            Self::GuardedNullableGreedySuffix(plan) => {
                lower_guarded_nullable_greedy_suffix(plan, context)
            }
            Self::UnicodeNullableGreedySuffix(plan) => {
                lower_unicode_nullable_greedy_suffix(plan, context)
            }
            Self::UnitFallbackGreedySuffix(plan) => {
                lower_unit_fallback_greedy_suffix(*plan, context)
            }
            Self::ClassNullableGreedySuffix(plan) => lower_class_greedy_suffix(
                plan.unit,
                plan.suffix,
                plan.min,
                plan.start_boundary,
                None,
                true,
                context,
            ),
            Self::GreedyClassSegment(plan) => lower_greedy_class_segment(*plan, context),
            Self::GreedyNegatedRangeAlternation(plan) => {
                lower_greedy_negated_range_alternation(*plan, context)
            }
            Self::BoundedAsciiLetterContext(plan) => {
                lower_bounded_ascii_letter_context(*plan, context)
            }
            Self::EndClassLiteral(plan) => lower_end_class_literal(*plan, context),
            Self::PrefixSuffixClassAlternation(plan) => {
                lower_prefix_suffix_class_alternation(*plan, context)
            }
            Self::MixedOpenerAtom(plan) => lower_mixed_opener_atom(*plan, context),
            Self::EscapedDelimitedClass(plan) => lower_escaped_delimited_class(*plan, context),
            Self::CommandContext(plan) => lower_command_context(*plan, context),
            Self::Placeholder(plan) => lower_placeholder(*plan, context),
            Self::DelimitedSpan(plan) => lower_delimited_span(*plan, context),
            Self::DeterministicDelimited(plan) => lower_deterministic_delimited(*plan, context),
            Self::CandidatePathField(plan) => lower_candidate_path_field(*plan, context),
            Self::FixedPrefixTail(plan) => lower_fixed_prefix_tail(*plan, context),
            Self::FixedPrefixTwoField(plan) => lower_fixed_prefix_two_field(*plan, context),
            Self::PrefixedClassTail(plan) => lower_prefixed_class_tail(*plan, context),
            Self::MultiDelimited(openers, case_insensitive, closing_bytes) => {
                lower_multi_delimited(&openers, case_insensitive, &closing_bytes, context)
            }
            Self::PathOpener(plan) => lower_path_opener(*plan, context, None),
            Self::FixedCommandRecord(plan) => lower_fixed_command_record(*plan, context),
            Self::FixedMarkerRecord(plan) => lower_fixed_marker_record(*plan, context),
            Self::LineRecord(plan) => lower_line_record(*plan, context),
            Self::DeterministicIdentifierField(plan) => {
                lower_deterministic_identifier_field(*plan, context)
            }
            Self::WhitespaceDelimitedSuffix(plan) => {
                lower_whitespace_delimited_suffix(*plan, context)
            }
            Self::PairedBlockDelimiter(plan) => lower_paired_block_delimiter(*plan, context),
            Self::KeywordTokenTail(plan) => lower_keyword_token_tail(*plan, context),
            Self::FoldedPrefixedAsciiTail(plan) => lower_folded_prefixed_ascii_tail(*plan, context),
            Self::FoldedKeywordDelimited(plan) => lower_folded_keyword_delimited(*plan, context),
            Self::FoldedKeywordSuffix(plan) => lower_folded_keyword_suffix(*plan, context),
            Self::LabeledNumericIdentifier(plan) => {
                lower_labeled_numeric_identifier(*plan, context)
            }
            Self::BoundedNumericSuffix(plan) => lower_bounded_numeric_suffix(*plan, context),
            Self::AlternationPrefix(prefixes, case_insensitive) => {
                lower_alternation_prefix(&prefixes, case_insensitive, context)
            }
            Self::UnicodeFoldedAlternation(plan) => {
                lower_unicode_folded_alternation(*plan, context)
            }
            Self::FixedOpenerField(plan) => {
                let body = lower_fixed_opener_field(&plan, context);
                if fixed_terminal_alternatives(&plan.branches) {
                    let minimum = crate::reduce::min_length(context.reverse_count_root);
                    let minimum = Literal::u32_unsuffixed(minimum);
                    let name = format_ident!("count_fixed_terminal_nonempty");
                    let body = renamed_count_entry(body, &name);
                    quote! {
                        #body

                        #[inline]
                        pub fn count(bytes: &[u8]) -> usize {
                            if bytes.len() < #minimum {
                                return 0;
                            }
                            #name(bytes)
                        }
                    }
                } else {
                    body
                }
            }
            Self::BoundaryDigitMarkerSuffix(plan) => {
                lower_boundary_digit_marker_suffix(*plan, context)
            }
            Self::SuffixDecimalField(plan) => lower_suffix_decimal_field(*plan, context),
            Self::DfaFallback => lower_dfa_fallback(context),
            Self::Empty => TokenStream::new(),
        }
    }
}
