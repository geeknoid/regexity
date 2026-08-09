//! Count plan structs and deterministic numeric / direct anchored-start detectors.

use super::*;

pub(super) struct FixedLabelFieldCount {
    pub(super) label: String,
    pub(super) whitespace: CharClass,
    pub(super) field: CharClass,
}

pub(super) struct EndWrappedNumericCount {
    pub(super) prefix: String,
    pub(super) digit: CharClass,
    pub(super) suffix: String,
    pub(super) end: AnchorKind,
}

pub(super) struct FoldedFixedNumericRecordCount {
    pub(super) label: String,
    pub(super) whitespace: CharClass,
    pub(super) punctuation: Vec<u8>,
    pub(super) digit: CharClass,
    pub(super) field_widths: Vec<u32>,
    pub(super) start_boundary: crate::ast::BoundaryKind,
    pub(super) end_boundary: crate::ast::BoundaryKind,
}

pub(super) struct BoundaryClassRunCount {
    pub(super) first: CharClass,
    pub(super) tail: CharClass,
    pub(super) tail_all_word: bool,
    pub(super) tail_contains_all_word: bool,
    pub(super) ascii_word_min: Option<u32>,
    pub(super) ascii_class_min: Option<u32>,
    pub(super) unicode_word_min: Option<u32>,
    /// `Some(true)` for `[C]\b`, `Some(false)` for `\b[C]` where `C` is a
    /// non-empty ASCII subset of `[0-9A-Za-z_]`.
    pub(super) single_ascii_word_boundary: Option<bool>,
    pub(super) start_boundary: crate::ast::BoundaryKind,
    pub(super) end_boundary: crate::ast::BoundaryKind,
}

pub(super) struct SuffixClassFieldCount {
    pub(super) prefix: String,
    pub(super) field: CharClass,
    pub(super) suffix: String,
}

pub(super) struct FoldedBoundaryClassTokenCount {
    pub(super) first: CharClass,
    pub(super) second: CharClass,
    pub(super) start_boundary: crate::ast::BoundaryKind,
    pub(super) end_boundary: crate::ast::BoundaryKind,
}

pub(super) struct AlternatePrefixClassRunCount {
    pub(super) prefixes: Vec<String>,
    pub(super) class: CharClass,
}

pub(super) struct WhitespaceNumericTrailerCount {
    pub(super) prefix: u8,
    pub(super) whitespace: CharClass,
}

pub(super) struct FoldedLabeledNumericTokenCount {
    pub(super) head: String,
    pub(super) optional_label: String,
    pub(super) tail_label: String,
    pub(super) whitespace: CharClass,
    pub(super) punctuation: Vec<u8>,
    pub(super) digit_width: u32,
    pub(super) final_class: CharClass,
    pub(super) start_boundary: crate::ast::BoundaryKind,
    pub(super) end_boundary: crate::ast::BoundaryKind,
}

pub(super) enum AnchoredWhitespaceFieldPlan {
    Literal(String),
    Run(CharClass),
    DotTail(u8),
}

pub(super) struct PairedBlockDelimiterCount {
    pub(super) begin_prefix: String,
    pub(super) begin_marker: Vec<u8>,
    pub(super) begin_suffix: String,
    pub(super) end_prefix: String,
    pub(super) end_marker: Vec<u8>,
    pub(super) end_suffix: String,
    pub(super) label: CharClass,
}

pub(super) struct PairedTagCount {
    pub(super) open_namespace: CharClass,
    pub(super) close_namespace: CharClass,
    pub(super) whitespace: CharClass,
    pub(super) open_tags: Vec<Vec<u8>>,
    pub(super) close_tags: Vec<Vec<u8>>,
}

pub(super) enum MarkupOpenerPiecePlan {
    Literal(Vec<u8>),
    Whitespace { min: u32 },
}

pub(super) struct MarkupLazyBlockCount {
    pub(super) branches: Vec<Vec<MarkupOpenerPiecePlan>>,
    pub(super) whitespace: CharClass,
    pub(super) inner_open: Vec<u8>,
    pub(super) inner_close: Vec<u8>,
}

pub(super) struct MarkupExcludedFieldsCount {
    pub(super) whitespace: CharClass,
    pub(super) opener: u8,
    pub(super) first_excluded: Vec<u8>,
    pub(super) first_min: u32,
    pub(super) first_max: u32,
    pub(super) separator: u8,
    pub(super) inner_open: u8,
    pub(super) inner_close: u8,
    pub(super) second_excluded: Vec<u8>,
    pub(super) second_min: u32,
    pub(super) second_max: u32,
    pub(super) final_open: u8,
}

pub(super) struct FixedWhitespaceLiteralCount {
    pub(super) opener: Vec<u8>,
    pub(super) literal: Vec<u8>,
    pub(super) suffix: Vec<u8>,
    pub(super) whitespace: CharClass,
    pub(super) leading_min: u32,
    pub(super) trailing_min: u32,
}

pub(super) struct AnchoredFoldedMarkerCount {
    pub(super) marker: u8,
    pub(super) marker_min: u32,
    pub(super) marker_max: u32,
    pub(super) whitespace: CharClass,
    pub(super) whitespace_min: u32,
    pub(super) keywords: Vec<String>,
    pub(super) end: AnchorKind,
}

pub(super) struct TwoExcludedFieldCount {
    pub(super) opener: Vec<u8>,
    pub(super) first_excluded: u8,
    pub(super) first_min: u32,
    pub(super) middle: Vec<u8>,
    pub(super) second_excluded: u8,
    pub(super) second_min: u32,
    pub(super) suffix: Vec<u8>,
}

pub(super) struct FixedWordRecordCount {
    pub(super) opener: Vec<u8>,
    pub(super) first_prefix: Vec<u8>,
    pub(super) middle: Vec<u8>,
    pub(super) whitespace: CharClass,
    pub(super) word: CharClass,
}

pub(super) struct FixedOpenerFieldCount {
    pub(super) branches: Vec<FixedFieldBranchPlan>,
    pub(super) anchors: Vec<Vec<u8>>,
    pub(super) late_suffixes: Option<Vec<Vec<u8>>>,
}

/// Expected occurrences of `literal` per [`RANK_SCALE`] bytes of text, with
/// its bytes taken as independent.
pub(super) fn literal_joint_density(literal: &[u8]) -> u64 {
    let scale = u64::from(RANK_SCALE);
    literal.iter().fold(scale, |density, &byte| {
        density * u64::from(byte_rank(byte)) / scale
    })
}

impl FixedOpenerFieldCount {
    pub(super) fn common_opener(&self) -> Option<&[u8]> {
        let [first, _, ..] = self.branches.as_slice() else {
            return None;
        };
        let Some(FixedFieldPiecePlan::Literal(opener)) = first.pieces.first() else {
            return None;
        };
        self.branches
            .iter()
            .all(|branch| {
                (branch.anchor_piece == 0
                    || branch.pieces.iter().all(|piece| {
                        !matches!(piece, FixedFieldPiecePlan::Run { max: INFINITE, .. })
                    }))
                    && matches!(
                        branch.pieces.first(),
                        Some(FixedFieldPiecePlan::Literal(other)) if other == opener
                    )
            })
            .then_some(opener.as_slice())
    }

    /// Whether the anchor scan stops rarely enough to beat a table walk.
    ///
    /// Each anchor occurrence runs a branch verifier that costs far more than
    /// a table step per byte, so anchors expected more than once in 64 bytes
    /// of text leave the table walk cheaper.
    pub(super) fn anchors_are_selective(&self) -> bool {
        let density = self
            .anchors
            .iter()
            .map(|anchor| literal_joint_density(anchor))
            .sum::<u64>();
        density * 64 <= u64::from(RANK_SCALE)
    }

    pub(super) fn count_plan(&self) -> CountPlanSpec {
        let opener = self.common_opener().or_else(|| {
            self.late_suffixes.as_ref()?;
            match self.branches.first()?.pieces.first()? {
                FixedFieldPiecePlan::Literal(opener) => Some(opener.as_slice()),
                FixedFieldPiecePlan::Run { .. } => None,
            }
        });
        opener.map_or_else(
            || CountPlanSpec::linear_literal_validated(CountKernel::Record, false),
            |opener| {
                CountPlanSpec::linear_literal_confirmed(
                    CountKernel::Record,
                    RequiredFact {
                        content: RequiredContent::Literal {
                            bytes: u32::try_from(opener.len()).unwrap_or(u32::MAX),
                        },
                        estimated_density: rarest_byte_rank(opener),
                        verification_cost: 1,
                        ..RequiredFact::UNFILTERED
                    },
                )
            },
        )
    }
}

pub(super) struct FoldedPrefixedAsciiTailBranch {
    pub(super) prefix: String,
    pub(super) whitespace: bool,
    pub(super) class_mask: u128,
    pub(super) non_ascii_tail: u8,
    pub(super) min: u32,
}

pub(super) struct FoldedPrefixedAsciiTailCount {
    pub(super) branches: Vec<FoldedPrefixedAsciiTailBranch>,
}

pub(super) struct FoldedKeywordSuffixCount {
    pub(super) keyword: String,
    pub(super) suffixes: Vec<String>,
}

pub(super) struct FoldedKeywordDelimitedCount {
    pub(super) keyword: String,
    pub(super) leading_whitespace: Builtin,
    pub(super) trailing_whitespace: Builtin,
    pub(super) opener: u8,
    pub(super) closer: u8,
}

pub(super) enum FiniteKeywordPhraseFinal {
    Literal(String),
    AsciiClass(u128),
}

pub(super) struct FiniteKeywordPhraseCount {
    pub(super) boundary: Option<crate::ast::BoundaryKind>,
    pub(super) whitespace: Builtin,
    pub(super) first: Vec<String>,
    pub(super) optional: Vec<String>,
    pub(super) middle: Vec<String>,
    pub(super) final_atom: FiniteKeywordPhraseFinal,
}

#[derive(Clone)]
pub(super) enum KeywordPhrasePiecePlan {
    Literals {
        values: Vec<String>,
        case_insensitive: bool,
    },
    Whitespace {
        min: u32,
    },
    ClassRun {
        min: u32,
        max: u32,
    },
}

pub(super) struct KeywordPhraseBranchPlan {
    pub(super) pieces: Vec<KeywordPhrasePiecePlan>,
}

pub(super) struct BranchKeywordPhraseCount {
    pub(super) branches: Vec<KeywordPhraseBranchPlan>,
    pub(super) first: Vec<String>,
    pub(super) first_case_insensitive: bool,
    pub(super) whitespace: Option<Builtin>,
    pub(super) class: Option<SingleUnit>,
    pub(super) start_boundary: Option<crate::ast::BoundaryKind>,
    pub(super) end_boundary: Option<crate::ast::BoundaryKind>,
}

pub(super) enum NewlineCandidateCount {
    BoundedClass {
        repeated: u8,
        min: u32,
        max: u32,
        class: Builtin,
    },
    LinePrefixDigits {
        prefix: String,
        digits: Builtin,
        suffix: String,
    },
}

pub(super) enum PlaceholderTailPlan {
    Excluded {
        excluded: u8,
        terminator: Vec<u8>,
    },
    Class {
        first_mask: u128,
        rest_mask: u128,
        rest_min: u32,
        rest_max: u32,
        terminator: Vec<u8>,
    },
}

pub(super) struct PlaceholderBranchPlan {
    pub(super) prefix: Vec<u8>,
    pub(super) tail: PlaceholderTailPlan,
}

pub(super) struct PlaceholderCount {
    pub(super) branches: Vec<PlaceholderBranchPlan>,
    pub(super) first_bytes: Vec<u8>,
}

pub(super) struct DelimitedSpanBranchPlan {
    pub(super) opener: Vec<u8>,
    pub(super) closer_byte: u8,
    pub(super) closer_suffix: Vec<u8>,
}

pub(super) struct DelimitedSpanCountPlan {
    pub(super) branches: Vec<DelimitedSpanBranchPlan>,
}

pub(super) struct DelimitedFieldPlan {
    pub(super) unit: SingleUnit,
    pub(super) min: u32,
    pub(super) max: u32,
}

pub(in crate::emit) struct DelimitedFieldCountPlan {
    pub(in crate::emit) opener: String,
    pub(super) fields: Vec<DelimitedFieldPlan>,
    pub(in crate::emit) separators: Vec<String>,
}

pub(super) struct DelimitedWordListCount {
    pub(super) opener: u8,
    pub(super) separator: u8,
    pub(super) closer: u8,
    pub(super) word: CharClass,
}

pub(in crate::emit) struct NestedDelimitedCountPlan {
    pub(in crate::emit) opener: u8,
    pub(in crate::emit) closer: u8,
}

pub(in crate::emit) struct QuotedDelimitedCountPlan {
    pub(in crate::emit) delimiter: u8,
    pub(in crate::emit) terminator: u8,
    pub(in crate::emit) escape: Option<u8>,
    pub(in crate::emit) escape_active: bool,
    pub(in crate::emit) plain_allows_terminator: bool,
}

pub(super) struct WhitespaceSeparatedDelimitedFieldsPlan {
    pub(super) opener: u8,
    pub(super) first_closer: u8,
    pub(super) second_opener: u8,
    pub(super) second_closer: u8,
    pub(super) required_whitespace: u8,
    pub(super) whitespace: CharClass,
}

pub(super) enum DeterministicDelimitedAtomPlan {
    Literal { bytes: Vec<u8>, folded: bool },
    ByteRun { byte: u8, min: u32, max: u32 },
    ClassRun { mask: u128, min: u32, max: u32 },
    ExcludedRun { excluded: u8 },
}

pub(super) struct DeterministicDelimitedBranchPlan {
    pub(super) opener: Vec<u8>,
    pub(super) folded_opener: bool,
    pub(super) atoms: Vec<DeterministicDelimitedAtomPlan>,
}

pub(super) struct DeterministicDelimitedCountPlan {
    pub(super) branches: Vec<DeterministicDelimitedBranchPlan>,
    pub(super) case_insensitive: bool,
}

pub(super) struct TokenAlternationCount {
    pub(super) run_excluded: Vec<u8>,
    pub(super) quote_delimiters: Vec<u8>,
    pub(super) escape: u8,
    pub(super) escaped_forbidden: u8,
}

pub(super) struct CommandContextCount {
    pub(super) separators: CharClass,
    pub(super) whitespace: CharClass,
    pub(super) command: String,
    pub(super) action: String,
    pub(super) end_anchor: AnchorKind,
}

pub(in crate::emit) struct BoundedNumericSuffixCount {
    pub(in crate::emit) boundary: crate::ast::BoundaryKind,
    pub(in crate::emit) first_digit: CharClass,
    pub(in crate::emit) second_digit: CharClass,
    pub(in crate::emit) separators: Vec<u8>,
    pub(in crate::emit) whitespace: CharClass,
    pub(in crate::emit) suffixes: Vec<String>,
}

pub(super) struct BoundedDigitField {
    pub(super) digit: SingleUnit,
    pub(super) min: u32,
    pub(super) max: u32,
}

pub(super) struct BoundedIdentifierField {
    pub(super) class: CharClass,
    pub(super) min: u32,
    pub(super) max: u32,
}

pub(super) struct LabeledNumericIdentifierCount {
    pub(super) labels: Vec<String>,
    pub(super) case_insensitive: bool,
    pub(super) probe_char_index: usize,
    pub(super) probe_variants: Vec<String>,
    pub(super) start_boundary: Option<crate::ast::BoundaryKind>,
    pub(super) end_boundary: Option<crate::ast::BoundaryKind>,
    pub(super) leading_whitespace: CharClass,
    pub(super) trailing_whitespace: CharClass,
    pub(super) punctuation: Vec<u8>,
    pub(super) numeric_prefix: String,
    pub(super) fields: Vec<BoundedIdentifierField>,
    pub(super) separators: Vec<String>,
}

pub(super) struct OptionalNumericExponent {
    pub(super) markers: Vec<u8>,
    pub(super) signs: Vec<u8>,
    pub(super) digit: SingleUnit,
    pub(super) min: u32,
    pub(super) max: u32,
}

pub(in crate::emit) struct BoundaryNumericFieldsCount {
    pub(in crate::emit) start_boundary: crate::ast::BoundaryKind,
    pub(in crate::emit) end_boundary: crate::ast::BoundaryKind,
    pub(super) fields: Vec<BoundedDigitField>,
    pub(in crate::emit) separators: Vec<u8>,
    pub(super) optional_exponent: Option<OptionalNumericExponent>,
}

pub(super) struct AnchoredPrefixValidationCount {
    pub(super) first: CharClass,
    pub(super) rest: SingleUnit,
    pub(super) extra_open: u8,
    pub(super) extra_body: SingleUnit,
    pub(super) extra_close: u8,
    pub(super) pre_comparator: SingleUnit,
    pub(super) comparators: Vec<String>,
    pub(super) post_comparator: SingleUnit,
    pub(super) value: SingleUnit,
}

pub(super) struct AnchoredIdentifierAssignmentCount {
    pub(super) first: CharClass,
    pub(super) rest: CharClass,
    pub(super) whitespace: CharClass,
    pub(super) suffix: String,
}

pub(super) struct AnchoredNumericProductCount {
    pub(super) digit: CharClass,
    pub(super) decimal_separators: Vec<u8>,
    pub(super) spacing: u8,
    pub(super) product: u8,
    pub(super) end_anchor: AnchorKind,
}

pub(super) struct AnchoredBoundedRunCount {
    pub(super) run: SingleUnit,
    pub(super) min: u32,
    pub(super) max: u32,
    pub(super) final_unit: SingleUnit,
    pub(super) ascii_run_forbidden: Vec<u8>,
    pub(super) ascii_final_forbidden_mask: u128,
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "these independent semantic switches cannot be represented as exclusive states"
)]
pub(super) struct AnchoredBoundedClassCount {
    pub(super) first: CharClass,
    pub(super) tail: CharClass,
    pub(super) tail_min: u32,
    pub(super) tail_max: u32,
    pub(super) empty_allowed: bool,
    pub(super) unbounded: bool,
    pub(super) end: AnchorKind,
    pub(super) tail_ranges: Vec<(u8, u8)>,
    pub(super) first_high: bool,
    pub(super) tail_high: bool,
}

pub(super) struct AnchoredClassEnvelopeCount {
    pub(super) prefix: String,
    pub(super) first: CharClass,
    pub(super) tail: CharClass,
    pub(super) suffix: String,
    pub(super) end: Option<AnchorKind>,
    pub(super) tail_ranges: Vec<(u8, u8)>,
    pub(super) first_high: bool,
    pub(super) tail_high: bool,
}

pub(super) struct FixedByteRunClassCount {
    pub(super) prefix: Vec<u8>,
    pub(super) run: u8,
    pub(super) min: usize,
    pub(super) max: usize,
    pub(super) final_mask: u128,
}

pub(super) enum DirectAnchoredStartCount {
    PrefixGapMarker {
        prefixes: Vec<String>,
        excluded: u8,
        marker: String,
    },
    IdentifierList {
        head: CharClass,
        tail: CharClass,
        whitespace: CharClass,
        open: u8,
        close: u8,
        separator: u8,
    },
    PathFields {
        field: CharClass,
        separator: u8,
        fields: usize,
        delimiter: u8,
        endings: Vec<String>,
        terminal: SingleUnit,
    },
    HeadedSegments {
        first: CharClass,
        tail: CharClass,
        separator: String,
        optional_leading: bool,
    },
    KeywordBoundary {
        prefix: CharClass,
        keywords: Vec<String>,
        boundary: BoundaryKind,
    },
    DecimalUnit {
        digits: CharClass,
        whitespace: CharClass,
        sign: u8,
        point: u8,
        units: Vec<String>,
    },
    DottedAssignment {
        word: CharClass,
        whitespace: CharClass,
        assignment: u8,
        separator: u8,
    },
    SeparatedFields {
        prefix: String,
        first: CharClass,
        terminal: CharClass,
        delimiter: u8,
        excluded: u8,
        fields: usize,
    },
    DecimalFields {
        whitespace: CharClass,
        digits: CharClass,
        decimal: u8,
        delimiter: u8,
        markers: Vec<Option<u8>>,
        optional_tail: bool,
    },
    Exact {
        literal: String,
        end: AnchorKind,
    },
    Prefix {
        literal: String,
    },
    DelimitedRecord {
        prefixes: Vec<String>,
        delimiter: u8,
    },
    DelimitedTerminal {
        prefixes: Vec<String>,
        delimiter: u8,
        terminal: SingleUnit,
    },
    ClassKeywords {
        prefix: CharClass,
        keywords: Vec<String>,
        tail: SingleUnit,
    },
    KeywordField {
        prefix: CharClass,
        keywords: Vec<String>,
        separator: SingleUnit,
        body: SingleUnit,
        delimiter: u8,
        terminal: SingleUnit,
    },
    ListMarker {
        whitespace: CharClass,
        digit: CharClass,
        marker_mask: u128,
    },
}

pub(super) struct ModifiedKeywordCount {
    pub(super) start_boundary: crate::ast::BoundaryKind,
    pub(super) keyword_boundary: crate::ast::BoundaryKind,
    pub(super) modifiers: Vec<String>,
    pub(super) prefix_separator: SingleUnit,
    pub(super) keywords: Vec<String>,
    pub(super) suffix_separator: SingleUnit,
    pub(super) identifier_first: CharClass,
    pub(super) identifier_rest: SingleUnit,
}

pub(super) struct MixedGapAlternationCount {
    pub(super) candidates: Vec<MixedGapCandidate>,
    pub(super) stable_branches: Option<Vec<Vec<MixedGapPrefix>>>,
}

pub(super) struct RequiredClassDelimitedCount {
    pub(super) delimiter: u8,
    pub(super) first: CharClass,
    pub(super) required_leads: Vec<u8>,
}

pub(super) struct InnerAssignmentCount {
    pub(super) opener: CharClass,
    pub(super) left: SingleUnit,
    pub(super) separator: u8,
    pub(super) right: SingleUnit,
}

pub(super) struct RequiredInnerFieldCount {
    pub(super) leading: CharClass,
    pub(super) opener: String,
    pub(super) left_run: CharClass,
    pub(super) left_required: CharClass,
    pub(super) inner: String,
    pub(super) right_run: CharClass,
    pub(super) right_required: CharClass,
}

pub(super) struct FoldedTagAttributeCount {
    pub(super) tag: String,
    pub(super) tag_boundary: crate::ast::BoundaryKind,
    pub(super) terminator: u8,
    pub(super) attribute: String,
    pub(super) attribute_boundary: crate::ast::BoundaryKind,
    pub(super) whitespace: CharClass,
    pub(super) quotes: Vec<u8>,
    pub(super) unquoted: CharClass,
}

pub(super) enum DeterministicNumericSequenceCount {
    AnchoredFixed {
        digit: CharClass,
        widths: Vec<u32>,
        separators: Vec<String>,
        suffix: String,
        end_anchor: AnchorKind,
    },
    Fixed {
        digit: CharClass,
        widths: Vec<u32>,
        separators: Vec<String>,
        suffix: String,
        end_anchor: Option<AnchorKind>,
    },
    CenteredFixed {
        digit: CharClass,
        widths: Vec<u32>,
        separators: Vec<String>,
        optional_prefix: String,
        optional_suffix: String,
        probe: usize,
    },
    AnchoredPrefixedFixed {
        multiline: bool,
        bracket_open: String,
        bracket_close: String,
        bracket_suffix: String,
        label: CharClass,
        label_suffix: String,
        digit: CharClass,
        widths: Vec<u32>,
        separators: Vec<String>,
        suffix: String,
    },
    OptionalRange {
        digit: CharClass,
        prefix: String,
        field_separator: String,
        range_separators: Vec<String>,
        end_anchor: Option<AnchorKind>,
    },
    Token {
        prefix: String,
        optional_prefix: String,
        fields: Vec<NumericTokenFieldPlan>,
        tail: Option<NumericTokenTailPlan>,
        suffix: String,
        end_anchor: Option<AnchorKind>,
        probe_required_context: bool,
    },
    Grouped {
        digit: CharClass,
        separator: u8,
        first_min: u32,
        first_max: u32,
        repeated_width: u32,
        boundary: crate::ast::BoundaryKind,
    },
}

pub(super) struct NumericTokenFieldPlan {
    pub(super) separator: String,
    pub(super) class: CharClass,
    pub(super) min: u32,
    pub(super) max: u32,
    pub(super) group_optional: bool,
    pub(super) separator_optional: bool,
    pub(super) field_optional: bool,
}

pub(super) struct NumericTokenTailPlan {
    pub(super) separator: String,
    pub(super) class: CharClass,
}

pub(super) struct DelimiterLineCount {
    pub(super) separator: u8,
    pub(super) terminator: u8,
}

pub(super) fn inner_assignment_count(root: &Node) -> Option<InnerAssignmentCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn required_unit_run(node: &Node) -> Option<&SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: 1,
            max: INFINITE,
            ..
        } = unwrap(node)
        else {
            return None;
        };
        Some(unit)
    }

    fn delimiter_excluding(unit: &SingleUnit) -> bool {
        match unit {
            SingleUnit::Notone(_) => true,
            SingleUnit::Set(class) => class.negated && !class.items.is_empty(),
            SingleUnit::One(_) => false,
        }
    }

    let Node::Concatenate(parts) = unwrap(root) else {
        return None;
    };
    let [left, separator, right] = parts.as_slice() else {
        return None;
    };
    let Node::One(separator) = unwrap(separator) else {
        return None;
    };
    if !separator.is_ascii() {
        return None;
    }
    let Node::Concatenate(left) = unwrap(left) else {
        return None;
    };
    let [opener, left] = left.as_slice() else {
        return None;
    };
    let opener = single_match_class(opener)?;
    if opener.negated
        || opener.has_ops()
        || opener.items.is_empty()
        || opener.items.len() > 8
        || opener
            .items
            .iter()
            .any(|item| !matches!(item, ClassItem::Range(lo, hi) if lo.is_ascii() && hi.is_ascii()))
    {
        return None;
    }
    let left = required_unit_run(left)?;
    let right = required_unit_run(right)?;
    if !delimiter_excluding(left)
        || !delimiter_excluding(right)
        || match left {
            SingleUnit::One(character) => *character == *separator,
            SingleUnit::Notone(character) => *character != *separator,
            SingleUnit::Set(class) => class.contains(*separator),
        }
    {
        return None;
    }
    Some(InnerAssignmentCount {
        opener,
        left: left.clone(),
        separator: *separator as u8,
        right: right.clone(),
    })
}

pub(super) fn required_inner_field_count(root: &Node) -> Option<RequiredInnerFieldCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn class(node: &Node) -> Option<CharClass> {
        let Node::Set(class) = peel(node) else {
            return None;
        };
        (!class.negated && !class.has_ops()).then(|| class.clone())
    }

    fn class_loop(node: &Node, min: u32) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min && !class.negated && !class.has_ops()).then(|| class.clone())
    }

    fn literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::One(character) if character.is_ascii() => Some(character.to_string()),
            Node::Multi(literal) if literal.is_ascii() && !literal.is_empty() => {
                Some(literal.clone())
            }
            _ => None,
        }
    }

    fn dot_tail(node: &Node) -> bool {
        matches!(
            peel(node),
            Node::SingleLoop {
                unit: SingleUnit::Notone('\n'),
                min: 0,
                max: INFINITE,
                ..
            }
        )
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [
        leading,
        opener,
        left_run,
        left_required,
        inner,
        right_run,
        right_required,
        tail,
    ] = nodes.as_slice()
    else {
        return None;
    };
    let leading = class_loop(leading, 0)?;
    let opener = literal(opener)?;
    let left_run = class_loop(left_run, 0)?;
    let left_required = class(left_required)?;
    let inner = literal(inner)?;
    let right_run = class_loop(right_run, 0)?;
    let right_required = class(right_required)?;
    let inner_unbordered =
        (1..inner.len()).all(|length| inner[..length] != inner[inner.len() - length..]);
    if inner.len() < 2
        || opener.is_empty()
        || !inner_unbordered
        || !dot_tail(tail)
        || !crate::reduce::classes_disjoint(&left_run, &left_required)
        || !crate::reduce::classes_disjoint(&right_run, &right_required)
        || opener.chars().any(|character| leading.contains(character))
    {
        return None;
    }
    Some(RequiredInnerFieldCount {
        leading,
        opener,
        left_run,
        left_required,
        inner,
        right_run,
        right_required,
    })
}

pub(super) fn folded_tag_attribute_count(root: &Node) -> Option<FoldedTagAttributeCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn folded_literal(nodes: &[Node]) -> Option<String> {
        let mut literal = String::new();
        for node in nodes {
            match peel(node) {
                Node::One(character)
                    if character.is_ascii() && !character.is_ascii_alphabetic() =>
                {
                    literal.push(*character);
                }
                Node::Set(class) => literal.push(set_as_case_fold(class)?),
                _ => return None,
            }
        }
        (!literal.is_empty()).then_some(literal)
    }

    fn whitespace_loop(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 0,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        Some(class.clone())
    }

    fn quoted_branch(node: &Node) -> Option<u8> {
        let Node::Concatenate(parts) = peel(node) else {
            return None;
        };
        let [Node::One(open), body, Node::One(close)] = parts.as_slice() else {
            return None;
        };
        let Node::SingleLoop {
            unit: SingleUnit::Notone(excluded),
            min: 1,
            max: INFINITE,
            ..
        } = peel(body)
        else {
            return None;
        };
        (*open == *close && *open == *excluded && open.is_ascii()).then_some(*open as u8)
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [prefix, values] = parts.as_slice() else {
        return None;
    };
    let Node::Concatenate(prefix) = peel(prefix) else {
        return None;
    };
    let tag_boundary_index = prefix
        .iter()
        .position(|node| matches!(peel(node), Node::Boundary(_)))?;
    let Node::Boundary(tag_boundary) = peel(&prefix[tag_boundary_index]) else {
        return None;
    };
    let tag = folded_literal(&prefix[..tag_boundary_index])?;
    let [
        Node::SingleLoop {
            unit: SingleUnit::Notone(terminator),
            min: 0,
            max: INFINITE,
            kind: LoopKind::Greedy,
        },
        Node::Boundary(attribute_boundary),
        attribute @ ..,
        whitespace_before_equals,
        Node::One('='),
        whitespace_after_equals,
    ] = &prefix[tag_boundary_index + 1..]
    else {
        return None;
    };
    let attribute = folded_literal(attribute)?;
    let whitespace = whitespace_loop(whitespace_before_equals)?;
    if whitespace_loop(whitespace_after_equals)? != whitespace
        || !terminator.is_ascii()
        || tag.chars().all(char::is_alphanumeric)
        || whitespace.contains('=')
    {
        return None;
    }

    let Node::Alternate(branches) = peel(values) else {
        return None;
    };
    let (unquoted_node, quoted_nodes) = branches.split_last()?;
    let quotes = quoted_nodes
        .iter()
        .map(quoted_branch)
        .collect::<Option<Vec<_>>>()?;
    if quotes.is_empty() {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Set(unquoted),
        min: 1,
        max: INFINITE,
        ..
    } = peel(unquoted_node)
    else {
        return None;
    };
    if !unquoted.negated || unquoted.has_ops() {
        return None;
    }
    if quotes.iter().any(|quote| unquoted.contains(*quote as char)) {
        return None;
    }
    Some(FoldedTagAttributeCount {
        tag,
        tag_boundary: *tag_boundary,
        terminator: *terminator as u8,
        attribute,
        attribute_boundary: *attribute_boundary,
        whitespace,
        quotes,
        unquoted: unquoted.clone(),
    })
}

pub(super) fn deterministic_numeric_sequence_count(
    root: &Node,
) -> Option<DeterministicNumericSequenceCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::One(character) => Some(character.to_string()),
            Node::Multi(literal) if !literal.is_empty() => Some(literal.clone()),
            _ => None,
        }
    }

    fn digit_class(class: &CharClass) -> bool {
        if class.negated || class.has_ops() {
            return false;
        }
        let builtin_digit = matches!(
            class.items.as_slice(),
            [ClassItem::Builtin(Builtin::Digit | Builtin::AsciiDigit)]
        );
        let ascii_digit = class.items.iter().all(
            |item| matches!(item, ClassItem::Range(start, end) if start.is_ascii() && end.is_ascii()),
        ) && (0u8..=127).all(|byte| class.contains(byte as char) == byte.is_ascii_digit());
        builtin_digit || ascii_digit
    }

    fn digit_loop(node: &Node, bounded: bool) -> Option<(CharClass, u32, u32)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max,
            ..
        } = peel(node)
        else {
            return None;
        };
        if *min == 0
            || (bounded && (*max == INFINITE || min != max || *max > 8))
            || (!bounded && *max != INFINITE)
            || !digit_class(class)
        {
            return None;
        }
        Some((class.clone(), *min, *max))
    }

    fn any_digit_loop(node: &Node) -> Option<(CharClass, u32, u32)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*min > 0 && digit_class(class)).then(|| (class.clone(), *min, *max))
    }

    fn same_fixed_class(left: &CharClass, right: &CharClass) -> bool {
        left == right
            || (class_matches_no_non_ascii(left)
                && class_matches_no_non_ascii(right)
                && (0u8..=127)
                    .all(|byte| left.contains(byte as char) == right.contains(byte as char)))
    }

    fn optional(node: &Node) -> Option<&Node> {
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            ..
        } = peel(node)
        else {
            return None;
        };
        Some(peel(child))
    }

    fn optional_literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::SingleLoop {
                unit: SingleUnit::One(character),
                min: 0,
                max: 1,
                ..
            } => Some(character.to_string()),
            _ => literal(optional(node)?),
        }
    }

    fn literals(node: &Node, output: &mut Vec<String>) -> Option<()> {
        match peel(node) {
            Node::One(character) => output.push(character.to_string()),
            Node::Multi(literal) if !literal.is_empty() => output.push(literal.clone()),
            Node::Set(class) if !class.negated && !class.has_ops() => {
                for item in &class.items {
                    let ClassItem::Range(start, end) = item else {
                        return None;
                    };
                    let count = u32::from(*end) - u32::from(*start) + 1;
                    if count > 8 {
                        return None;
                    }
                    output.extend((*start..=*end).map(|character| character.to_string()));
                }
            }
            Node::Alternate(branches) => {
                for branch in branches {
                    literals(branch, output)?;
                }
            }
            _ => return None,
        }
        (output.len() <= 8).then_some(())
    }

    #[derive(Clone)]
    enum FixedPart {
        Field(CharClass, u32),
        Literal(String),
    }

    fn fixed_parts(node: &Node, output: &mut Vec<FixedPart>) -> Option<()> {
        match peel(node) {
            Node::Concatenate(children) => {
                for child in children {
                    fixed_parts(child, output)?;
                }
            }
            Node::Loop {
                child, min, max, ..
            } if min == max && (1..=4).contains(min) => {
                for _ in 0..*min {
                    fixed_parts(child, output)?;
                }
            }
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max,
                ..
            } if min == max
                && (1..=16).contains(min)
                && !class.negated
                && !class.has_ops()
                && (digit_class(class) || class_matches_no_non_ascii(class)) =>
            {
                output.push(FixedPart::Field(class.clone(), *min));
            }
            Node::One(character) => match output.last_mut() {
                Some(FixedPart::Literal(literal)) => literal.push(*character),
                _ => output.push(FixedPart::Literal(character.to_string())),
            },
            Node::Multi(value) if !value.is_empty() => match output.last_mut() {
                Some(FixedPart::Literal(literal)) => literal.push_str(value),
                _ => output.push(FixedPart::Literal(value.clone())),
            },
            _ => return None,
        }
        (output.len() <= 32).then_some(())
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let (body, end_anchor) = match nodes.split_last() {
        Some((Node::Anchor(anchor @ (AnchorKind::End | AnchorKind::EndZ)), body)) => {
            (body, Some(*anchor))
        }
        _ => (nodes.as_slice(), None),
    };

    let anchored_prefixed = (|| {
        let [Node::Anchor(anchor), bracket, label, timestamp, suffix] = body else {
            return None;
        };
        let multiline = match anchor {
            AnchorKind::Beginning => false,
            AnchorKind::Bol => true,
            _ => return None,
        };
        let Node::Concatenate(bracket_parts) = optional(bracket)? else {
            return None;
        };
        let [bracket_open, bracket_body, bracket_tail @ ..] = bracket_parts.as_slice() else {
            return None;
        };
        let bracket_open = literal(bracket_open)?;
        let Node::SingleLoop {
            unit: SingleUnit::Notone(bracket_close),
            min: bracket_min,
            max: INFINITE,
            ..
        } = peel(bracket_body)
        else {
            return None;
        };
        if *bracket_min == 0 {
            return None;
        }
        let mut bracket_tail_literal = String::new();
        for node in bracket_tail {
            bracket_tail_literal.push_str(&literal(node)?);
        }
        let bracket_close = bracket_close.to_string();
        let bracket_suffix = bracket_tail_literal
            .strip_prefix(&bracket_close)?
            .to_string();
        if bracket_open.is_empty() || bracket_suffix.is_empty() {
            return None;
        }

        let Node::Concatenate(label_parts) = optional(label)? else {
            return None;
        };
        let [label_body, label_tail @ ..] = label_parts.as_slice() else {
            return None;
        };
        let Node::SingleLoop {
            unit: SingleUnit::Set(label),
            min: label_min,
            max: INFINITE,
            ..
        } = peel(label_body)
        else {
            return None;
        };
        if *label_min == 0 || label.negated || label.has_ops() {
            return None;
        }
        let mut label_suffix = String::new();
        for node in label_tail {
            label_suffix.push_str(&literal(node)?);
        }
        if label_suffix.is_empty()
            || label_suffix
                .chars()
                .any(|character| label.contains(character))
        {
            return None;
        }

        let mut timestamp_parts = Vec::new();
        fixed_parts(timestamp, &mut timestamp_parts)?;
        if timestamp_parts.len() < 3 || timestamp_parts.len() % 2 == 0 {
            return None;
        }
        let mut digit = None;
        let mut widths = Vec::new();
        let mut separators = Vec::new();
        for (index, part) in timestamp_parts.into_iter().enumerate() {
            if index % 2 == 0 {
                let FixedPart::Field(found, width) = part else {
                    return None;
                };
                if !digit_class(&found)
                    || digit
                        .as_ref()
                        .is_some_and(|digit| !same_fixed_class(digit, &found))
                {
                    return None;
                }
                digit.get_or_insert(found);
                widths.push(width);
            } else {
                let FixedPart::Literal(separator) = part else {
                    return None;
                };
                separators.push(separator);
            }
        }
        let suffix = literal(suffix)?;
        if suffix.is_empty() {
            return None;
        }
        Some(DeterministicNumericSequenceCount::AnchoredPrefixedFixed {
            multiline,
            bracket_open,
            bracket_close,
            bracket_suffix,
            label: label.clone(),
            label_suffix,
            digit: digit?,
            widths,
            separators,
            suffix,
        })
    })();
    if anchored_prefixed.is_some() {
        return anchored_prefixed;
    }

    let anchored_fixed = (|| {
        let [Node::Anchor(AnchorKind::Beginning), sequence @ ..] = body else {
            return None;
        };
        let end_anchor = end_anchor?;
        let mut parts = Vec::new();
        fixed_parts(&Node::Concatenate(sequence.to_vec()), &mut parts)?;
        if parts.len() < 4 || parts.len() % 2 != 0 {
            return None;
        }
        let FixedPart::Literal(suffix) = parts.pop()? else {
            return None;
        };
        if suffix.is_empty() {
            return None;
        }
        let mut digit = None;
        let mut widths = Vec::new();
        let mut separators = Vec::new();
        for (index, part) in parts.into_iter().enumerate() {
            if index % 2 == 0 {
                let FixedPart::Field(found, width) = part else {
                    return None;
                };
                if !digit_class(&found)
                    || digit
                        .as_ref()
                        .is_some_and(|digit| !same_fixed_class(digit, &found))
                {
                    return None;
                }
                digit.get_or_insert(found);
                widths.push(width);
            } else {
                let FixedPart::Literal(separator) = part else {
                    return None;
                };
                if separator.is_empty() {
                    return None;
                }
                separators.push(separator);
            }
        }
        let digit = digit?;
        (separators.len() + 1 == widths.len()).then_some({
            DeterministicNumericSequenceCount::AnchoredFixed {
                digit,
                widths,
                separators,
                suffix,
                end_anchor,
            }
        })
    })();
    if anchored_fixed.is_some() {
        return anchored_fixed;
    }

    let expanded_fixed = (|| {
        if end_anchor.is_some() {
            return None;
        }
        let mut parts = Vec::new();
        fixed_parts(&Node::Concatenate(body.to_vec()), &mut parts)?;
        if parts.len() < 3 || parts.len() % 2 == 0 {
            return None;
        }
        let mut class = None;
        let mut widths = Vec::new();
        let mut separators = Vec::new();
        for (index, part) in parts.into_iter().enumerate() {
            if index % 2 == 0 {
                let FixedPart::Field(found, width) = part else {
                    return None;
                };
                if class
                    .as_ref()
                    .is_some_and(|class| !same_fixed_class(class, &found))
                {
                    return None;
                }
                class.get_or_insert(found);
                widths.push(width);
            } else {
                let FixedPart::Literal(separator) = part else {
                    return None;
                };
                if separator.is_empty() || !separator.is_ascii() {
                    return None;
                }
                separators.push(separator);
            }
        }
        let class = class?;
        if separators
            .iter()
            .any(|separator| separator.chars().any(|character| class.contains(character)))
        {
            return None;
        }
        let probe = separators
            .iter()
            .enumerate()
            .min_by_key(|(_, separator)| {
                separator
                    .bytes()
                    .map(byte_rank)
                    .min()
                    .map_or(u32::MAX, u32::from)
            })?
            .0;
        Some(DeterministicNumericSequenceCount::CenteredFixed {
            digit: class,
            widths,
            separators,
            optional_prefix: String::new(),
            optional_suffix: String::new(),
            probe,
        })
    })();
    if expanded_fixed.is_some() {
        return expanded_fixed;
    }

    if end_anchor.is_none()
        && let [Node::Boundary(start), first, repeated, Node::Boundary(end)] = body
        && start == end
        && let Some((digit, first_min, first_max)) = any_digit_loop(first)
        && first_max != INFINITE
        && first_max <= 8
        && let Node::Loop {
            child,
            min,
            max: INFINITE,
            ..
        } = peel(repeated)
        && *min == 1
        && let Node::Concatenate(group) = peel(child)
        && let [separator, digits] = group.as_slice()
        && let Some(separator) = literal(separator)
        && let [separator] = separator.as_bytes()
        && let Some((group_digit, group_min, group_max)) = any_digit_loop(digits)
        && group_digit == digit
        && group_min == group_max
        && group_max <= 8
    {
        return Some(DeterministicNumericSequenceCount::Grouped {
            digit,
            separator: *separator,
            first_min,
            first_max,
            repeated_width: group_min,
            boundary: *start,
        });
    }

    let centered_fixed = (|| {
        let mut start = 0;
        let mut end = body.len();
        let optional_prefix = body.first().and_then(optional_literal).unwrap_or_default();
        if !optional_prefix.is_empty() {
            start += 1;
        }
        let optional_suffix = body
            .get(start..end)
            .and_then(|nodes| nodes.last())
            .and_then(optional_literal)
            .unwrap_or_default();
        if !optional_suffix.is_empty() {
            end -= 1;
        }
        let sequence = body.get(start..end)?;
        if sequence.len() < 5
            || sequence.len() % 2 == 0
            || optional_prefix.is_empty() && optional_suffix.is_empty()
        {
            return None;
        }
        let mut digit = None;
        let mut widths = Vec::new();
        let mut separators = Vec::new();
        for (index, node) in sequence.iter().enumerate() {
            if index % 2 == 0 {
                let (class, min, _) = digit_loop(node, true)?;
                if digit.as_ref().is_some_and(|previous| previous != &class) {
                    return None;
                }
                digit.get_or_insert(class);
                widths.push(min);
            } else {
                let separator = literal(node)?;
                if separator.is_empty() || !separator.is_ascii() {
                    return None;
                }
                separators.push(separator);
            }
        }
        let probe = separators
            .iter()
            .enumerate()
            .min_by_key(|(_, separator)| {
                separator
                    .bytes()
                    .map(byte_rank)
                    .min()
                    .map_or(u32::MAX, u32::from)
            })?
            .0;
        Some(DeterministicNumericSequenceCount::CenteredFixed {
            digit: digit?,
            widths,
            separators,
            optional_prefix,
            optional_suffix,
            probe,
        })
    })();
    if centered_fixed.is_some() {
        return centered_fixed;
    }

    if body.len() >= 4 && body.len() % 2 == 0 {
        let mut digit = None;
        let mut widths = Vec::new();
        let mut separators = Vec::new();
        let mut valid = true;
        for (index, node) in body[..body.len() - 1].iter().enumerate() {
            if index % 2 == 0 {
                let Some((class, min, _)) = digit_loop(node, true) else {
                    valid = false;
                    break;
                };
                if digit.as_ref().is_some_and(|previous| previous != &class) {
                    valid = false;
                    break;
                }
                digit.get_or_insert(class);
                widths.push(min);
            } else if let Some(separator) = literal(node) {
                separators.push(separator);
            } else {
                valid = false;
                break;
            }
        }
        if valid
            && widths.len() >= 2
            && separators.len() + 1 == widths.len()
            && let Some(suffix) = literal(&body[body.len() - 1])
        {
            return Some(DeterministicNumericSequenceCount::Fixed {
                digit: digit?,
                widths,
                separators,
                suffix,
                end_anchor,
            });
        }
    }

    let token_plan = (|| {
        fn optional_child(node: &Node) -> Option<&Node> {
            let Node::Loop {
                child,
                min: 0,
                max: 1,
                ..
            } = peel(node)
            else {
                return None;
            };
            Some(peel(child))
        }

        let prefix = literal(body.first()?)?;
        if prefix.is_empty() {
            return None;
        }
        let mut at = 1;
        let optional_prefix = body.get(at).and_then(optional_literal).unwrap_or_default();
        if !optional_prefix.is_empty() {
            at += 1;
        }

        let (digit, min, max) = digit_loop(body.get(at)?, false)?;
        let mut fields = vec![NumericTokenFieldPlan {
            separator: String::new(),
            class: digit.clone(),
            min,
            max,
            group_optional: false,
            separator_optional: false,
            field_optional: false,
        }];
        at += 1;
        loop {
            if let Some(separator) = body.get(at).and_then(literal)
                && let Some((class, min, max)) =
                    body.get(at + 1).and_then(|node| digit_loop(node, false))
            {
                if class != digit || separator.is_empty() {
                    return None;
                }
                fields.push(NumericTokenFieldPlan {
                    separator,
                    class,
                    min,
                    max,
                    group_optional: false,
                    separator_optional: false,
                    field_optional: false,
                });
                at += 2;
                continue;
            }
            if let Some(optional) = body.get(at).and_then(|node| optional_child(node))
                && let Node::Concatenate(parts) = optional
                && let [separator, digits] = parts.as_slice()
                && let Some(separator) = literal(separator)
                && let Some((class, min, max)) = digit_loop(digits, false)
                && class == digit
            {
                fields.push(NumericTokenFieldPlan {
                    separator,
                    class,
                    min,
                    max,
                    group_optional: true,
                    separator_optional: false,
                    field_optional: false,
                });
                at += 1;
                continue;
            }
            if let Some(separator) = body.get(at).and_then(optional_literal)
                && let Some(digits) = body.get(at + 1).and_then(optional_child)
                && let Some((class, min, max)) = digit_loop(digits, false)
                && class == digit
            {
                fields.push(NumericTokenFieldPlan {
                    separator,
                    class,
                    min,
                    max,
                    group_optional: false,
                    separator_optional: true,
                    field_optional: true,
                });
                at += 2;
                continue;
            }
            break;
        }

        let mut tail = None;
        if let Some(optional) = body.get(at).and_then(|node| optional_child(node))
            && let Node::Concatenate(parts) = optional
            && let [run, repeated] = parts.as_slice()
            && let Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                ..
            } = peel(run)
            && !class.negated
            && !class.has_ops()
            && let Node::Loop {
                child,
                min: 0,
                max: INFINITE,
                ..
            } = peel(repeated)
            && let Node::Concatenate(repeated) = peel(child)
            && let [separator, repeated_run] = repeated.as_slice()
            && let Some(separator) = literal(separator)
            && let Node::SingleLoop {
                unit: SingleUnit::Set(repeated_class),
                min: 1,
                max: INFINITE,
                ..
            } = peel(repeated_run)
            && repeated_class == class
            && !separator.is_empty()
        {
            tail = Some(NumericTokenTailPlan {
                separator,
                class: class.clone(),
            });
            at += 1;
        }

        let suffix = match body.get(at..) {
            Some([]) => String::new(),
            Some([suffix]) => literal(suffix)?,
            _ => return None,
        };
        if optional_prefix
            .chars()
            .next()
            .is_some_and(|character| digit.contains(character))
            || fields.iter().skip(1).any(|field| {
                field
                    .separator
                    .chars()
                    .next()
                    .is_some_and(|character| digit.contains(character))
            })
            || suffix
                .chars()
                .next()
                .is_some_and(|character| digit.contains(character))
        {
            return None;
        }
        Some(DeterministicNumericSequenceCount::Token {
            prefix,
            optional_prefix,
            fields,
            tail,
            suffix,
            end_anchor,
            probe_required_context: false,
        })
    })();
    if token_plan.is_some() {
        return token_plan;
    }

    let [prefix, digits, optional_field, optional_range] = body else {
        return None;
    };
    let prefix = literal(prefix)?;
    let (digit, _, _) = digit_loop(digits, false)?;
    let Node::Concatenate(field) = optional(optional_field)? else {
        return None;
    };
    let [field_separator, field_digits] = field.as_slice() else {
        return None;
    };
    let field_separator = literal(field_separator)?;
    if digit_loop(field_digits, false)?.0 != digit {
        return None;
    }
    let Node::Concatenate(range) = optional(optional_range)? else {
        return None;
    };
    let [range_separator, range_digits, nested_field] = range.as_slice() else {
        return None;
    };
    if digit_loop(range_digits, false)?.0 != digit {
        return None;
    }
    let Node::Concatenate(nested) = optional(nested_field)? else {
        return None;
    };
    let [nested_separator, nested_digits] = nested.as_slice() else {
        return None;
    };
    if literal(nested_separator)? != field_separator || digit_loop(nested_digits, false)?.0 != digit
    {
        return None;
    }
    let mut range_separators = Vec::new();
    literals(range_separator, &mut range_separators)?;
    if prefix.is_empty()
        || field_separator.is_empty()
        || range_separators.is_empty()
        || range_separators.iter().any(String::is_empty)
        || field_separator
            .chars()
            .next()
            .is_some_and(|character| digit.contains(character))
        || range_separators.iter().any(|separator| {
            separator
                .chars()
                .next()
                .is_some_and(|character| digit.contains(character))
        })
    {
        return None;
    }
    Some(DeterministicNumericSequenceCount::OptionalRange {
        digit,
        prefix,
        field_separator,
        range_separators,
        end_anchor,
    })
}

pub(super) fn delimiter_line_count(root: &Node) -> Option<DelimiterLineCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn byte(node: &Node) -> Option<u8> {
        let Node::One(character) = peel(node) else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [left, separator, right, terminator] = parts.as_slice() else {
        return None;
    };
    let separator = byte(separator)?;
    let terminator = byte(terminator)?;
    let Node::SingleLoop {
        unit: SingleUnit::Notone(left_excluded),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(left)
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Notone(right_excluded),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(right)
    else {
        return None;
    };
    if *left_excluded as u32 != u32::from(separator)
        || *right_excluded as u32 != u32::from(terminator)
    {
        return None;
    }
    Some(DelimiterLineCount {
        separator,
        terminator,
    })
}

pub(super) fn required_class_delimited_count(root: &Node) -> Option<RequiredClassDelimitedCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn delimiter(node: &Node) -> Option<u8> {
        let Node::One(character) = unwrap(node) else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }

    let Node::Concatenate(parts) = unwrap(root) else {
        return None;
    };
    let [open, body, close] = parts.as_slice() else {
        return None;
    };
    let open = delimiter(open)?;
    if delimiter(close)? != open {
        return None;
    }
    let Node::Concatenate(body) = unwrap(body) else {
        return None;
    };
    let [first, rest] = body.as_slice() else {
        return None;
    };
    let first = single_match_class(first)?;
    if first.negated
        || first.has_ops()
        || first.items.is_empty()
        || first.items.len() > 32
        || first
            .items
            .iter()
            .any(|item| !matches!(item, ClassItem::Range(_, _)))
    {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Notone(excluded),
        min: 0,
        max: INFINITE,
        ..
    } = unwrap(rest)
    else {
        return None;
    };
    if *excluded as u32 != u32::from(open) {
        return None;
    }
    let wholly_non_ascii = first
        .items
        .iter()
        .all(|item| matches!(item, ClassItem::Range(lo, _) if !lo.is_ascii()));
    let mut required_leads = Vec::new();
    if wholly_non_ascii {
        let scalar_count = first.items.iter().try_fold(0usize, |count, item| {
            let ClassItem::Range(lo, hi) = item else {
                unreachable!("finite ranges checked above")
            };
            count.checked_add((*hi as usize).checked_sub(*lo as usize)? + 1)
        });
        if scalar_count.is_some_and(|count| count <= 256) {
            for item in &first.items {
                let ClassItem::Range(lo, hi) = item else {
                    unreachable!("finite ranges checked above")
                };
                for scalar in *lo as u32..=*hi as u32 {
                    if let Some(character) = char::from_u32(scalar) {
                        let mut encoded = [0; 4];
                        required_leads.push(character.encode_utf8(&mut encoded).as_bytes()[0]);
                    }
                }
            }
            required_leads.sort_unstable();
            required_leads.dedup();
            if required_leads.len() > 3 {
                required_leads.clear();
            }
        }
    }
    Some(RequiredClassDelimitedCount {
        delimiter: open,
        first,
        required_leads,
    })
}

pub(super) struct MixedGapCandidate {
    pub(super) needle: String,
    pub(super) prefix: Vec<MixedGapPrefix>,
}

pub(super) enum MixedGapPrefix {
    Literal(String),
    Run(SingleUnit),
}

pub(super) fn mixed_gap_alternation_count(root: &Node) -> Option<MixedGapAlternationCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        match unwrap(node) {
            Node::One(character) if character.is_ascii() => Some(character.to_string()),
            Node::Multi(literal) if literal.is_ascii() => Some(literal.clone()),
            _ => None,
        }
    }

    fn nullable_unit_run(node: &Node) -> Option<&SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: 0,
            max: INFINITE,
            ..
        } = unwrap(node)
        else {
            return None;
        };
        Some(unit)
    }

    fn unit_contains(unit: &SingleUnit, character: char) -> bool {
        match unit {
            SingleUnit::One(expected) => *expected == character,
            SingleUnit::Notone(excluded) => *excluded != character,
            SingleUnit::Set(class) => class.contains(character),
        }
    }

    let Node::Alternate(branches) = unwrap(root) else {
        return None;
    };
    if !(2..=8).contains(&branches.len()) {
        return None;
    }
    let mut stable_branches = Vec::with_capacity(branches.len());
    let mut stable_exact = 0usize;
    let mut stable_gapped = 0usize;
    let mut stable = true;
    for branch in branches {
        let parsed = if let Some((literals, false)) =
            as_pure_literal_set(unwrap(branch)).map(RequiredLiteralSet::into_parts)
            && literals.len() == 1
            && literals[0].len() >= 2
            && literals[0].is_ascii()
        {
            stable_exact += 1;
            vec![MixedGapPrefix::Literal(literals[0].clone())]
        } else if let Node::Concatenate(parts) = unwrap(branch) {
            let mut parsed = Vec::with_capacity(parts.len());
            let mut saw_gap = false;
            for part in parts {
                if let Some(literal) = literal(part) {
                    parsed.push(MixedGapPrefix::Literal(literal));
                } else if let Some(unit) = nullable_unit_run(part) {
                    if !matches!(unit, SingleUnit::One(character) if character.is_ascii()) {
                        stable = false;
                        break;
                    }
                    parsed.push(MixedGapPrefix::Run(unit.clone()));
                    saw_gap = true;
                } else {
                    stable = false;
                    break;
                }
            }
            let starts_with_stable_literal = matches!(
                parsed.first(),
                Some(MixedGapPrefix::Literal(literal)) if literal.len() >= 2
            );
            let ends_with_literal = matches!(parsed.last(), Some(MixedGapPrefix::Literal(_)));
            let deterministic = parsed.windows(2).all(|pair| {
                !matches!(
                    pair,
                    [
                        MixedGapPrefix::Run(unit),
                        MixedGapPrefix::Literal(literal)
                    ] if literal
                        .chars()
                        .next()
                        .is_some_and(|character| unit_contains(unit, character))
                )
            });
            if !stable
                || !saw_gap
                || !starts_with_stable_literal
                || !ends_with_literal
                || !deterministic
            {
                stable = false;
                break;
            }
            stable_gapped += 1;
            parsed
        } else {
            stable = false;
            break;
        };
        stable_branches.push(parsed);
    }
    if stable && stable_exact > 0 && stable_gapped > 0 {
        return Some(MixedGapAlternationCount {
            candidates: Vec::new(),
            stable_branches: Some(stable_branches),
        });
    }
    let mut candidates = Vec::with_capacity(branches.len());
    let mut exact = 0;
    let mut gapped = 0;
    for branch in branches {
        if let Some((literals, false)) =
            as_pure_literal_set(unwrap(branch)).map(RequiredLiteralSet::into_parts)
            && literals.len() == 1
            && !literals[0].is_empty()
            && literals[0].is_ascii()
        {
            candidates.push(MixedGapCandidate {
                needle: literals[0].clone(),
                prefix: Vec::new(),
            });
            exact += 1;
            continue;
        }
        let Node::Concatenate(parts) = unwrap(branch) else {
            return None;
        };
        let mut parsed = Vec::with_capacity(parts.len());
        let mut literal_indexes = Vec::new();
        let mut saw_gap = false;
        for part in parts {
            if let Some(literal) = literal(part) {
                literal_indexes.push(parsed.len());
                parsed.push(MixedGapPrefix::Literal(literal));
            } else if let Some(unit) = nullable_unit_run(part) {
                parsed.push(MixedGapPrefix::Run(unit.clone()));
                saw_gap = true;
            } else {
                return None;
            }
        }
        if !saw_gap || literal_indexes.len() < 2 || literal_indexes[0] != 0 {
            return None;
        }
        let selected = literal_indexes
            .iter()
            .copied()
            .skip(1)
            .min_by_key(|&index| {
                let MixedGapPrefix::Literal(literal) = &parsed[index] else {
                    unreachable!()
                };
                (
                    literal
                        .bytes()
                        .map(byte_rank)
                        .min()
                        .map_or(u32::MAX, u32::from),
                    Reverse(literal.len()),
                )
            })?;
        let MixedGapPrefix::Literal(needle) = &parsed[selected] else {
            unreachable!()
        };
        candidates.push(MixedGapCandidate {
            needle: needle.clone(),
            prefix: parsed.drain(..selected).collect(),
        });
        gapped += 1;
    }
    if exact == 0 || gapped == 0 {
        return None;
    }
    let starts = candidates
        .iter()
        .map(|candidate| candidate.needle.as_bytes()[0] as char)
        .collect::<Vec<_>>();
    if candidates.iter().any(|candidate| {
        candidate.prefix.iter().any(|part| {
            matches!(
                part,
                MixedGapPrefix::Run(unit)
                    if starts.iter().any(|&character| unit_contains(unit, character))
            )
        })
    }) {
        return None;
    }
    let mut unique = FastHashSet::default();
    if candidates
        .iter()
        .any(|candidate| !unique.insert(candidate.needle.clone()))
    {
        return None;
    }
    Some(MixedGapAlternationCount {
        candidates,
        stable_branches: None,
    })
}

pub(super) fn modified_keyword_count(root: &Node) -> Option<ModifiedKeywordCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn unit_loop(node: &Node, min: u32, max: u32) -> Option<&SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: actual_min,
            max: actual_max,
            ..
        } = unwrap(node)
        else {
            return None;
        };
        (*actual_min == min && *actual_max == max).then_some(unit)
    }

    fn literal(node: &Node) -> Option<String> {
        match unwrap(node) {
            Node::One(character) if character.is_ascii() => Some(character.to_string()),
            Node::Multi(literal) if literal.is_ascii() => Some(literal.clone()),
            _ => None,
        }
    }

    fn literals(node: &Node) -> Option<Vec<String>> {
        let Node::Alternate(branches) = unwrap(node) else {
            return literal(node).map(|literal| vec![literal]);
        };
        let values = branches.iter().map(literal).collect::<Option<Vec<_>>>()?;
        (values.len() >= 2 && values.len() <= 16).then_some(values)
    }

    let Node::Concatenate(children) = unwrap(root) else {
        return None;
    };
    let [
        Node::Boundary(start_boundary),
        Node::Loop {
            child: prefixes,
            min: 0,
            max: INFINITE,
            ..
        },
        Node::Boundary(keyword_boundary),
        keywords,
        suffix_separator,
        identifier,
    ] = children.as_slice()
    else {
        return None;
    };

    let prefix_branches = match unwrap(prefixes) {
        Node::Alternate(branches) => branches.as_slice(),
        branch => ::core::slice::from_ref(branch),
    };
    if prefix_branches.len() < 2 || prefix_branches.len() > 16 {
        return None;
    }
    let mut modifiers = Vec::with_capacity(prefix_branches.len());
    let mut prefix_separator = None;
    for branch in prefix_branches {
        let Node::Concatenate(parts) = unwrap(branch) else {
            return None;
        };
        let [modifier, separator] = parts.as_slice() else {
            return None;
        };
        modifiers.push(literal(modifier)?);
        let separator = unit_loop(separator, 1, INFINITE)?;
        if prefix_separator
            .as_ref()
            .is_some_and(|previous| previous != separator)
        {
            return None;
        }
        prefix_separator = Some(separator.clone());
    }

    let keywords = literals(keywords)?;
    if keywords
        .iter()
        .chain(&modifiers)
        .any(|literal| literal.len() < 2 || !literal.is_ascii())
    {
        return None;
    }
    let suffix_separator = unit_loop(suffix_separator, 1, INFINITE)?;
    let Node::Concatenate(identifier) = unwrap(identifier) else {
        return None;
    };
    let [identifier_first, identifier_rest] = identifier.as_slice() else {
        return None;
    };
    let identifier_first = single_match_class(identifier_first)?;
    let identifier_rest = unit_loop(identifier_rest, 0, INFINITE)?;

    Some(ModifiedKeywordCount {
        start_boundary: *start_boundary,
        keyword_boundary: *keyword_boundary,
        modifiers,
        prefix_separator: prefix_separator?,
        keywords,
        suffix_separator: suffix_separator.clone(),
        identifier_first,
        identifier_rest: identifier_rest.clone(),
    })
}

pub(super) fn anchored_decimal_fields_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    fn class_loop(node: &Node, minimum: u32) -> Option<(CharClass, LoopKind)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max: INFINITE,
            kind,
        } = capture_child(node)
        else {
            return None;
        };
        (*min == minimum && !class.negated && !class.has_ops()).then(|| (class.clone(), *kind))
    }
    fn decimal(node: &Node) -> Option<(CharClass, u8)> {
        let Node::Concatenate(parts) = capture_child(node) else {
            return None;
        };
        let [first, point, last] = parts.as_slice() else {
            return None;
        };
        let (digits, kind) = class_loop(first, 0)?;
        if !matches!(kind, LoopKind::Greedy | LoopKind::Lazy) || class_loop(last, 1)?.0 != digits {
            return None;
        }
        let Node::SingleLoop {
            unit: SingleUnit::One(point),
            min: 0,
            max: 1,
            ..
        } = capture_child(point)
        else {
            return None;
        };
        if !point.is_ascii() || digits.contains(*point) {
            return None;
        }
        let supported = matches!(
            digits.items.as_slice(),
            [ClassItem::Builtin(Builtin::Digit | Builtin::AsciiDigit)]
        ) || digits.items.iter().all(|item| {
            matches!(item,
                ClassItem::Range(_, last) if last.is_ascii())
        });
        supported.then_some((digits, *point as u8))
    }
    fn byte(node: &Node) -> Option<u8> {
        let Node::One(character) = capture_child(node) else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }

    let Node::Concatenate(parts) = capture_child(root) else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        leading,
        rest @ ..,
        Node::Anchor(AnchorKind::End),
    ] = parts.as_slice()
    else {
        return None;
    };
    let (whitespace, _) = class_loop(leading, 0)?;
    let (digits, point) = decimal(rest.first()?)?;
    if !reverse_units_disjoint(
        &SingleUnit::Set(whitespace.clone()),
        &SingleUnit::Set(digits.clone()),
    ) || whitespace.contains(point as char)
    {
        return None;
    }
    let mut rest = rest;
    let mut delimiter = None;
    let mut markers = Vec::new();
    let mut optional_tail = false;
    loop {
        if decimal(rest.first()?)? != (digits.clone(), point) {
            return None;
        }
        rest = &rest[1..];
        let marker = if rest.first().is_some_and(|node| byte(node).is_some()) {
            let marker = byte(&rest[0])?;
            if digits.contains(marker as char)
                || whitespace.contains(marker as char)
                || marker == point
            {
                return None;
            }
            rest = &rest[1..];
            Some(marker)
        } else {
            None
        };
        markers.push(marker);
        if markers.len() > 8 || class_loop(rest.first()?, 0)?.0 != whitespace {
            return None;
        }
        rest = &rest[1..];
        if rest.is_empty() {
            break;
        }
        if let [optional] = rest
            && let Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            } = capture_child(optional)
            && let Node::Concatenate(tail) = capture_child(child)
            && let [separator, spacing, number, trailing] = tail.as_slice()
            && Some(byte(separator)?) == delimiter
            && class_loop(spacing, 0)?.0 == whitespace
            && decimal(number)? == (digits.clone(), point)
            && class_loop(trailing, 0)?.0 == whitespace
        {
            optional_tail = true;
            break;
        }
        let separator = byte(rest.first()?)?;
        if delimiter.is_some_and(|delimiter| delimiter != separator)
            || digits.contains(separator as char)
            || whitespace.contains(separator as char)
            || separator == point
            || markers.contains(&Some(separator))
        {
            return None;
        }
        delimiter = Some(separator);
        if class_loop(rest.get(1)?, 0)?.0 != whitespace {
            return None;
        }
        rest = &rest[2..];
    }
    let delimiter = delimiter?;
    if markers.len() < 2 || markers.contains(&Some(delimiter)) {
        return None;
    }
    Some(DirectAnchoredStartCount::DecimalFields {
        whitespace,
        digits,
        decimal: point,
        delimiter,
        markers,
        optional_tail,
    })
}

pub(super) fn anchored_separated_fields_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    fn class_run(node: &Node) -> Option<(&CharClass, LoopKind)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: INFINITE,
            kind,
        } = capture_child(node)
        else {
            return None;
        };
        (!class.negated && !class.has_ops()).then_some((class, *kind))
    }
    let Node::Concatenate(parts) = capture_child(root) else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        prefix,
        header,
        rest @ ..,
        Node::Anchor(AnchorKind::End),
    ] = parts.as_slice()
    else {
        return None;
    };
    let prefix = match capture_child(prefix) {
        Node::One(character) if character.is_ascii() => character.to_string(),
        Node::Multi(text) if !text.is_empty() && text.is_ascii() => text.clone(),
        _ => return None,
    };
    let Node::Concatenate(header) = capture_child(header) else {
        return None;
    };
    let [first, terminal] = header.as_slice() else {
        return None;
    };
    let (first, kind) = class_run(first)?;
    if !matches!(kind, LoopKind::Greedy | LoopKind::Lazy) {
        return None;
    }
    let (terminal, _) = class_run(terminal)?;
    if rest.len() % 2 != 0 || !(4..=16).contains(&rest.len()) {
        return None;
    }
    let mut delimiter = None;
    let mut excluded = None;
    for (index, pair) in rest.chunks_exact(2).enumerate() {
        let Node::One(separator) = capture_child(&pair[0]) else {
            return None;
        };
        let Node::SingleLoop {
            unit: SingleUnit::Notone(forbidden),
            min: 1,
            max: INFINITE,
            kind,
        } = capture_child(&pair[1])
        else {
            return None;
        };
        if !separator.is_ascii()
            || !forbidden.is_ascii()
            || separator == forbidden
            || first.contains(*separator)
            || terminal.contains(*separator)
            || delimiter.is_some_and(|previous| previous != *separator as u8)
            || excluded.is_some_and(|previous| previous != *forbidden as u8)
            || (index + 1 < rest.len() / 2 && !matches!(kind, LoopKind::Greedy | LoopKind::Lazy))
        {
            return None;
        }
        delimiter = Some(*separator as u8);
        excluded = Some(*forbidden as u8);
    }
    Some(DirectAnchoredStartCount::SeparatedFields {
        prefix,
        first: first.clone(),
        terminal: terminal.clone(),
        delimiter: delimiter?,
        excluded: excluded?,
        fields: rest.len() / 2,
    })
}

pub(super) fn anchored_dotted_assignment_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    fn class_loop(node: &Node, minimum: u32) -> Option<&CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max: INFINITE,
            ..
        } = capture_child(node)
        else {
            return None;
        };
        (*min == minimum && !class.negated && !class.has_ops()).then_some(class)
    }
    let Node::Concatenate(parts) = capture_child(root) else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        header,
        spacing,
        assignment,
        after_assignment,
        field,
        trailing,
        Node::Anchor(AnchorKind::End),
    ] = parts.as_slice()
    else {
        return None;
    };
    let word = class_loop(header, 1)?;
    let whitespace = class_loop(spacing, 0)?;
    if class_loop(after_assignment, 0)? != whitespace
        || class_loop(trailing, 0)? != whitespace
        || !(reverse_units_disjoint(
            &SingleUnit::Set(word.clone()),
            &SingleUnit::Set(whitespace.clone()),
        ) || matches!(
            (word.items.as_slice(), whitespace.items.as_slice()),
            (
                [ClassItem::Builtin(Builtin::Word)],
                [ClassItem::Builtin(
                    Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
                )]
            )
        ))
    {
        return None;
    }
    let Node::One(assignment) = capture_child(assignment) else {
        return None;
    };
    let Node::Concatenate(field) = capture_child(field) else {
        return None;
    };
    let [first, repeated] = field.as_slice() else {
        return None;
    };
    if class_loop(first, 1)? != word {
        return None;
    }
    let Node::Loop {
        child,
        min: 1,
        max: INFINITE,
        ..
    } = capture_child(repeated)
    else {
        return None;
    };
    let Node::Concatenate(segment) = capture_child(child) else {
        return None;
    };
    let [separator, run] = segment.as_slice() else {
        return None;
    };
    let Node::One(separator) = capture_child(separator) else {
        return None;
    };
    if class_loop(run, 1)? != word
        || assignment == separator
        || [*assignment, *separator].iter().any(|character| {
            !character.is_ascii() || word.contains(*character) || whitespace.contains(*character)
        })
    {
        return None;
    }
    Some(DirectAnchoredStartCount::DottedAssignment {
        word: word.clone(),
        whitespace: whitespace.clone(),
        assignment: *assignment as u8,
        separator: *separator as u8,
    })
}

pub(super) fn anchored_decimal_unit_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    fn digit_run(node: &Node, minimum: u32) -> Option<(&CharClass, LoopKind)> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min,
            max: INFINITE,
            kind,
        } = capture_child(node)
        else {
            return None;
        };
        (*min == minimum && !class.negated && !class.has_ops()).then_some((class, *kind))
    }
    fn optional_byte(node: &Node) -> Option<u8> {
        let Node::SingleLoop {
            unit: SingleUnit::One(character),
            min: 0,
            max: 1,
            ..
        } = capture_child(node)
        else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }
    fn finite_units(node: &Node) -> bool {
        match capture_child(node) {
            Node::One(_) | Node::Multi(_) => true,
            Node::Concatenate(parts) | Node::Alternate(parts) => parts.iter().all(finite_units),
            Node::SingleLoop {
                unit: SingleUnit::One(_),
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            } => true,
            Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            } => finite_units(child),
            _ => false,
        }
    }
    let Node::Concatenate(parts) = capture_child(root) else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        number,
        spacing,
        unit,
        Node::Anchor(AnchorKind::End),
    ] = parts.as_slice()
    else {
        return None;
    };
    let Node::Concatenate(number) = capture_child(number) else {
        return None;
    };
    let [sign, first, point, last] = number.as_slice() else {
        return None;
    };
    let sign = optional_byte(sign)?;
    let point = optional_byte(point)?;
    let (digits, kind) = if let Some(run) = digit_run(first, 0) {
        run
    } else {
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Lazy,
        } = capture_child(first)
        else {
            return None;
        };
        digit_run(child, 1)?
    };
    if !matches!(kind, LoopKind::Greedy | LoopKind::Lazy) || digit_run(last, 1)?.0 != digits {
        return None;
    }
    let Node::SingleLoop {
        unit: spacing,
        min: 0,
        max: INFINITE,
        ..
    } = capture_child(spacing)
    else {
        return None;
    };
    let whitespace = crate::reduce::unit_to_class(spacing);
    if whitespace.negated
        || whitespace.has_ops()
        || !reverse_units_disjoint(&SingleUnit::Set(digits.clone()), spacing)
        || sign == point
        || [sign, point]
            .iter()
            .any(|byte| digits.contains(*byte as char) || whitespace.contains(*byte as char))
    {
        return None;
    }
    let Node::Loop {
        child,
        min: 0,
        max: 1,
        kind: LoopKind::Greedy | LoopKind::Lazy,
    } = capture_child(unit)
    else {
        return None;
    };
    if !finite_units(child) {
        return None;
    }
    let (mut units, false) = as_pure_literal_set(capture_child(child))?.into_parts() else {
        return None;
    };
    if !(1..=64).contains(&units.len())
        || units.iter().any(|unit| {
            unit.is_empty()
                || !unit.is_ascii()
                || unit.chars().next().is_some_and(|ch| {
                    digits.contains(ch) || whitespace.contains(ch) || ch == point as char
                })
        })
    {
        return None;
    }
    units.sort();
    units.dedup();
    Some(DirectAnchoredStartCount::DecimalUnit {
        digits: digits.clone(),
        whitespace,
        sign,
        point,
        units,
    })
}

pub(super) fn anchored_keyword_boundary_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    let Node::Concatenate(parts) = capture_child(root) else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        prefix,
        keywords,
        boundary,
    ] = parts.as_slice()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit,
        min: 0,
        max: INFINITE,
        ..
    } = capture_child(prefix)
    else {
        return None;
    };
    let prefix = crate::reduce::unit_to_class(unit);
    if prefix.negated || prefix.has_ops() {
        return None;
    }
    let Node::Boundary(boundary) = capture_child(boundary) else {
        return None;
    };
    if !matches!(
        boundary,
        BoundaryKind::Boundary
            | BoundaryKind::EcmaBoundary
            | BoundaryKind::PythonBoundary
            | BoundaryKind::DotNetBoundary
            | BoundaryKind::JavaBoundary
            | BoundaryKind::WordEnd
            | BoundaryKind::AsciiWordEnd
    ) {
        return None;
    }
    let (keywords, false) = as_pure_literal_set(capture_child(keywords))?.into_parts() else {
        return None;
    };
    if !(2..=64).contains(&keywords.len())
        || keywords.iter().any(|keyword| {
            keyword.is_empty()
                || !keyword.is_ascii()
                || prefix.contains(keyword.as_bytes()[0] as char)
        })
    {
        return None;
    }
    Some(DirectAnchoredStartCount::KeywordBoundary {
        prefix,
        keywords,
        boundary: *boundary,
    })
}

pub(super) fn anchored_prefix_gap_marker_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn flatten(node: &Node, parts: &mut Vec<Node>) {
        match node {
            Node::Capture { child, .. } => flatten(child, parts),
            Node::Concatenate(children) => {
                for child in children {
                    flatten(child, parts);
                }
            }
            node => parts.push(node.clone()),
        }
    }
    let mut parts = Vec::new();
    flatten(root, &mut parts);
    let [
        Node::Anchor(AnchorKind::Beginning),
        prefix @ ..,
        gap,
        marker,
        terminal,
    ] = parts.as_slice()
    else {
        return None;
    };
    let Node::SingleLoop {
        unit: SingleUnit::Notone(excluded),
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Lazy,
    } = gap
    else {
        return None;
    };
    if !excluded.is_ascii()
        || !matches!(
            terminal,
            Node::SingleLoop {
                min: 0,
                max: INFINITE,
                ..
            }
        )
    {
        return None;
    }
    let (markers, false) = as_pure_literal_set(marker)?.into_parts() else {
        return None;
    };
    let [marker] = markers.as_slice() else {
        return None;
    };
    let (prefixes, false) = as_pure_literal_set(&Node::Concatenate(prefix.to_vec()))?.into_parts()
    else {
        return None;
    };
    if !(1..=16).contains(&prefixes.len())
        || prefixes
            .iter()
            .any(|prefix| prefix.is_empty() || !prefix.is_ascii())
        || marker.is_empty()
        || !marker.is_ascii()
        || marker.contains(*excluded)
    {
        return None;
    }
    Some(DirectAnchoredStartCount::PrefixGapMarker {
        prefixes,
        excluded: *excluded as u8,
        marker: marker.clone(),
    })
}

pub(super) fn anchored_identifier_list_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    fn flatten<'a>(node: &'a Node, parts: &mut Vec<&'a Node>) {
        match capture_child(node) {
            Node::Concatenate(children) => {
                for child in children {
                    flatten(child, parts);
                }
            }
            node => parts.push(node),
        }
    }
    fn run(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit,
            min: 0,
            max: INFINITE,
            ..
        } = capture_child(node)
        else {
            return None;
        };
        let class = crate::reduce::unit_to_class(unit);
        (!class.negated && !class.has_ops()).then_some(class)
    }
    fn optional(node: &Node) -> Option<&Node> {
        let Node::Loop {
            child,
            min: 0,
            max: 1,
            kind: LoopKind::Greedy | LoopKind::Lazy,
        } = capture_child(node)
        else {
            return None;
        };
        Some(child)
    }
    let mut parts = Vec::new();
    flatten(root, &mut parts);
    let [
        Node::Anchor(AnchorKind::Beginning),
        opening,
        Node::Set(head),
        tail,
        repeated,
        closing,
        Node::Anchor(AnchorKind::End),
    ] = parts.as_slice()
    else {
        return None;
    };
    let tail = run(tail)?;
    let mut opening_parts = Vec::new();
    flatten(optional(opening)?, &mut opening_parts);
    let [Node::One(open), leading] = opening_parts.as_slice() else {
        return None;
    };
    let whitespace = run(leading)?;
    let mut closing_parts = Vec::new();
    flatten(optional(closing)?, &mut closing_parts);
    let [trailing, Node::One(close)] = closing_parts.as_slice() else {
        return None;
    };
    let Node::Loop {
        child,
        min: 0,
        max: INFINITE,
        ..
    } = capture_child(repeated)
    else {
        return None;
    };
    let mut repeated_parts = Vec::new();
    flatten(child, &mut repeated_parts);
    let [
        before,
        Node::One(separator),
        after,
        Node::Set(repeated_head),
        repeated_tail,
    ] = repeated_parts.as_slice()
    else {
        return None;
    };
    if *head != *repeated_head
        || tail != run(repeated_tail)?
        || whitespace != run(before)?
        || whitespace != run(after)?
        || whitespace != run(trailing)?
        || head.negated
        || head.has_ops()
        || !class_matches_no_non_ascii(head)
        || !(0u8..128).any(|byte| head.contains(byte as char))
        || [*open, *close, *separator].iter().any(|ch| {
            !ch.is_ascii() || head.contains(*ch) || tail.contains(*ch) || whitespace.contains(*ch)
        })
        || open == close
        || open == separator
        || close == separator
        || [head, &tail, &whitespace].iter().any(|class| {
            class
                .items
                .iter()
                .any(|item| matches!(item, ClassItem::Builtin(Builtin::CaseFolded { .. })))
        })
    {
        return None;
    }
    let word_space = matches!(tail.items.as_slice(), [ClassItem::Builtin(Builtin::Word)])
        && matches!(
            whitespace.items.as_slice(),
            [ClassItem::Builtin(
                Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
            )]
        );
    if !word_space
        && !reverse_units_disjoint(
            &SingleUnit::Set(tail.clone()),
            &SingleUnit::Set(whitespace.clone()),
        )
    {
        return None;
    }
    if (0u8..128).any(|byte| head.contains(byte as char) && whitespace.contains(byte as char)) {
        return None;
    }
    Some(DirectAnchoredStartCount::IdentifierList {
        head: (*head).clone(),
        tail,
        whitespace,
        open: *open as u8,
        close: *close as u8,
        separator: *separator as u8,
    })
}

pub(super) fn anchored_path_fields_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    fn flatten<'a>(node: &'a Node, parts: &mut Vec<&'a Node>) {
        match capture_child(node) {
            Node::Concatenate(children) => {
                for child in children {
                    flatten(child, parts);
                }
            }
            node => parts.push(node),
        }
    }
    fn finite(node: &Node) -> bool {
        match capture_child(node) {
            Node::One(_) | Node::Multi(_) => true,
            Node::Concatenate(parts) | Node::Alternate(parts) => parts.iter().all(finite),
            Node::SingleLoop {
                unit: SingleUnit::One(_),
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            } => true,
            Node::Loop {
                child,
                min: 0,
                max: 1,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            } => finite(child),
            _ => false,
        }
    }
    let mut parts = Vec::new();
    flatten(root, &mut parts);
    if !matches!(parts.first(), Some(Node::Anchor(AnchorKind::Beginning)))
        || !matches!(parts.last(), Some(Node::Anchor(AnchorKind::End)))
    {
        return None;
    }
    let mut at = 1;
    let mut field = None;
    let mut separator = None;
    let mut fields = 0;
    while let Some(
        [
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 1,
                max: INFINITE,
                ..
            },
            Node::One(ch),
        ],
    ) = parts.get(at..at + 2)
    {
        if class.negated
            || class.has_ops()
            || !ch.is_ascii()
            || class.contains(*ch)
            || field.as_ref().is_some_and(|old| old != class)
            || separator.is_some_and(|old| old != *ch as u8)
            || class
                .items
                .iter()
                .any(|item| matches!(item, ClassItem::Builtin(Builtin::CaseFolded { .. })))
        {
            return None;
        }
        field = Some(class.clone());
        separator = Some(*ch as u8);
        fields += 1;
        at += 2;
    }
    if !(2..=8).contains(&fields) {
        return None;
    }
    let Node::SingleLoop {
        unit: SingleUnit::Notone(excluded),
        min: 1,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Lazy,
    } = *parts.get(at)?
    else {
        return None;
    };
    if !excluded.is_ascii() {
        return None;
    }
    at += 1;
    let suffix_end = parts.len().checked_sub(3)?;
    let Node::One(delimiter) = *parts.get(suffix_end)? else {
        return None;
    };
    let Node::SingleLoop {
        unit: terminal,
        min: 1,
        max: INFINITE,
        ..
    } = *parts.get(suffix_end + 1)?
    else {
        return None;
    };
    if delimiter != excluded || at >= suffix_end {
        return None;
    }
    let mut ending_parts = Vec::new();
    for index in at..suffix_end {
        let mut node = (*parts[index]).clone();
        if let Node::SingleLoop {
            unit: SingleUnit::One(ch),
            min: 0,
            max: 1,
            kind: LoopKind::Atomic,
        } = &mut node
        {
            let disjoint = if index + 1 == suffix_end {
                *ch != *delimiter
            } else {
                let (next, false) = as_pure_literal_set(parts[index + 1])?.into_parts() else {
                    return None;
                };
                !next.is_empty()
                    && next
                        .iter()
                        .all(|literal| literal.chars().next().is_some_and(|first| first != *ch))
            };
            if !disjoint {
                return None;
            }
            // Disjoint following scalars make optional atomic consumption unambiguous.
            if let Node::SingleLoop { kind, .. } = &mut node {
                *kind = LoopKind::Greedy;
            }
        }
        if !finite(&node) {
            return None;
        }
        ending_parts.push(node);
    }
    let ending = Node::Concatenate(ending_parts);
    let (endings, false) = as_pure_literal_set(&ending)?.into_parts() else {
        return None;
    };
    if !(1..=16).contains(&endings.len())
        || endings
            .iter()
            .any(|ending| ending.is_empty() || !ending.is_ascii() || ending.contains(*delimiter))
    {
        return None;
    }
    Some(DirectAnchoredStartCount::PathFields {
        field: field?,
        separator: separator?,
        fields,
        delimiter: *delimiter as u8,
        endings,
        terminal: terminal.clone(),
    })
}

pub(super) fn anchored_headed_segments_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }
    fn flatten<'a>(node: &'a Node, parts: &mut Vec<&'a Node>) {
        match capture_child(node) {
            Node::Concatenate(children) => {
                for child in children {
                    flatten(child, parts);
                }
            }
            node => parts.push(node),
        }
    }
    fn tail_class(node: &Node) -> Option<CharClass> {
        let Node::SingleLoop {
            unit,
            min: 0,
            max: INFINITE,
            ..
        } = capture_child(node)
        else {
            return None;
        };
        let class = crate::reduce::unit_to_class(unit);
        (!class.negated && !class.has_ops()).then_some(class)
    }
    let mut parts = Vec::new();
    flatten(root, &mut parts);
    let (Node::Anchor(AnchorKind::Beginning), Node::Anchor(AnchorKind::End)) =
        (*parts.first()?, *parts.last()?)
    else {
        return None;
    };
    let body = &parts[1..parts.len() - 1];
    let (optional, first, tail, repeated) = match body {
        [first, tail, repeated] => (None, *first, *tail, *repeated),
        [optional, first, tail, repeated] => (Some(*optional), *first, *tail, *repeated),
        _ => return None,
    };
    let Node::Set(first) = first else {
        return None;
    };
    let tail = tail_class(tail)?;
    let Node::Loop {
        child,
        min: 0,
        max: INFINITE,
        ..
    } = repeated
    else {
        return None;
    };
    let mut repeated = Vec::new();
    flatten(child, &mut repeated);
    let [separator, Node::Set(repeated_first), repeated_tail] = repeated.as_slice() else {
        return None;
    };
    let literals = as_pure_literal_set(separator)?;
    let (literals, false) = literals.into_parts() else {
        return None;
    };
    let [separator] = literals.as_slice() else {
        return None;
    };
    if first != repeated_first
        || tail != tail_class(repeated_tail)?
        || first.negated
        || first.has_ops()
        || !class_matches_no_non_ascii(first)
        || !(0u8..128).any(|byte| first.contains(byte as char))
        || separator.is_empty()
        || separator.len() > 16
        || !separator.is_ascii()
        || separator
            .chars()
            .any(|ch| first.contains(ch) || tail.contains(ch))
        || [first, &tail].iter().any(|class| {
            class
                .items
                .iter()
                .any(|item| matches!(item, ClassItem::Builtin(Builtin::CaseFolded { .. })))
        })
    {
        return None;
    }
    if let Some(optional) = optional {
        match capture_child(optional) {
            Node::Loop {
                child,
                min: 0,
                max: 1,
                ..
            } => {
                let literals = as_pure_literal_set(capture_child(child))?;
                let (literals, false) = literals.into_parts() else {
                    return None;
                };
                if literals.as_slice() != [separator.clone()] {
                    return None;
                }
            }
            Node::SingleLoop {
                unit: SingleUnit::One(ch),
                min: 0,
                max: 1,
                ..
            } if separator == &ch.to_string() => {}
            _ => return None,
        }
    }
    Some(DirectAnchoredStartCount::HeadedSegments {
        first: first.clone(),
        tail,
        separator: separator.clone(),
        optional_leading: optional.is_some(),
    })
}

pub(super) fn direct_anchored_start_count(root: &Node) -> Option<DirectAnchoredStartCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        match peel(node) {
            Node::One(character) => Some(character.to_string()),
            Node::Multi(literal) if !literal.is_empty() => Some(literal.clone()),
            Node::Concatenate(parts) => {
                let mut output = String::new();
                for part in parts {
                    output.push_str(&literal(part)?);
                }
                (!output.is_empty()).then_some(output)
            }
            _ => None,
        }
    }

    fn capture_child(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => capture_child(child),
            _ => node,
        }
    }

    fn class_loop(node: &Node, min: u32) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min && !class.negated && !class.has_ops()).then(|| class.clone())
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    if !matches!(
        parts.first().map(peel),
        Some(Node::Anchor(AnchorKind::Beginning))
    ) {
        return None;
    }
    if let Some(plan) = anchored_decimal_fields_count(root) {
        return Some(plan);
    }
    if let Some(plan) = anchored_separated_fields_count(root) {
        return Some(plan);
    }
    if let Some(plan) = anchored_dotted_assignment_count(root) {
        return Some(plan);
    }
    if let Some(plan) = anchored_decimal_unit_count(root) {
        return Some(plan);
    }
    if let Some(plan) = anchored_keyword_boundary_count(root) {
        return Some(plan);
    }
    if let Some(plan) = anchored_headed_segments_count(root) {
        return Some(plan);
    }
    if let Some(plan) = anchored_path_fields_count(root) {
        return Some(plan);
    }
    if let Some(plan) = anchored_identifier_list_count(root) {
        return Some(plan);
    }
    if let Some(plan) = anchored_prefix_gap_marker_count(root) {
        return Some(plan);
    }
    if let [
        _,
        body,
        Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = parts.as_slice()
        && let Some(literal) = literal(body)
    {
        return Some(DirectAnchoredStartCount::Exact { literal, end: *end });
    }
    if let [_, body] = parts.as_slice()
        && let Some(literal) = literal(body)
    {
        return Some(DirectAnchoredStartCount::Prefix { literal });
    }
    if matches!(capture_child(root), Node::Concatenate(_))
        && let [_, prefix, keywords, separator, body, suffix] = parts.as_slice()
        && let Node::SingleLoop {
            unit: prefix,
            min: 0,
            max: INFINITE,
            ..
        } = capture_child(prefix)
        && let prefix = crate::reduce::unit_to_class(prefix)
        && !prefix.negated
        && !prefix.has_ops()
        && !prefix
            .items
            .iter()
            .any(|item| matches!(item, ClassItem::Builtin(Builtin::CaseFolded { .. })))
        && let Some(literals) = as_pure_literal_set(capture_child(keywords))
        && !literals.case_insensitive
        && let separator = match capture_child(separator) {
            Node::One(ch) => Some(SingleUnit::One(*ch)),
            Node::Notone(ch) => Some(SingleUnit::Notone(*ch)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            _ => None,
        }
        && let Some(separator) = separator
        && let Node::SingleLoop {
            unit: body,
            min: 1,
            max: INFINITE,
            kind: LoopKind::Greedy | LoopKind::Lazy,
        } = capture_child(body)
        && let Node::Concatenate(suffix) = capture_child(suffix)
        && let [delimiter, terminal] = suffix.as_slice()
        && let Node::One(delimiter) = capture_child(delimiter)
        && delimiter.is_ascii()
        && let Node::SingleLoop {
            unit: terminal,
            min: 1,
            max: INFINITE,
            ..
        } = capture_child(terminal)
    {
        let (keywords, _) = literals.into_parts();
        if !keywords.is_empty()
            && keywords.iter().all(|keyword| {
                keyword
                    .chars()
                    .next()
                    .is_some_and(|ch| !prefix.contains(ch))
            })
        {
            return Some(DirectAnchoredStartCount::KeywordField {
                prefix,
                keywords,
                separator,
                body: body.clone(),
                delimiter: *delimiter as u8,
                terminal: terminal.clone(),
            });
        }
    }
    if let [
        _,
        prefix @ ..,
        field,
        terminal,
        delimiter,
        Node::Anchor(AnchorKind::End),
    ] = parts.as_slice()
        && let Node::One(delimiter) = peel(delimiter)
        && delimiter.is_ascii()
        && matches!(
            capture_child(field),
            Node::SingleLoop {
                unit: SingleUnit::Notone(excluded),
                min: 0,
                max: INFINITE,
                kind: LoopKind::Greedy | LoopKind::Lazy,
            } if excluded == delimiter
        )
        && let Node::SingleLoop {
            unit: terminal,
            min: 1,
            max: INFINITE,
            ..
        } = peel(terminal)
        && !crate::reduce::unit_to_class(terminal).contains(*delimiter)
        && let Some(literals) = as_pure_literal_set(&Node::Concatenate(prefix.to_vec()))
        && !literals.case_insensitive
    {
        let (prefixes, _) = literals.into_parts();
        if !prefixes.is_empty() && prefixes.iter().all(|prefix| !prefix.is_empty()) {
            // A backtrackable excluded field can leave one required terminal scalar.
            return Some(DirectAnchoredStartCount::DelimitedTerminal {
                prefixes,
                delimiter: *delimiter as u8,
                terminal: terminal.clone(),
            });
        }
    }
    if let [
        _,
        prefix @ ..,
        field,
        delimiter,
        tail,
        Node::Anchor(AnchorKind::End | AnchorKind::EndZ),
    ] = parts.as_slice()
        && let Node::One(delimiter) = peel(delimiter)
        && delimiter.is_ascii()
        && matches!(
            peel(field),
            Node::SingleLoop {
                unit: SingleUnit::Notone(excluded),
                min: 1,
                max: INFINITE,
                ..
            } if excluded == delimiter
        )
        && matches!(
            peel(tail),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min: 0,
                max: INFINITE,
                ..
            } if !class.negated
                && !class.has_ops()
                && matches!(class.items.as_slice(), [ClassItem::Range('\0', '\u{10ffff}')])
        )
        && let Some(literals) = as_pure_literal_set(&Node::Concatenate(prefix.to_vec()))
        && !literals.case_insensitive
    {
        let (prefixes, _) = literals.into_parts();
        if !prefixes.is_empty() && prefixes.iter().all(|prefix| !prefix.is_empty()) {
            // The excluded delimiter fixes the field end; the tail accepts every remainder.
            return Some(DirectAnchoredStartCount::DelimitedRecord {
                prefixes,
                delimiter: *delimiter as u8,
            });
        }
    }
    if let [
        _,
        Node::SingleLoop {
            unit: prefix,
            min: 0,
            max: INFINITE,
            ..
        },
        keywords,
        tail,
    ] = parts.as_slice()
        && let prefix = crate::reduce::unit_to_class(prefix)
        && !prefix.negated
        && !prefix.has_ops()
        && !prefix
            .items
            .iter()
            .any(|item| matches!(item, ClassItem::Builtin(Builtin::CaseFolded { .. })))
        && let Some(literals) = as_pure_literal_set(keywords)
        && !literals.case_insensitive
    {
        let (keywords, _) = literals.into_parts();
        let tail = match peel(tail) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Notone(character) => Some(SingleUnit::Notone(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            _ => None,
        };
        if let Some(tail) = tail
            && !keywords.is_empty()
            && keywords.iter().all(|keyword| {
                keyword
                    .chars()
                    .next()
                    .is_some_and(|first| !prefix.contains(first))
            })
        {
            // Disjoint first characters prove the prefix's only viable end.
            return Some(DirectAnchoredStartCount::ClassKeywords {
                prefix,
                keywords,
                tail,
            });
        }
    }
    let [_, alternatives, trailing_whitespace] = parts.as_slice() else {
        return None;
    };
    let trailing_whitespace = class_loop(trailing_whitespace, 1)?;
    let Node::Alternate(branches) = peel(alternatives) else {
        return None;
    };
    let [bullet, number] = branches.as_slice() else {
        return None;
    };
    let Node::Concatenate(bullet) = peel(bullet) else {
        return None;
    };
    let [bullet_whitespace, markers] = bullet.as_slice() else {
        return None;
    };
    let whitespace = class_loop(bullet_whitespace, 0)?;
    if whitespace != trailing_whitespace {
        return None;
    }
    let Node::Set(markers) = peel(markers) else {
        return None;
    };
    let marker_mask = ascii_bitmap(markers)?;
    if markers.negated
        || markers.has_ops()
        || marker_mask == 0
        || marker_mask.count_ones() > 8
        || (0u8..0x80)
            .any(|byte| ((marker_mask >> byte) & 1 != 0) && whitespace.contains(byte as char))
    {
        return None;
    }
    let Node::Concatenate(number) = peel(number) else {
        return None;
    };
    let [number_whitespace, digits, dot] = number.as_slice() else {
        return None;
    };
    if class_loop(number_whitespace, 0)? != whitespace || !matches!(peel(dot), Node::One('.')) {
        return None;
    }
    let digit = class_loop(digits, 1)?;
    if digit.contains('.')
        || (0u8..0x80).any(|byte| ((marker_mask >> byte) & 1 != 0) && digit.contains(byte as char))
    {
        return None;
    }
    Some(DirectAnchoredStartCount::ListMarker {
        whitespace,
        digit,
        marker_mask,
    })
}

pub(super) fn anchored_bounded_run_count(root: &Node) -> Option<AnchoredBoundedRunCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn unit(node: &Node) -> Option<SingleUnit> {
        match unwrap(node) {
            Node::One(character) => Some(SingleUnit::One(*character)),
            Node::Notone(character) => Some(SingleUnit::Notone(*character)),
            Node::Set(class) => Some(SingleUnit::Set(class.clone())),
            _ => None,
        }
    }

    let Node::Concatenate(children) = unwrap(root) else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        Node::SingleLoop {
            unit: run,
            min,
            max,
            ..
        },
        final_unit,
        Node::Anchor(AnchorKind::End),
    ] = children.as_slice()
    else {
        return None;
    };
    if *max == INFINITE || *max > 4096 {
        return None;
    }
    let SingleUnit::Set(run_class) = run else {
        return None;
    };
    let SingleUnit::Set(final_class) = unit(final_unit)? else {
        return None;
    };
    if !run_class.negated || !final_class.negated {
        return None;
    }
    let run_forbidden_mask = ascii_bitmap(run_class)?;
    let ascii_run_forbidden = (0..128)
        .filter(|byte| run_forbidden_mask & (1u128 << byte) != 0)
        .collect();
    let ascii_final_forbidden_mask = ascii_bitmap(&final_class)?;
    Some(AnchoredBoundedRunCount {
        run: run.clone(),
        min: *min,
        max: *max,
        final_unit: SingleUnit::Set(final_class),
        ascii_run_forbidden,
        ascii_final_forbidden_mask,
    })
}

#[derive(Clone)]
pub(super) struct AnchoredAsciiRun {
    pub(super) mask: u128,
    pub(super) min: u32,
    pub(super) max: u32,
    pub(super) kind: LoopKind,
}

#[derive(Clone)]
pub(super) enum AnchoredAsciiFixedPart {
    Run { mask: u128, width: u32 },
    Literal(Vec<u8>),
}

#[derive(Clone)]
pub(super) enum AnchoredAsciiValidator {
    Fixed {
        parts: Vec<AnchoredAsciiFixedPart>,
        width: u32,
        end: AnchorKind,
    },
    SeparatedRuns {
        first: AnchoredAsciiRun,
        first_separator: Vec<u8>,
        middle: AnchoredAsciiRun,
        second_separator: Vec<u8>,
        last: AnchoredAsciiRun,
        end: AnchorKind,
    },
}

pub(super) fn anchored_ascii_validator(root: &Node) -> Option<AnchoredAsciiValidator> {
    enum Part {
        Run(AnchoredAsciiRun),
        Literal(Vec<u8>),
    }

    fn peel_root(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel_root(child),
            _ => node,
        }
    }

    fn peel_capture(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } => peel_capture(child),
            _ => node,
        }
    }

    fn class_mask(class: &CharClass) -> Option<u128> {
        if !class_ascii_ranges_only(class) {
            return None;
        }
        let mask = (0u8..0x80).fold(0u128, |mask, byte| {
            mask | (u128::from(class.contains(byte as char)) << byte)
        });
        (mask != 0).then_some(mask)
    }

    fn part(node: &Node) -> Option<Part> {
        match peel_capture(node) {
            Node::One(character) if character.is_ascii() => {
                Some(Part::Literal(vec![*character as u8]))
            }
            Node::Multi(literal) if !literal.is_empty() && literal.is_ascii() => {
                Some(Part::Literal(literal.as_bytes().to_vec()))
            }
            Node::Set(class) => Some(Part::Run(AnchoredAsciiRun {
                mask: class_mask(class)?,
                min: 1,
                max: 1,
                kind: LoopKind::Greedy,
            })),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max,
                kind,
            } if *min > 0 => Some(Part::Run(AnchoredAsciiRun {
                mask: class_mask(class)?,
                min: *min,
                max: *max,
                kind: *kind,
            })),
            _ => None,
        }
    }

    let Node::Concatenate(children) = peel_root(root) else {
        return None;
    };
    let Some(Node::Anchor(AnchorKind::Beginning)) = children.first().map(peel_capture) else {
        return None;
    };
    let Some(Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ))) =
        children.last().map(peel_capture)
    else {
        return None;
    };
    let parts = children[1..children.len() - 1]
        .iter()
        .map(part)
        .collect::<Option<Vec<_>>>()?;

    let mut width = 0u32;
    let mut fixed = Vec::with_capacity(parts.len());
    let mut all_fixed = true;
    for part in &parts {
        match part {
            Part::Run(run) if run.min == run.max => {
                width = width.checked_add(run.min)?;
                fixed.push(AnchoredAsciiFixedPart::Run {
                    mask: run.mask,
                    width: run.min,
                });
            }
            Part::Literal(literal) => {
                width = width.checked_add(u32::try_from(literal.len()).ok()?)?;
                fixed.push(AnchoredAsciiFixedPart::Literal(literal.clone()));
            }
            Part::Run(_) => all_fixed = false,
        }
    }
    if all_fixed {
        return Some(AnchoredAsciiValidator::Fixed {
            parts: fixed,
            width,
            end: *end,
        });
    }

    let [
        Part::Run(first),
        Part::Literal(first_separator),
        Part::Run(middle),
        Part::Literal(second_separator),
        Part::Run(last),
    ] = parts.as_slice()
    else {
        return None;
    };
    if first_separator.is_empty()
        || second_separator.is_empty()
        || first.mask & (1u128 << first_separator[0]) != 0
        || last.mask & (1u128 << second_separator[second_separator.len() - 1]) != 0
        || (middle.kind == LoopKind::Atomic && middle.mask & (1u128 << second_separator[0]) != 0)
    {
        return None;
    }
    Some(AnchoredAsciiValidator::SeparatedRuns {
        first: first.clone(),
        first_separator: first_separator.clone(),
        middle: middle.clone(),
        second_separator: second_separator.clone(),
        last: last.clone(),
        end: *end,
    })
}

pub(super) fn emit_anchored_ascii_validator(
    plan: &AnchoredAsciiValidator,
    rt: &TokenStream,
    line_terminator: u8,
) -> TokenStream {
    fn ranges(mask: u128) -> Vec<(u8, u8)> {
        let mut ranges = Vec::new();
        let mut byte = 0u8;
        while byte < 0x80 {
            if mask & (1u128 << byte) != 0 {
                let start = byte;
                while byte < 0x7f && mask & (1u128 << (byte + 1)) != 0 {
                    byte += 1;
                }
                ranges.push((start, byte));
            }
            byte += 1;
        }
        ranges
    }

    fn member(mask: u128, byte: TokenStream) -> TokenStream {
        let ranges = ranges(mask);
        // Small range sets compile to compact byte comparisons. Fragmented
        // classes use a compile-time 256-byte lookup table instead of a
        // variable 128-bit shift, compiling to a single indexed byte load.
        if ranges.len() <= 3 {
            let patterns = ranges.into_iter().map(|(low, high)| {
                let singleton = low == high;
                let low = Literal::u8_suffixed(low);
                let high = Literal::u8_suffixed(high);
                if singleton {
                    quote! { #low }
                } else {
                    quote! { #low..=#high }
                }
            });
            return quote! {
                ::core::matches!(#byte, #(#patterns)|*)
            };
        }
        let mask = Literal::u128_suffixed(mask);
        quote! {
            {
                const TABLE: [u8; 256] = {
                    let mut table = [0u8; 256];
                    let mut b = 0usize;
                    while b < 128 {
                        if ((#mask >> b) & 1) != 0 {
                            table[b] = 1;
                        }
                        b += 1;
                    }
                    table
                };
                TABLE[#byte as usize] != 0
            }
        }
    }

    fn bound(count: TokenStream, run: &AnchoredAsciiRun) -> TokenStream {
        let min = Literal::usize_unsuffixed(run.min as usize);
        if run.max == INFINITE {
            quote! { #count >= #min }
        } else {
            let max = Literal::usize_unsuffixed(run.max as usize);
            quote! { #count >= #min && #count <= #max }
        }
    }

    let (validate, end) = match plan {
        AnchoredAsciiValidator::Fixed { parts, width, end } => {
            let width = Literal::usize_unsuffixed(*width as usize);
            let mut offset = 0usize;
            let checks = parts.iter().map(|part| match part {
                AnchoredAsciiFixedPart::Run { mask, width } => {
                    let start = Literal::usize_unsuffixed(offset);
                    offset += *width as usize;
                    let finish = Literal::usize_unsuffixed(offset);
                    let member = member(*mask, quote! { byte });
                    quote! {
                        let mut at = #start;
                        while at < #finish {
                            let byte = bytes[at];
                            if !(#member) {
                                return false;
                            }
                            at += 1;
                        }
                    }
                }
                AnchoredAsciiFixedPart::Literal(literal) => {
                    let start = Literal::usize_unsuffixed(offset);
                    offset += literal.len();
                    let finish = Literal::usize_unsuffixed(offset);
                    let literal = Literal::byte_string(literal);
                    quote! {
                        if &bytes[#start..#finish] != #literal {
                            return false;
                        }
                    }
                }
            });
            (
                quote! {
                    if end != #width {
                        return false;
                    }
                    #( #checks )*
                    true
                },
                *end,
            )
        }
        AnchoredAsciiValidator::SeparatedRuns {
            first,
            first_separator,
            middle,
            second_separator,
            last,
            end,
        } => {
            let first_member = member(first.mask, quote! { byte });
            let middle_member = member(middle.mask, quote! { byte });
            let last_member = member(last.mask, quote! { byte });
            let first_ranges = ranges(first.mask).into_iter().map(|(low, high)| {
                let low = Literal::u8_suffixed(low);
                let high = Literal::u8_suffixed(high);
                quote! { (#low, #high) }
            });
            let first_bound = bound(quote! { first_len }, first);
            let middle_bound = bound(quote! { middle_len }, middle);
            let last_bound = bound(quote! { last_len }, last);
            let first_separator_len = Literal::usize_unsuffixed(first_separator.len());
            let second_separator_len = Literal::usize_unsuffixed(second_separator.len());
            let check_second_separator = if second_separator.len() == 1 {
                let byte = Literal::u8_suffixed(second_separator[0]);
                quote! { bytes[middle_end] != #byte }
            } else {
                let lit = Literal::byte_string(second_separator);
                quote! { &bytes[middle_end..tail] != #lit }
            };
            let check_first_separator = if first_separator.len() == 1 {
                let byte = Literal::u8_suffixed(first_separator[0]);
                quote! { bytes[at] != #byte }
            } else {
                let lit = Literal::byte_string(first_separator);
                quote! { &bytes[at..at + #first_separator_len] != #lit }
            };
            (
                quote! {
                    static STRUCTURED_FIRST_RUN: #rt::OnceLock<#rt::RangeScanner> =
                        #rt::OnceLock::new();
                    let mut tail = end;
                    for &byte in bytes[..end].iter().rev() {
                        if !(#last_member) {
                            break;
                        }
                        tail -= 1;
                    }
                    let last_len = end - tail;
                    if !(#last_bound) || tail < #second_separator_len {
                        return false;
                    }
                    let middle_end = tail - #second_separator_len;
                    if #check_second_separator {
                        return false;
                    }

                    let at = if middle_end >= 64 {
                        STRUCTURED_FIRST_RUN
                            .get_or_init(|| {
                                #rt::RangeScanner::new(&[#(#first_ranges),*], false)
                            })
                            .find_complement(&bytes[..middle_end], 0)
                            .unwrap_or(middle_end)
                    } else {
                        let mut at = 0usize;
                        for &byte in &bytes[..middle_end] {
                            if !(#first_member) {
                                break;
                            }
                            at += 1;
                        }
                        at
                    };
                    let first_len = at;
                    if !(#first_bound)
                        || middle_end - at < #first_separator_len
                        || #check_first_separator
                    {
                        return false;
                    }
                    let middle_start = at + #first_separator_len;
                    let middle_len = middle_end - middle_start;
                    if !(#middle_bound) {
                        return false;
                    }
                    for &byte in &bytes[middle_start..middle_end] {
                        if !(#middle_member) {
                            return false;
                        }
                    }
                    true
                },
                *end,
            )
        }
    };
    let final_newline = if end == AnchorKind::EndZ {
        let line_terminator = Literal::u8_suffixed(line_terminator);
        quote! {
            if bytes.last() == ::core::option::Option::Some(&#line_terminator) {
                let end = bytes.len() - 1;
                if structured_ascii_validator_end(bytes, end) {
                    return ::core::option::Option::Some((0, end));
                }
            }
        }
    } else {
        TokenStream::new()
    };

    quote! {
        #[inline]
        fn structured_ascii_validator_end(bytes: &[u8], end: usize) -> bool {
            #validate
        }

        #[inline]
        pub fn run_span_from(
            bytes: &[u8],
            from: usize,
        ) -> ::core::option::Option<(usize, usize)> {
            if from != 0 {
                return ::core::option::Option::None;
            }
            let end = bytes.len();
            if structured_ascii_validator_end(bytes, end) {
                return ::core::option::Option::Some((0, end));
            }
            #final_newline
            ::core::option::Option::None
        }
    }
}

pub(in crate::emit) fn emit_anchored_ascii_validator_if_applicable(
    root: &Node,
    rt: &TokenStream,
    line_terminator: u8,
) -> Option<TokenStream> {
    let plan = anchored_ascii_validator(root).filter(|plan| {
        !matches!(
            plan,
            AnchoredAsciiValidator::SeparatedRuns {
                last: AnchoredAsciiRun {
                    mask,
                    kind: LoopKind::Lazy,
                    ..
                },
                end: AnchorKind::EndZ,
                ..
            } if line_terminator < 0x80 && mask & (1u128 << line_terminator) != 0
        )
    })?;
    Some(emit_anchored_ascii_validator(&plan, rt, line_terminator))
}

pub(super) fn anchored_bounded_class_count(root: &Node) -> Option<AnchoredBoundedClassCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn validator_ranges(class: &CharClass) -> Option<(Vec<(u8, u8)>, bool)> {
        if !class_ascii_membership_exact(class) {
            return None;
        }
        let mut ranges = Vec::new();
        let mut byte = 0u8;
        loop {
            if class.contains(byte as char) {
                let start = byte;
                while byte < 127 && class.contains((byte + 1) as char) {
                    byte += 1;
                }
                ranges.push((start, byte));
            }
            if byte == 127 {
                break;
            }
            byte += 1;
        }
        (!ranges.is_empty()).then(|| (ranges, !class_matches_no_non_ascii(class)))
    }

    let Node::Concatenate(children) = unwrap(root) else {
        return None;
    };
    let (first, tail, tail_min, tail_max, empty_allowed, unbounded, end) = match children.as_slice()
    {
        [
            Node::Anchor(AnchorKind::Beginning),
            Node::Set(first),
            Node::SingleLoop {
                unit: SingleUnit::Set(tail),
                min,
                max,
                ..
            },
            Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
        ] => (first.clone(), tail.clone(), *min, *max, false, false, *end),
        [
            Node::Anchor(AnchorKind::Beginning),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max,
                ..
            },
            Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
        ] if *max == INFINITE => (
            class.clone(),
            class.clone(),
            min.saturating_sub(1),
            INFINITE,
            *min == 0,
            true,
            *end,
        ),
        [
            Node::Anchor(AnchorKind::Beginning),
            Node::SingleLoop {
                unit: SingleUnit::Set(class),
                min,
                max,
                ..
            },
            Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ)),
        ] if *min >= 1 => (
            class.clone(),
            class.clone(),
            *min - 1,
            *max - 1,
            false,
            false,
            *end,
        ),
        _ => return None,
    };
    if !unbounded && tail_max > 4095 {
        return None;
    }
    let ((_, first_high), (tail_ranges, tail_high)) = if unbounded {
        (validator_ranges(&first)?, validator_ranges(&tail)?)
    } else {
        (class_run_ranges(&first)?, class_run_ranges(&tail)?)
    };
    Some(AnchoredBoundedClassCount {
        first,
        tail,
        tail_min,
        tail_max,
        empty_allowed,
        unbounded,
        end,
        tail_ranges,
        first_high,
        tail_high,
    })
}

pub(super) fn anchored_class_envelope_count(root: &Node) -> Option<AnchoredClassEnvelopeCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn literal(node: &Node) -> Option<String> {
        let (literal, false) = pure_literal(unwrap(node))? else {
            return None;
        };
        (!literal.is_empty() && literal.is_ascii()).then_some(literal)
    }

    fn validator_ranges(class: &CharClass) -> Option<(Vec<(u8, u8)>, bool)> {
        if !class_ascii_membership_exact(class) {
            return None;
        }
        let mut ranges = Vec::new();
        let mut byte = 0u8;
        loop {
            if class.contains(byte as char) {
                let start = byte;
                while byte < 127 && class.contains((byte + 1) as char) {
                    byte += 1;
                }
                ranges.push((start, byte));
            }
            if byte == 127 {
                break;
            }
            byte += 1;
        }
        (!ranges.is_empty()).then(|| (ranges, !class_matches_no_non_ascii(class)))
    }

    let Node::Concatenate(children) = unwrap(root) else {
        return None;
    };
    let Some(Node::Anchor(AnchorKind::Beginning)) = children.first() else {
        return None;
    };
    let (body, end) = match children.last() {
        Some(Node::Anchor(end @ (AnchorKind::End | AnchorKind::EndZ))) => {
            (&children[1..children.len() - 1], Some(*end))
        }
        _ => (&children[1..], None),
    };
    let [
        prefix,
        Node::Set(first),
        Node::SingleLoop {
            unit: SingleUnit::Set(tail),
            min: 0,
            max: INFINITE,
            ..
        },
        suffix,
    ] = body
    else {
        return None;
    };
    let prefix = literal(prefix)?;
    let suffix = literal(suffix)?;
    let suffix_first = suffix.as_bytes()[0] as char;
    if tail.contains(suffix_first) {
        return None;
    }
    let (_, first_high) = validator_ranges(first)?;
    let (tail_ranges, tail_high) = validator_ranges(tail)?;
    Some(AnchoredClassEnvelopeCount {
        prefix,
        first: first.clone(),
        tail: tail.clone(),
        suffix,
        end,
        tail_ranges,
        first_high,
        tail_high,
    })
}

pub(super) fn fixed_byte_run_class_count(root: &Node) -> Option<FixedByteRunClassCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    let Node::Concatenate(children) = unwrap(root) else {
        return None;
    };
    let (opener_atoms, tail) = children.split_at(children.len().checked_sub(2)?);
    let [run, final_atom] = tail else {
        return None;
    };
    let mut opener = String::new();
    for atom in opener_atoms {
        let (literal, false) = pure_literal(unwrap(atom))? else {
            return None;
        };
        opener.push_str(&literal);
    }
    let Node::SingleLoop {
        unit: SingleUnit::One(run),
        min,
        max,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = unwrap(run)
    else {
        return None;
    };
    let final_class = match unwrap(final_atom) {
        Node::Set(class)
        | Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: 1,
            max: 1,
            ..
        } => class,
        _ => return None,
    };
    if opener.len() < 2
        || !opener.is_ascii()
        || !run.is_ascii()
        || final_class.negated
        || final_class.has_ops()
        || !class_ascii_membership_exact(final_class)
        || !class_matches_no_non_ascii(final_class)
        || final_class.contains(*run)
    {
        return None;
    }
    let final_bytes = (0u8..0x80)
        .filter(|byte| final_class.contains(*byte as char))
        .collect::<Vec<_>>();
    if final_bytes.len() > 8 {
        return None;
    }
    let run = *run as u8;
    let opener = opener.into_bytes();
    let trailing_run = opener.iter().rev().take_while(|byte| **byte == run).count();
    let prefix_len = opener.len() - trailing_run;
    if trailing_run == 0
        || prefix_len == 0
        || opener[..prefix_len]
            .iter()
            .any(|byte| final_bytes.contains(byte))
    {
        return None;
    }
    Some(FixedByteRunClassCount {
        prefix: opener[..prefix_len].to_vec(),
        run,
        min: trailing_run + *min as usize,
        max: if *max == INFINITE {
            usize::MAX
        } else {
            trailing_run + *max as usize
        },
        final_mask: final_bytes
            .into_iter()
            .fold(0, |mask, byte| mask | (1u128 << byte)),
    })
}

pub(super) fn anchored_prefix_validation_count(
    root: &Node,
) -> Option<AnchoredPrefixValidationCount> {
    fn unwrap(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => unwrap(child),
            _ => node,
        }
    }

    fn unit_loop(node: &Node, min: u32, max: u32) -> Option<&SingleUnit> {
        let Node::SingleLoop {
            unit,
            min: actual_min,
            max: actual_max,
            ..
        } = unwrap(node)
        else {
            return None;
        };
        (*actual_min == min && *actual_max == max).then_some(unit)
    }

    fn byte(node: &Node) -> Option<u8> {
        let Node::One(character) = unwrap(node) else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }

    fn literals(node: &Node, out: &mut Vec<String>) -> Option<()> {
        match unwrap(node) {
            Node::One(character) if character.is_ascii() => out.push(character.to_string()),
            Node::Multi(literal) if literal.is_ascii() => out.push(literal.clone()),
            Node::Set(class) if !class.negated && !class.has_ops() => {
                for item in &class.items {
                    let ClassItem::Range(lo, hi) = item else {
                        return None;
                    };
                    if !lo.is_ascii() || !hi.is_ascii() {
                        return None;
                    }
                    for byte in (*lo as u8)..=(*hi as u8) {
                        out.push((byte as char).to_string());
                    }
                }
            }
            Node::Alternate(branches) => {
                for branch in branches {
                    literals(branch, out)?;
                    if out.len() > 16 {
                        return None;
                    }
                }
            }
            _ => return None,
        }
        Some(())
    }

    let Node::Concatenate(children) = unwrap(root) else {
        return None;
    };
    let [Node::Anchor(_), name, extra, pre_comparator, tail @ ..] = children.as_slice() else {
        return None;
    };
    if !anchored_to_start(root) {
        return None;
    }

    let Node::Concatenate(name) = unwrap(name) else {
        return None;
    };
    let [first, rest] = name.as_slice() else {
        return None;
    };
    let first = single_match_class(first)?;
    let rest = unit_loop(rest, 0, INFINITE)?;

    let Node::Loop {
        child: extra,
        min: 0,
        max: 1,
        ..
    } = unwrap(extra)
    else {
        return None;
    };
    let Node::Concatenate(extra) = unwrap(extra) else {
        return None;
    };
    let [extra_open, extra_body, extra_close] = extra.as_slice() else {
        return None;
    };
    let extra_open = byte(extra_open)?;
    let extra_body = unit_loop(extra_body, 1, INFINITE)?;
    let extra_close = byte(extra_close)?;
    if extra_open == extra_close {
        return None;
    }

    let pre_comparator = unit_loop(pre_comparator, 0, INFINITE)?;
    let (comparator, whitespace, value) = match tail {
        [comparator, whitespace, value] => (comparator, whitespace, value),
        [clause] => {
            let Node::Concatenate(clause) = unwrap(clause) else {
                return None;
            };
            let [comparator, whitespace, value, ..] = clause.as_slice() else {
                return None;
            };
            (comparator, whitespace, value)
        }
        _ => return None,
    };
    let mut comparators = Vec::new();
    literals(comparator, &mut comparators)?;
    if comparators.len() < 2
        || comparators.len() > 16
        || comparators
            .iter()
            .any(|literal| literal.is_empty() || literal.len() > 4 || !literal.is_ascii())
    {
        return None;
    }
    let unit_contains = |unit: &SingleUnit, character: char| match unit {
        SingleUnit::One(expected) => *expected == character,
        SingleUnit::Notone(excluded) => *excluded != character,
        SingleUnit::Set(class) => class.contains(character),
    };
    let class_ascii_positive = |class: &CharClass| {
        !class.negated
            && !class.has_ops()
            && class
                .items
                .iter()
                .all(|item| matches!(item, ClassItem::Range(_, hi) if hi.is_ascii()))
    };
    let ascii_positive = |unit: &SingleUnit| match unit {
        SingleUnit::One(character) => character.is_ascii(),
        SingleUnit::Set(class) => class_ascii_positive(class),
        SingleUnit::Notone(_) => false,
    };
    if !class_ascii_positive(&first)
        || !ascii_positive(rest)
        || unit_contains(rest, extra_open as char)
        || unit_contains(extra_body, extra_close as char)
        || (0u8..=127).any(|byte| {
            unit_contains(rest, byte as char) && unit_contains(pre_comparator, byte as char)
        })
        || comparators
            .iter()
            .any(|literal| unit_contains(rest, literal.as_bytes()[0] as char))
    {
        return None;
    }
    let post_comparator = unit_loop(whitespace, 0, INFINITE)?;
    let value = unit_loop(value, 1, INFINITE)?;

    Some(AnchoredPrefixValidationCount {
        first,
        rest: rest.clone(),
        extra_open,
        extra_body: extra_body.clone(),
        extra_close,
        pre_comparator: pre_comparator.clone(),
        comparators,
        post_comparator: post_comparator.clone(),
        value: value.clone(),
    })
}

pub(super) fn anchored_identifier_assignment_count(
    root: &Node,
) -> Option<AnchoredIdentifierAssignmentCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }
    fn class_loop(node: &Node, min: u32) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: INFINITE,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min).then(|| class.clone())
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        identifier,
        whitespace,
        suffix,
    ] = parts.as_slice()
    else {
        return None;
    };
    let Node::Concatenate(identifier) = peel(identifier) else {
        return None;
    };
    let [first, rest] = identifier.as_slice() else {
        return None;
    };
    let first = single_match_class(first)?;
    let rest = class_loop(rest, 0)?;
    let whitespace = class_loop(whitespace, 0)?;
    let (suffix, false) = pure_literal(peel(suffix))? else {
        return None;
    };
    let whitespace_builtin = matches!(
        whitespace.items.as_slice(),
        [ClassItem::Builtin(
            Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
        )]
    );
    if suffix.is_empty()
        || !suffix.is_ascii()
        || !whitespace_builtin
        || suffix
            .chars()
            .next()
            .is_some_and(|character| rest.contains(character) || whitespace.contains(character))
    {
        return None;
    }
    Some(AnchoredIdentifierAssignmentCount {
        first,
        rest,
        whitespace,
        suffix,
    })
}

pub(super) fn anchored_numeric_product_count(root: &Node) -> Option<AnchoredNumericProductCount> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }
    fn class_loop(node: &Node, min: u32, max: u32) -> Option<CharClass> {
        let Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: actual_min,
            max: actual_max,
            ..
        } = peel(node)
        else {
            return None;
        };
        (*actual_min == min && *actual_max == max).then(|| class.clone())
    }
    fn optional_byte(node: &Node) -> Option<u8> {
        let Node::SingleLoop {
            unit: SingleUnit::One(character),
            min: 0,
            max: 1,
            ..
        } = peel(node)
        else {
            return None;
        };
        character.is_ascii().then_some(*character as u8)
    }

    let Node::Concatenate(parts) = peel(root) else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        first_digits,
        first_separator,
        first_fraction,
        spacing,
        product,
        Node::Anchor(end_anchor @ (AnchorKind::End | AnchorKind::EndZ)),
    ] = parts.as_slice()
    else {
        return None;
    };
    let digit = class_loop(first_digits, 1, INFINITE)?;
    if class_loop(first_fraction, 0, INFINITE)? != digit {
        return None;
    }
    let decimal = class_loop(first_separator, 0, 1)?;
    if decimal.negated || decimal.has_ops() {
        return None;
    }
    let decimal_separators = (0u8..=127)
        .filter(|byte| decimal.contains(*byte as char))
        .collect::<Vec<_>>();
    if decimal_separators.is_empty() || decimal_separators.len() > 4 {
        return None;
    }
    let spacing = optional_byte(spacing)?;
    let Node::Loop {
        child: product,
        min: 0,
        max: 1,
        ..
    } = peel(product)
    else {
        return None;
    };
    let Node::Concatenate(product) = peel(product) else {
        return None;
    };
    let [
        marker,
        product_spacing,
        product_digits,
        product_separator,
        product_fraction,
    ] = product.as_slice()
    else {
        return None;
    };
    let (marker, false) = pure_literal(peel(marker))? else {
        return None;
    };
    let [product] = marker.as_bytes() else {
        return None;
    };
    if optional_byte(product_spacing)? != spacing
        || class_loop(product_digits, 0, INFINITE)? != digit
        || class_loop(product_separator, 0, 1)? != decimal
        || class_loop(product_fraction, 0, INFINITE)? != digit
        || digit.contains(spacing as char)
        || digit.contains(*product as char)
        || decimal.contains(spacing as char)
        || decimal.contains(*product as char)
    {
        return None;
    }
    Some(AnchoredNumericProductCount {
        digit,
        decimal_separators,
        spacing,
        product: *product,
        end_anchor: *end_anchor,
    })
}
