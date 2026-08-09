//! Count plan definitions and direct anchored-start lowerers.

use super::*;

pub(in crate::emit) struct BoundaryFixedClassCount {
    pub(in crate::emit) start: crate::ast::BoundaryKind,
    pub(in crate::emit) end: crate::ast::BoundaryKind,
    pub(super) branches: Vec<BoundaryFixedClassBranch>,
    pub(in crate::emit) width: usize,
}

pub(in crate::emit) struct BoundaryClassSuffixCount {
    pub(in crate::emit) start: crate::ast::BoundaryKind,
    pub(in crate::emit) end: crate::ast::BoundaryKind,
    pub(in crate::emit) class: CharClass,
    pub(in crate::emit) ascii_mask: Option<u128>,
    pub(in crate::emit) min: u32,
    pub(in crate::emit) max: u32,
    pub(in crate::emit) suffix: String,
}

pub(in crate::emit) struct BoundaryWordSuffixCount {
    pub(in crate::emit) unicode_word: bool,
    pub(in crate::emit) first_mask: u128,
    pub(in crate::emit) min: u32,
    pub(in crate::emit) suffix: String,
}

pub(in crate::emit) struct RepeatedDelimitedCoreCount {
    pub(in crate::emit) segments: usize,
    pub(in crate::emit) sep: u8,
    pub(in crate::emit) prefix: CharClass,
    pub(in crate::emit) prefix_mask: u128,
    pub(in crate::emit) prefix_ascii_only: bool,
    pub(in crate::emit) core: CharClass,
    pub(in crate::emit) core_mask: u128,
    pub(in crate::emit) core_ascii_only: bool,
    pub(in crate::emit) core_min: u32,
    pub(in crate::emit) gap: CharClass,
    pub(in crate::emit) gap_mask: u128,
    pub(in crate::emit) gap_ascii_only: bool,
}

pub(super) struct BoundaryPrefixedClassTailCount {
    pub(super) start: crate::ast::BoundaryKind,
    pub(super) end: crate::ast::BoundaryKind,
    pub(super) prefix: Vec<u8>,
    pub(super) candidate: u8,
    pub(super) candidate_offset: usize,
    pub(super) class: CharClass,
    pub(super) class_mask: u128,
    pub(super) min: u32,
}

pub(super) struct ReverseNumericPiece {
    pub(super) unit: SingleUnit,
    pub(super) min: u32,
    pub(super) max: u32,
}

pub(super) enum ReverseNumericPrefix {
    Any,
    BeginningOrUnit(SingleUnit),
}

pub(super) struct ReverseNumericFieldCount {
    pub(super) anchor: AnchorKind,
    pub(super) pieces: Vec<ReverseNumericPiece>,
    pub(super) prefix: ReverseNumericPrefix,
}

pub(super) struct SuffixDecimalFieldCount {
    pub(super) boundary: crate::ast::BoundaryKind,
    pub(super) digits: SingleUnit,
    pub(super) decimal_separator: u8,
    pub(super) gap: Option<SingleUnit>,
    pub(super) marker: u8,
    pub(super) tail: Option<(SingleUnit, AnchorKind)>,
}

pub(super) enum ReverseEndFinitePiece {
    Literal(String),
    ExactRun(SingleUnit, u32),
}

pub(super) struct ReverseEndFiniteCount {
    pub(super) anchor: AnchorKind,
    pub(super) branches: Vec<Vec<ReverseEndFinitePiece>>,
    pub(super) case_insensitive: bool,
}

pub(super) struct IndependentEndLiteralBranch {
    pub(super) literal: String,
    pub(super) start_anchored: bool,
    pub(super) end_anchor: AnchorKind,
}

pub(super) struct IndependentEndLiteralCount {
    pub(super) branches: Vec<IndependentEndLiteralBranch>,
    pub(super) case_insensitive: bool,
}

pub(super) enum ReverseFieldPiece {
    Literal(String),
    Unit(SingleUnit),
    Run { unit: SingleUnit, min: u32 },
}

pub(super) enum ReverseEndWordCount {
    SegmentedSuffix {
        openers: Vec<u8>,
        marker: u8,
        separator: u8,
        digits: SingleUnit,
        release: SingleUnit,
        release_delimiter: u8,
    },
    OptionalSeparatorPair {
        signs: Vec<u8>,
        digits: SingleUnit,
        separator: u8,
    },
    FieldChains(Vec<(Vec<ReverseFieldPiece>, usize)>),
    RepeatedTail {
        delimiters: Vec<u8>,
        tail: SingleUnit,
    },
    NumericSuffix {
        leading: SingleUnit,
        literals: Vec<String>,
        separator: SingleUnit,
        digits: SingleUnit,
        marker: u8,
    },
    Keywords {
        anchor: AnchorKind,
        boundary: crate::ast::BoundaryKind,
        literals: Vec<String>,
        whitespace: SingleUnit,
    },
    FixedWord {
        anchor: AnchorKind,
        prefix: Vec<SingleUnit>,
        prefix_first_bytes: Vec<u8>,
        whitespace: SingleUnit,
        word: SingleUnit,
    },
}

pub(in crate::emit) struct BoundaryDigitMarkerSuffixCount {
    pub(in crate::emit) start: crate::ast::BoundaryKind,
    pub(in crate::emit) end: crate::ast::BoundaryKind,
    pub(in crate::emit) digits: SingleUnit,
    pub(in crate::emit) marker: SingleUnit,
    pub(in crate::emit) whitespace: SingleUnit,
    pub(in crate::emit) suffixes: Vec<Vec<SingleUnit>>,
    pub(in crate::emit) first_bytes: Vec<u8>,
}

pub(super) struct ReverseAlternativeRunBranch {
    pub(super) unit: SingleUnit,
    pub(super) min: u32,
    pub(super) max: u32,
}

pub(super) struct ReverseAlternativeRunCount {
    pub(super) anchor: AnchorKind,
    pub(super) prefix: SingleUnit,
    pub(super) trailing: SingleUnit,
    pub(super) branches: Vec<ReverseAlternativeRunBranch>,
}

pub(super) enum ReverseEndClassFieldCount {
    Bounded {
        anchor: AnchorKind,
        delimiter: SingleUnit,
        whitespace: SingleUnit,
        field: SingleUnit,
        width: u32,
    },
    Adjacent {
        anchor: AnchorKind,
        prefix: SingleUnit,
        prefix_min: u32,
        suffix: SingleUnit,
        suffix_min: u32,
    },
    PrefixTail {
        anchor: AnchorKind,
        prefix: SingleUnit,
        tail: SingleUnit,
        tail_min: u32,
    },
}

pub(in crate::emit) struct ReverseIdentifierParamCount {
    pub(in crate::emit) anchor: AnchorKind,
    pub(in crate::emit) identifier_first: SingleUnit,
    pub(in crate::emit) identifier_rest: SingleUnit,
    pub(in crate::emit) separator: SingleUnit,
    pub(in crate::emit) parameter_first: SingleUnit,
    pub(in crate::emit) parameter_rest: SingleUnit,
}

pub(super) enum EdgePairBranch {
    Start(SingleUnit),
    End {
        unit: SingleUnit,
        anchor: AnchorKind,
    },
    Pair {
        first: SingleUnit,
        second: SingleUnit,
    },
}

pub(super) struct EdgePairAlternationCount {
    pub(super) branches: Vec<EdgePairBranch>,
    pub(super) candidate_ranges: Vec<(u8, u8)>,
    pub(super) include_high: bool,
    pub(super) high_leads: Option<Vec<u8>>,
}

pub(super) enum AnchoredPrefixSuffix {
    Fixed(Vec<AnchoredPrefixPiece>),
    End(AnchorKind),
}

pub(super) enum AnchoredPrefixPiece {
    Literal(String),
    Run {
        unit: SingleUnit,
        min: u32,
        max: u32,
    },
}

pub(super) struct SharedAnchoredPrefixCount {
    pub(super) run: SingleUnit,
    pub(super) run_min: u32,
    pub(super) delimiter: String,
    pub(super) suffixes: Vec<AnchoredPrefixSuffix>,
    pub(super) empty_anchor: AnchorKind,
}

pub(super) struct PrefixAnyEndCount {
    pub(super) first: String,
    pub(super) prefix: Vec<PrefixAnyPiece>,
    pub(super) tail: SingleUnit,
    pub(super) anchor: AnchorKind,
}

pub(super) struct GreedyAnyLiteralCount {
    pub(super) literal: String,
    pub(super) terminator: Option<u8>,
}

pub(super) struct GreedyAnyLiteralChainCount {
    pub(super) literals: Vec<String>,
    pub(super) nonempty_gaps: Vec<bool>,
    pub(super) terminator: Option<u8>,
    pub(super) nonempty_tail: bool,
    pub(super) prefix_unit: Option<SingleUnit>,
}

pub(super) struct NullableGreedySuffixCount {
    pub(super) suffix: u8,
    pub(super) terminator: Option<u8>,
}

pub(super) struct GuardedNullableGreedySuffixCount {
    pub(super) segment: UnitFallbackSuffixSegment,
    pub(super) start_boundary: BoundaryKind,
}

pub(super) struct UnicodeNullableGreedySuffixCount {
    pub(super) suffix: u8,
    pub(super) terminator: char,
}

pub(super) enum UnitFallbackSuffixSegment {
    Ascii(NullableGreedySuffixCount),
    Unicode(UnicodeNullableGreedySuffixCount),
}

pub(super) enum UnitGreedySuffixSegment {
    Delimited(UnitFallbackSuffixSegment),
    Class {
        unit: SingleUnit,
        suffix: u8,
        min: u32,
    },
}

pub(super) struct UnitFallbackGreedySuffixCount {
    pub(super) segment: UnitGreedySuffixSegment,
    pub(super) start_boundary: Option<BoundaryKind>,
    pub(super) fallback: SingleUnit,
    pub(super) optional: bool,
}

pub(super) struct ClassNullableGreedySuffixCount {
    pub(super) unit: SingleUnit,
    pub(super) suffix: u8,
    pub(super) min: u32,
    pub(super) start_boundary: Option<BoundaryKind>,
}

pub(super) struct GreedyNegatedRangeAlternationCount {
    pub(super) lo: u8,
    pub(super) hi: u8,
}

pub(super) struct BoundedAsciiLetterContextCount {
    pub(super) literal: String,
    pub(super) gap_max: u32,
    pub(super) letters: u32,
}

pub(super) struct EndClassLiteralCount {
    pub(super) unit: SingleUnit,
    pub(super) literal: String,
}

pub(super) enum PrefixAnyPiece {
    Literal(String),
    Unit(SingleUnit),
    Run {
        unit: SingleUnit,
        min: u32,
        max: u32,
    },
}

pub(super) enum HeterogeneousLiteralBranch {
    Exact(String),
    End {
        literal: String,
        anchor: AnchorKind,
    },
    AnchoredTail {
        prefix: String,
        tail: SingleUnit,
        suffix: String,
        anchor: AnchorKind,
    },
    RepeatedFinal {
        prefix: String,
        repeated: char,
    },
}

pub(super) struct HeterogeneousLiteralAlternationCount {
    pub(super) branches: Vec<HeterogeneousLiteralBranch>,
}

pub(super) struct PrefixSuffixClassBranch {
    pub(super) prefix: String,
    pub(super) suffixes: Vec<String>,
    pub(super) final_unit: SingleUnit,
}

pub(super) struct PrefixSuffixClassAlternationCount {
    pub(super) branches: Vec<PrefixSuffixClassBranch>,
    pub(super) candidate_offset: usize,
    pub(super) candidate_bytes: Vec<u8>,
}

pub(super) struct MixedOpenerAtomCount {
    pub(super) ascii: Vec<u8>,
    pub(super) unicode: Vec<String>,
    pub(super) unicode_leads: Vec<u8>,
    pub(super) follower: SingleUnit,
}

pub(super) struct EscapedDelimitedClassCount {
    pub(super) delimiter: u8,
    pub(super) escape: u8,
    pub(super) bracket_open: u8,
    pub(super) bracket_close: u8,
    pub(super) outer_forbidden: Vec<u8>,
    pub(super) inner_forbidden: Vec<u8>,
    pub(super) escaped_forbidden: u8,
    pub(super) tail_mask: u128,
}

pub(super) enum CompactLiteralBranch {
    Exact(String),
    Boundary {
        literal: String,
        boundary: crate::ast::BoundaryKind,
    },
    ClassTail {
        literal: String,
        class: SingleUnit,
        min: u32,
    },
}

pub(in crate::emit) struct CompactLiteralAlternationCount {
    pub(in crate::emit) leading_boundary: crate::ast::BoundaryKind,
    pub(super) branches: Vec<CompactLiteralBranch>,
    pub(in crate::emit) first_byte_prefilter: Option<Vec<u8>>,
}

#[derive(Clone)]
pub(super) struct LiteralCaptureOffset {
    pub(super) index: u32,
    pub(super) start: usize,
    pub(super) end: usize,
}

pub(super) struct CapturedCompactBranch {
    pub(super) branch: CompactLiteralBranch,
    pub(super) captures: Vec<LiteralCaptureOffset>,
    pub(super) whole_captures: Vec<u32>,
}

pub(super) struct CapturedCompactLiteralSet {
    pub(super) leading_boundary: crate::ast::BoundaryKind,
    pub(super) branches: Vec<CapturedCompactBranch>,
    pub(super) prefix_guard: Option<Vec<String>>,
    pub(super) case_insensitive: bool,
}

pub(super) enum NumericTokenBranch {
    Prefixed {
        marker: SingleUnit,
        body: SingleUnit,
    },
    Repeated {
        separator: SingleUnit,
    },
    Exponent {
        marker: SingleUnit,
        sign: SingleUnit,
    },
}

pub(super) struct NumericTokenAlternation {
    pub(super) digit: SingleUnit,
    pub(super) point: SingleUnit,
    pub(super) branches: Vec<NumericTokenBranch>,
    pub(super) candidate_ranges: Vec<(u8, u8)>,
}

#[derive(Clone)]
pub(super) enum PathAtom {
    Unit(SingleUnit),
    Repeat {
        unit: SingleUnit,
        min: u32,
        max: u32,
    },
    Alternatives(Vec<Vec<SingleUnit>>),
    EndAnchor(AnchorKind),
}

pub(super) struct PathOpenerBranch {
    pub(super) candidates: Vec<u8>,
    pub(super) candidate_offset: usize,
    pub(super) guard: Option<(usize, u8)>,
    pub(super) atoms: Vec<PathAtom>,
}

pub(super) struct PathOpenerCount {
    pub(super) candidates: Vec<u8>,
    pub(super) branches: Vec<PathOpenerBranch>,
    /// `(offset, byte)` probes over a literal prefix every branch shares,
    /// the first at the shared candidate offset.
    pub(super) probes: Option<Vec<(usize, u8)>>,
}

pub(super) struct EdgePathLiteralCount {
    pub(super) leading: u8,
    pub(super) optional: u8,
    pub(super) first: String,
    pub(super) middle: Vec<u8>,
    pub(super) second: String,
    pub(super) trailing: Vec<u8>,
    pub(super) end_anchor: AnchorKind,
}

pub(super) struct CandidatePathFieldCount {
    pub(super) opener: u8,
    pub(super) prefix_excluded: Vec<u8>,
    pub(super) middle: String,
    pub(super) field_excluded: Vec<u8>,
    pub(super) suffix: String,
}

pub(super) enum MaximalClassRunCount {
    Pure {
        class: CharClass,
        min: u32,
    },
    Wrapped {
        class: CharClass,
        min: u32,
        padding: SingleUnit,
        padding_max: u32,
        left: SingleUnit,
        right_anchor: AnchorKind,
        right: SingleUnit,
    },
    /// `(?:C{M,}|b1|b2|...)` where `C` matches all characters except 1–3 ASCII
    /// separator bytes (`sep_bytes`), and `fallback_bytes` are 1–3 ASCII bytes
    /// disjoint from `sep_bytes` (so every fallback byte lies inside `C`).
    WithByteFallback {
        sep_bytes: Vec<u8>,
        min: u32,
        fallback_bytes: Vec<u8>,
    },
}

pub(super) struct ClassRunSuffixCount {
    pub(super) class: CharClass,
    pub(super) min: u32,
    pub(super) suffixes: Vec<String>,
    pub(super) grouped: bool,
}

pub(super) struct CapitalizedTokenSequenceCount {
    pub(super) min: u32,
    pub(super) max: u32,
    pub(super) unicode_whitespace: Option<CharClass>,
}

pub(super) struct KeywordTokenTailCount {
    pub(super) keyword: String,
    pub(super) whitespace: SingleUnit,
    pub(super) whitespace_min: u32,
    pub(super) token: SingleUnit,
    pub(super) token_min: u32,
}

pub(super) struct FixedCommandRecordCount {
    pub(super) command: String,
    pub(super) token_prefix: String,
    pub(super) whitespace: SingleUnit,
    pub(super) whitespace_bounds: [(u32, u32); 5],
    pub(super) quote: u8,
    pub(super) group_open: u8,
    pub(super) group_separator: u8,
    pub(super) group_close: u8,
    pub(super) optional_open: u8,
    pub(super) optional_close: u8,
    pub(super) dot: SingleUnit,
    pub(super) anchor: AnchorKind,
}

pub(super) struct FixedMarkerRecordCount {
    pub(super) opener: u8,
    pub(super) marker: String,
    pub(super) whitespace: SingleUnit,
    pub(super) type_mask: u128,
    pub(super) field_separator: u8,
    pub(super) optional_open: u8,
    pub(super) optional_mask: u128,
    pub(super) optional_close: u8,
    pub(super) identifier_first_mask: u128,
    pub(super) identifier_rest_mask: u128,
    pub(super) message_separator: u8,
    pub(super) tail: SingleUnit,
    pub(super) anchor: AnchorKind,
}

pub(super) struct LineRecordCount {
    pub(super) line_terminator: u8,
    pub(super) identifier_first_mask: u128,
    pub(super) identifier_rest_mask: u128,
    pub(super) colon: u8,
    pub(super) whitespace: SingleUnit,
    pub(super) keywords: Vec<String>,
    pub(super) marker: String,
    pub(super) comparator: u8,
    pub(super) value: SingleUnit,
    pub(super) suffix: String,
}

pub(super) enum DeterministicIdentifierFieldCount {
    Line {
        prefix: String,
        keyword: String,
        suffix: String,
        whitespace: SingleUnit,
        word: SingleUnit,
    },
    Parenthesized {
        marker: String,
        whitespace: SingleUnit,
        word: SingleUnit,
        open: u8,
        close: u8,
    },
}

pub(super) struct WhitespaceDelimitedSuffixCount {
    pub(super) whitespace: SingleUnit,
    pub(super) delimiter: u8,
    pub(super) body_excluded: u8,
    pub(super) suffix: String,
    pub(super) suffix_anchor: u8,
    pub(super) suffix_anchor_offset: usize,
}

pub(super) struct PrefixedClassTailBranch {
    pub(super) prefix: Vec<u8>,
    pub(super) class_mask: u128,
    pub(super) min: u32,
    pub(super) max: u32,
    pub(super) terminator: Vec<u8>,
}

pub(super) struct PrefixedClassTailCount {
    pub(super) branches: Vec<PrefixedClassTailBranch>,
    pub(super) first_bytes: Vec<u8>,
}

pub(super) enum FixedPrefixTailStop {
    Whitespace(Builtin),
    Excluded(u8),
}

pub(super) struct FixedPrefixTailCount {
    pub(super) prefix: String,
    pub(super) optional: Option<u8>,
    pub(super) suffix: String,
    pub(super) stop: FixedPrefixTailStop,
}

pub(in crate::emit) struct FixedRouteCount {
    pub(in crate::emit) prefix: String,
    pub(in crate::emit) expanded: Option<Vec<String>>,
    pub(in crate::emit) optional: Option<u8>,
    pub(super) optional_dot_tail: Option<FixedRouteOptionalDotTail>,
    pub(in crate::emit) field: Option<CharClass>,
    pub(super) endings: Vec<FixedRouteEnding>,
}

pub(super) struct FixedRouteOptionalDotTail {
    pub(super) opener: u8,
    pub(super) excluded: Option<u8>,
}

pub(super) enum FixedRouteEnding {
    Literal(String),
    End,
    EndZ,
}

pub(super) struct FixedPrefixTwoFieldCount {
    pub(super) opener: String,
    pub(super) middle: String,
    pub(super) suffix: String,
    pub(super) class: CharClass,
}

pub(super) enum FixedFieldPiecePlan {
    Literal(Vec<u8>),
    Run {
        unit: SingleUnit,
        ascii_mask: u128,
        ascii_only: bool,
        min: u32,
        max: u32,
    },
}

pub(super) struct FixedFieldBranchPlan {
    pub(super) pieces: Vec<FixedFieldPiecePlan>,
    pub(super) anchor_piece: usize,
}

/// Every byte that can end the pieces in front of some branch's anchor, as an
/// ASCII mask plus whether a non-ASCII byte can, or `None` when one of those
/// spans can be empty. It mirrors the runtime `edge_bytes`.
pub(super) fn fixed_field_before_anchor_edge(
    branches: &[FixedFieldBranchPlan],
) -> Option<(u128, bool)> {
    branches
        .iter()
        .try_fold((0u128, false), |(ascii, non_ascii), branch| {
            let mut ascii = ascii;
            let mut non_ascii = non_ascii;
            for piece in branch.pieces[..branch.anchor_piece].iter().rev() {
                match piece {
                    FixedFieldPiecePlan::Literal(literal) => {
                        if let Some(&byte) = literal.last() {
                            if byte.is_ascii() {
                                ascii |= 1 << byte;
                            } else {
                                non_ascii = true;
                            }
                            return Some((ascii, non_ascii));
                        }
                    }
                    FixedFieldPiecePlan::Run {
                        ascii_mask,
                        ascii_only,
                        min,
                        max,
                        ..
                    } => {
                        if *max > 0 {
                            ascii |= ascii_mask;
                            non_ascii |= !ascii_only;
                        }
                        if *min > 0 {
                            return Some((ascii, non_ascii));
                        }
                    }
                }
            }
            None
        })
}

/// The bytes that directly follow `byte` in every branch, as an ASCII mask
/// plus whether a non-ASCII byte can, or `None` when some branch holds no
/// literal copy of `byte` with a known successor, or when the pair cannot
/// reject more than `byte` alone.
pub(super) fn fixed_field_byte_successors(
    branches: &[FixedFieldBranchPlan],
    byte: u8,
) -> Option<(u128, bool)> {
    let single = |next: u8| {
        if next.is_ascii() {
            (1u128 << next, false)
        } else {
            (0, true)
        }
    };
    let (ascii, high) = branches
        .iter()
        .try_fold((0u128, false), |(ascii, high), branch| {
            let (index, literal, at) =
                branch
                    .pieces
                    .iter()
                    .enumerate()
                    .find_map(|(index, piece)| {
                        let FixedFieldPiecePlan::Literal(literal) = piece else {
                            return None;
                        };
                        let at = literal.iter().position(|&seen| seen == byte)?;
                        Some((index, literal, at))
                    })?;
            let (next_ascii, next_high) = match literal.get(at + 1) {
                Some(&next) => single(next),
                None => match branch.pieces.get(index + 1)? {
                    FixedFieldPiecePlan::Literal(next) => single(*next.first()?),
                    FixedFieldPiecePlan::Run {
                        ascii_mask,
                        ascii_only,
                        min,
                        ..
                    } if *min > 0 => (*ascii_mask, !ascii_only),
                    FixedFieldPiecePlan::Run { .. } => return None,
                },
            };
            Some((ascii | next_ascii, high | next_high))
        })?;
    (ascii != 0 && ascii != u128::MAX).then_some((ascii, high))
}

pub(super) enum AnchoredFieldValidatorCount {
    IdentifierList {
        first: CharClass,
        rest: CharClass,
        whitespace: CharClass,
        separator: u8,
        keyword: String,
        end_anchor: AnchorKind,
    },
    OptionalAssignment {
        whitespace: CharClass,
        optional_prefix: String,
        optional_marker: String,
        quotes: Vec<u8>,
        first: CharClass,
        rest: CharClass,
        separators: Vec<String>,
        end_anchor: AnchorKind,
    },
    WhitespaceRecord {
        whitespace: CharClass,
        fields: Vec<AnchoredWhitespaceFieldPlan>,
        greedy_prefix: bool,
        trailing_whitespace: bool,
        end_anchor: AnchorKind,
    },
}

pub(super) struct AnchoredSegmentedPathCount {
    pub(super) leading_separator: Option<u8>,
    pub(super) segment_separator: u8,
    pub(super) segment_class: CharClass,
    pub(super) terminals: Vec<String>,
    pub(super) end: AnchorKind,
}

pub(super) struct AnchoredGreedyPathCount {
    pub(super) opener: Vec<i16>,
    pub(super) opener_probe: String,
    pub(super) middle: String,
    pub(super) optional_byte: Option<u8>,
    pub(super) optional_tail_marker: Option<u8>,
    pub(super) trailing_any: bool,
    pub(super) end: AnchorKind,
}

pub(super) struct AnchoredRunTailCount {
    pub(super) leading: CharClass,
    pub(super) leading_ranges: Vec<(u8, u8)>,
    pub(super) min: u32,
    pub(super) prefix: Option<char>,
    pub(super) terminal: CharClass,
}

pub(super) struct AnchoredCount {
    pub(super) max_haystack_bytes: Option<usize>,
}

pub(super) enum AnchoredAlternativeCount {
    Literals {
        prefixes: Vec<String>,
        suffixes: Vec<String>,
    },
    Delimiters {
        prefix: u8,
        suffix: u8,
    },
}

/// Inserts `guard` at the top of the `count(bytes)` function in `tokens`.
pub(super) fn open_count_with(tokens: TokenStream, guard: &TokenStream) -> TokenStream {
    let mut out = Vec::new();
    let mut state = 0u8;
    let mut opened = false;
    for tree in tokens {
        if !opened {
            match (state, &tree) {
                (_, TokenTree::Ident(ident)) if ident == "fn" => state = 1,
                (1, TokenTree::Ident(ident)) if ident == "count" => state = 2,
                (2, TokenTree::Group(params)) if params.delimiter() == Delimiter::Parenthesis => {
                    let first = params.stream().into_iter().next();
                    state = if matches!(&first, Some(TokenTree::Ident(ident)) if ident == "bytes") {
                        3
                    } else {
                        0
                    };
                }
                (3, TokenTree::Group(body)) if body.delimiter() == Delimiter::Brace => {
                    let mut stream = guard.clone();
                    stream.extend(body.stream());
                    let mut opened_body = Group::new(Delimiter::Brace, stream);
                    opened_body.set_span(body.span());
                    out.push(TokenTree::Group(opened_body));
                    opened = true;
                    continue;
                }
                (3, _) => {}
                _ => state = 0,
            }
        }
        out.push(tree);
    }
    out.into_iter().collect()
}

pub(super) fn lower_direct_anchored_start(
    plan: DirectAnchoredStartCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let decimal_terminal_guard = matches!(
        &plan,
        DirectAnchoredStartCount::IdentifierList { .. }
            | DirectAnchoredStartCount::PathFields { .. }
            | DirectAnchoredStartCount::HeadedSegments { .. }
            | DirectAnchoredStartCount::DecimalFields { .. }
            | DirectAnchoredStartCount::SeparatedFields { .. }
            | DirectAnchoredStartCount::DottedAssignment { .. }
            | DirectAnchoredStartCount::DecimalUnit { .. }
    )
    .then(|| end_count_terminal_guard(cx));
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    match plan {
        DirectAnchoredStartCount::PrefixGapMarker {
            prefixes,
            excluded,
            marker,
        } => {
            let marker = Literal::byte_string(marker.as_bytes());
            let excluded = Literal::u8_unsuffixed(excluded);
            let prefixes = prefixes.iter().map(|prefix| {
                let prefix = Literal::byte_string(prefix.as_bytes());
                quote! {
                    if bytes.starts_with(#prefix) {
                        let at = #prefix.len();
                        if bytes[at..].starts_with(#marker) {
                            return true;
                        }
                        let end = #rt::scan_to(bytes, at, &[#excluded]);
                        if MARKER.get_or_init(|| #rt::Substring::new(#marker))
                            .find(&bytes[..end], at).is_some()
                        {
                            return true;
                        }
                    }
                }
            });
            let first_guard = cx.anchored_prefix_count_guard;
            quote! {
                #[inline(never)]
                fn anchored_prefix_gap_marker_match(bytes: &[u8]) -> bool {
                    static MARKER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                    #(#prefixes)*
                    false
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #first_guard
                    usize::from(anchored_prefix_gap_marker_match(bytes))
                }
            }
        }
        DirectAnchoredStartCount::IdentifierList {
            head,
            tail,
            whitespace,
            open,
            close,
            separator,
        } => {
            let ascii_test = |class: &CharClass| {
                let tests = ascii_member_ranges(|byte| byte < 128 && class.contains(byte as char))
                    .into_iter()
                    .map(|(first, last)| {
                        let first = Literal::u8_unsuffixed(first);
                        let last = Literal::u8_unsuffixed(last);
                        quote! { (byte >= #first && byte <= #last) }
                    });
                quote! { false #(|| #tests)* }
            };
            let head_test = ascii_test(&head);
            let scan = |name: &str, class: &CharClass, vector: bool| {
                let name = format_ident!("{name}");
                let ascii = ascii_test(class);
                let test = em.class_test(class, &quote! { ch });
                let prescan = vector.then(|| {
                    let ranges =
                        ascii_member_ranges(|byte| byte < 128 && class.contains(byte as char))
                            .into_iter()
                            .map(|(first, last)| {
                                let first = Literal::u8_unsuffixed(first);
                                let last = Literal::u8_unsuffixed(last);
                                quote! { (#first, #last) }
                            });
                    quote! {
                        static SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        if bytes.len() - at >= 256 && bytes[at] < 128 {
                            at = SCANNER.get_or_init(|| {
                                #rt::RangeScanner::new(&[#(#ranges),*], false)
                            }).find_complement(bytes, at).unwrap_or(bytes.len());
                        }
                    }
                });
                quote! {
                    #[inline]
                    fn #name(bytes: &[u8], mut at: usize) -> usize {
                        #prescan
                        while at < bytes.len() {
                            let byte = bytes[at];
                            if byte < 128 {
                                if !(#ascii) {
                                    break;
                                }
                                at += 1;
                            } else {
                                let (ch, width) = #rt::decode_char(bytes, at);
                                if !(#test) {
                                    break;
                                }
                                at += width;
                            }
                        }
                        at
                    }
                }
            };
            let tail_scan = scan("identifier_list_tail", &tail, false);
            let whitespace_scan = scan("identifier_list_whitespace", &whitespace, false);
            let vector_tail_scan = scan("identifier_list_vector_tail", &tail, true);
            let vector_whitespace_scan =
                scan("identifier_list_vector_whitespace", &whitespace, true);
            let open = Literal::u8_unsuffixed(open);
            let close = Literal::u8_unsuffixed(close);
            let separator = Literal::u8_unsuffixed(separator);
            let first_guard = cx.anchored_prefix_count_guard;
            let terminal_guard = decimal_terminal_guard;
            let matcher = |name: &str, tail_name: &str, whitespace_name: &str, dispatch: bool| {
                let name = format_ident!("{name}");
                let tail_name = format_ident!("{tail_name}");
                let whitespace_name = format_ident!("{whitespace_name}");
                let dispatch = dispatch.then(|| {
                    quote! {
                        if bytes.len() >= 256 && bytes[1] == bytes[2] && bytes[1] < 128 {
                            return anchored_identifier_list_vector_match(bytes);
                        }
                    }
                });
                quote! {
                #[inline(never)]
                fn #name(bytes: &[u8]) -> bool {
                    #dispatch
                    let mut at = if bytes.first() == Some(&#open) {
                        #whitespace_name(bytes, 1)
                    } else {
                        0
                    };
                    loop {
                        let Some(&byte) = bytes.get(at) else {
                            return false;
                        };
                        if !(#head_test) {
                            return false;
                        }
                        at = #tail_name(bytes, at + 1);
                        if at == bytes.len() {
                            return true;
                        }
                        at = #whitespace_name(bytes, at);
                        if bytes.get(at) == Some(&#close) {
                            return at + 1 == bytes.len();
                        }
                        if bytes.get(at) != Some(&#separator) {
                            return false;
                        }
                        at = #whitespace_name(bytes, at + 1);
                    }
                }
                }
            };
            let scalar_matcher = matcher(
                "anchored_identifier_list_match",
                "identifier_list_tail",
                "identifier_list_whitespace",
                true,
            );
            let vector_matcher = matcher(
                "anchored_identifier_list_vector_match",
                "identifier_list_vector_tail",
                "identifier_list_vector_whitespace",
                false,
            );
            quote! {
                #tail_scan
                #whitespace_scan
                #vector_tail_scan
                #vector_whitespace_scan
                #scalar_matcher
                #vector_matcher
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #first_guard
                    #terminal_guard
                    usize::from(anchored_identifier_list_match(bytes))
                }
            }
        }
        DirectAnchoredStartCount::PathFields {
            field,
            separator,
            fields,
            delimiter,
            endings,
            terminal,
        } => {
            let field_ascii: Vec<_> =
                ascii_member_ranges(|byte| byte < 128 && field.contains(byte as char))
                    .into_iter()
                    .map(|(first, last)| {
                        let first = Literal::u8_unsuffixed(first);
                        let last = Literal::u8_unsuffixed(last);
                        quote! { (byte >= #first && byte <= #last) }
                    })
                    .collect();
            let field_test = em.class_test(&field, &quote! { ch });
            let field_non_ascii = if class_matches_no_non_ascii(&field) {
                quote! { return false; }
            } else {
                quote! {
                    let (ch, width) = #rt::decode_char(bytes, at);
                    if !(#field_test) {
                        break;
                    }
                    at += width;
                }
            };
            let field_ranges =
                ascii_member_ranges(|byte| byte < 128 && field.contains(byte as char))
                    .into_iter()
                    .map(|(first, last)| {
                        let first = Literal::u8_unsuffixed(first);
                        let last = Literal::u8_unsuffixed(last);
                        quote! { (#first, #last) }
                    });
            let terminal_scan = match &terminal {
                SingleUnit::Notone(ch) if ch.is_ascii() => {
                    let ch = Literal::u8_unsuffixed(*ch as u8);
                    quote! { #rt::scan_to(bytes, at, &[#ch]) == bytes.len() }
                }
                _ => {
                    let test = em.unit_test(&terminal, &quote! { ch });
                    quote! {
                        {
                            while at < bytes.len() {
                                let (ch, width) = #rt::decode_char(bytes, at);
                                if !(#test) {
                                    return false;
                                }
                                at += width;
                            }
                            true
                        }
                    }
                }
            };
            let separator = Literal::u8_unsuffixed(separator);
            let delimiter = Literal::u8_unsuffixed(delimiter);
            let fields = Literal::usize_unsuffixed(fields);
            let endings: Vec<_> = endings
                .iter()
                .map(|ending| {
                    let ending = Literal::byte_string(ending.as_bytes());
                    quote! { (filename.len() > #ending.len() && filename.ends_with(#ending)) }
                })
                .collect();
            let first_guard = cx.anchored_prefix_count_guard;
            let terminal_guard = decimal_terminal_guard;
            quote! {
                #[inline(never)]
                fn anchored_path_field_vector_skip(bytes: &[u8], at: usize) -> usize {
                    static FIELD_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    FIELD_SCANNER
                        .get_or_init(|| #rt::RangeScanner::new(&[#(#field_ranges),*], false))
                        .find_complement(bytes, at)
                        .unwrap_or(bytes.len())
                }

                #[inline(never)]
                fn anchored_path_fields_match(bytes: &[u8]) -> bool {
                    let mut at = 0usize;
                    for _ in 0..#fields {
                        let start = at;
                        while at < bytes.len() {
                            let byte = bytes[at];
                            if byte < 128 {
                                if !(false #(|| #field_ascii)*) {
                                    break;
                                }
                                at += 1;
                                if at - start == 32 && bytes.len() - at >= 224 {
                                    if #rt::find_byte_set(bytes, at, &[#delimiter]).is_none() {
                                        return false;
                                    }
                                    at = anchored_path_field_vector_skip(bytes, at);
                                }
                            } else {
                                #field_non_ascii
                            }
                        }
                        if at == start || bytes.get(at) != Some(&#separator) {
                            return false;
                        }
                        at += 1;
                    }
                    let end = #rt::scan_to(bytes, at, &[#delimiter]);
                    if end == bytes.len() {
                        return false;
                    }
                    let filename = &bytes[at..end];
                    if !(false #(|| #endings)*) {
                        return false;
                    }
                    at = end + 1;
                    if at == bytes.len() {
                        return false;
                    }
                    #terminal_scan
                }

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #first_guard
                    #terminal_guard
                    usize::from(anchored_path_fields_match(bytes))
                }
            }
        }
        DirectAnchoredStartCount::HeadedSegments {
            first,
            tail,
            separator,
            optional_leading,
        } => {
            let ascii_test = |class: &CharClass| {
                let ranges = ascii_member_ranges(|byte| byte < 128 && class.contains(byte as char));
                let tests = ranges.into_iter().map(|(first, last)| {
                    let first = Literal::u8_unsuffixed(first);
                    let last = Literal::u8_unsuffixed(last);
                    quote! { (byte >= #first && byte <= #last) }
                });
                quote! { false #(|| #tests)* }
            };
            let first_test = ascii_test(&first);
            let tail_class = byte_class(&tail, UpperRole::Member, opts.bytes);
            let tail_test = em.class_test(&tail, &quote! { ch });
            let separator = Literal::byte_string(separator.as_bytes());
            let first_guard = cx.anchored_prefix_count_guard;
            let terminal_guard = decimal_terminal_guard;
            quote! {
                #[inline(never)]
                fn anchored_headed_segments_match(bytes: &[u8]) -> bool {
                    static TAIL: #rt::ByteClass = #rt::ByteClass::new(#tail_class);
                    let mut at = if #optional_leading && bytes.starts_with(#separator) {
                        #separator.len()
                    } else {
                        0
                    };
                    loop {
                        if at == bytes.len() {
                            return false;
                        }
                        let byte = bytes[at];
                        if !(#first_test) {
                            return false;
                        }
                        at += 1;
                        loop {
                            at = TAIL.run_end(bytes, at, bytes.len());
                            if at == bytes.len() || bytes[at] < 128 {
                                break;
                            }
                            let (ch, width) = #rt::decode_char(bytes, at);
                            if !(#tail_test) {
                                break;
                            }
                            at += width;
                        }
                        if at == bytes.len() {
                            return true;
                        }
                        if !bytes[at..].starts_with(#separator) {
                            return false;
                        }
                        at += #separator.len();
                    }
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #first_guard
                    #terminal_guard
                    usize::from(anchored_headed_segments_match(bytes))
                }
            }
        }
        DirectAnchoredStartCount::Exact { literal, end } => {
            let literal = Literal::byte_string(literal.as_bytes());
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            let matches = match end {
                AnchorKind::End => quote! { bytes == #literal },
                AnchorKind::EndZ => quote! {
                    bytes == #literal
                        || bytes.len() == #literal.len() + 1
                            && bytes.last() == Some(&#terminator)
                            && bytes[..#literal.len()] == *#literal
                },
                _ => unreachable!(),
            };
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    usize::from(#matches)
                }
            }
        }
        DirectAnchoredStartCount::Prefix { literal } => {
            let literal = Literal::byte_string(literal.as_bytes());
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    usize::from(bytes.starts_with(#literal))
                }
            }
        }
        DirectAnchoredStartCount::DelimitedTerminal {
            prefixes,
            delimiter,
            terminal,
        } => {
            let anchored_prefix_count_guard = cx.anchored_prefix_count_guard;
            let prefixes = prefixes
                .iter()
                .map(|prefix| Literal::byte_string(prefix.as_bytes()));
            let delimiter = Literal::u8_unsuffixed(delimiter);
            let terminal_test = em.unit_test(&terminal, &quote! { character });
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #anchored_prefix_count_guard
                    if bytes.last() != Some(&#delimiter) {
                        return 0;
                    }
                    for prefix in [#(#prefixes as &[u8]),*] {
                        if bytes.len() > prefix.len() + 1 && bytes.starts_with(prefix) {
                            let anchored_terminal_end = bytes.len() - 1;
                            let final_at = #rt::prev_char_boundary(bytes, anchored_terminal_end);
                            let (character, _) = #rt::decode_char(bytes, final_at);
                            if (#terminal_test)
                                && #rt::scan_to(bytes, prefix.len(), &[#delimiter])
                                    == anchored_terminal_end
                            {
                                return 1;
                            }
                        }
                    }
                    0
                }
            }
        }
        DirectAnchoredStartCount::DelimitedRecord {
            prefixes,
            delimiter,
        } => {
            let anchored_prefix_count_guard = cx.anchored_prefix_count_guard;
            let prefixes = prefixes
                .iter()
                .map(|prefix| Literal::byte_string(prefix.as_bytes()));
            let delimiter = Literal::u8_unsuffixed(delimiter);
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #anchored_prefix_count_guard
                    for prefix in [#(#prefixes as &[u8]),*] {
                        if bytes.starts_with(prefix) {
                            let anchored_record_end =
                                #rt::scan_to(bytes, prefix.len(), &[#delimiter]);
                            if anchored_record_end > prefix.len()
                                && anchored_record_end < bytes.len()
                            {
                                return 1;
                            }
                        }
                    }
                    0
                }
            }
        }
        DirectAnchoredStartCount::KeywordBoundary {
            prefix,
            keywords,
            boundary,
        } => {
            let prefix_mask = Literal::u128_suffixed((0u8..128).fold(0u128, |mask, byte| {
                mask | (u128::from(prefix.contains(byte as char)) << byte)
            }));
            let ranges = (0u8..128)
                .filter(|byte| prefix.contains(*byte as char))
                .map(|byte| {
                    let byte = Literal::u8_unsuffixed(byte);
                    quote! { (#byte, #byte) }
                });
            let prefix_test = em.class_test(&prefix, &quote! { ch });
            let first_guard = cx.anchored_prefix_count_guard;
            let boundary = boundary_test(boundary, &quote! { bytes }, &quote! { end }, rt);
            let keywords = keywords.iter().map(|keyword| {
                let keyword = Literal::byte_string(keyword.as_bytes());
                quote! {
                    if bytes[at..].starts_with(#keyword) {
                        let end = at + #keyword.len();
                        if #boundary {
                            return true;
                        }
                    }
                }
            });
            quote! {
                #[inline(never)]
                fn anchored_keyword_boundary_match(bytes: &[u8]) -> bool {
                    static PREFIX_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    let mut prefix_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                        ::core::option::Option::None;
                    let mut at = 0usize;
                    while at < bytes.len() {
                        let byte = bytes[at];
                        if byte < 128 {
                            if (#prefix_mask >> byte) & 1 == 0 {
                                break;
                            }
                            if at >= 64 && bytes.len() - at >= 256 {
                                let scanner = *prefix_scanner.get_or_insert_with(|| {
                                    PREFIX_SCANNER.get_or_init(|| {
                                        #rt::RangeScanner::new(&[#(#ranges),*], false)
                                    })
                                });
                                at = scanner.find_complement(bytes, at).unwrap_or(bytes.len());
                                if at == bytes.len() || bytes[at] < 128 {
                                    break;
                                }
                            } else {
                                let scalar_end = if at < 64 { bytes.len().min(64) } else { bytes.len() };
                                while at < scalar_end && bytes[at] < 128
                                    && (#prefix_mask >> bytes[at]) & 1 != 0
                                {
                                    at += 1;
                                }
                                continue;
                            }
                        }
                        let (ch, width) = #rt::decode_char(bytes, at);
                        if !(#prefix_test) {
                            break;
                        }
                        at += width;
                    }
                    #(#keywords)*
                    false
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #first_guard
                    usize::from(anchored_keyword_boundary_match(bytes))
                }
            }
        }
        DirectAnchoredStartCount::ClassKeywords {
            prefix,
            keywords,
            tail,
        } => {
            let min_len = Literal::usize_unsuffixed(
                keywords
                    .iter()
                    .map(String::len)
                    .min()
                    .expect("nonempty keywords")
                    + 1,
            );
            let prefix_mask = Literal::u128_suffixed((0u8..128).fold(0u128, |mask, byte| {
                mask | (u128::from(prefix.contains(char::from(byte))) << byte)
            }));
            let ranges = (0u8..128)
                .filter(|byte| prefix.contains(char::from(*byte)))
                .map(|byte| {
                    let byte = Literal::u8_unsuffixed(byte);
                    quote! { (#byte, #byte) }
                });
            let first_chars = keywords
                .iter()
                .filter_map(|keyword| keyword.chars().next())
                .map(Literal::character);
            let prefix = em.class_test(&prefix, &quote! { ch });
            let tail = em.unit_test(&tail, &quote! { ch });
            let keywords = keywords.iter().map(|keyword| {
                let keyword = Literal::byte_string(&literal_needle(false, keyword));
                quote! {
                    if bytes[anchored_keyword_at..].starts_with(#keyword) {
                        let tail_at = anchored_keyword_at + #keyword.len();
                        if tail_at < bytes.len() {
                            let (ch, _) = #rt::decode_char(bytes, tail_at);
                            if #tail {
                                return 1;
                            }
                        }
                    }
                }
            });
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < #min_len {
                        return 0;
                    }
                    let (ch, _) = #rt::decode_char(bytes, 0);
                    if !((#prefix) #(|| ch == #first_chars)*) {
                        return 0;
                    }
                    static PREFIX_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    let mut prefix_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                        ::core::option::Option::None;
                    let mut anchored_keyword_at = 0usize;
                    while anchored_keyword_at < bytes.len() {
                        let byte = bytes[anchored_keyword_at];
                        if byte < 128 {
                            if (#prefix_mask >> byte) & 1 == 0 {
                                break;
                            }
                            if bytes.len() - anchored_keyword_at >= 32 {
                                let chunk = [byte; 32];
                                let chunk_start = anchored_keyword_at;
                                while bytes.get(anchored_keyword_at..anchored_keyword_at + 32)
                                    == Some(chunk.as_slice())
                                {
                                    anchored_keyword_at += 32;
                                }
                                if anchored_keyword_at > chunk_start {
                                    continue;
                                }
                            }
                            if bytes.len() - anchored_keyword_at >= 256 {
                                let scanner = *prefix_scanner.get_or_insert_with(|| {
                                    PREFIX_SCANNER.get_or_init(|| {
                                        #rt::RangeScanner::new(&[#(#ranges),*], false)
                                    })
                                });
                                anchored_keyword_at = scanner
                                    .find_complement(bytes, anchored_keyword_at)
                                    .unwrap_or(bytes.len());
                                if anchored_keyword_at == bytes.len() || bytes[anchored_keyword_at] < 128 {
                                    break;
                                }
                            } else {
                                anchored_keyword_at += 1;
                                continue;
                            }
                        } else {
                            let (ch, width) = #rt::decode_char(bytes, anchored_keyword_at);
                            if !(#prefix) {
                                break;
                            }
                            anchored_keyword_at += width;
                        }
                    }
                    #(#keywords)*
                    0
                }
            }
        }
        DirectAnchoredStartCount::KeywordField {
            prefix,
            keywords,
            separator,
            body,
            delimiter,
            terminal,
        } => {
            let anchored_prefix_count_guard = cx.anchored_prefix_count_guard;
            let required_guard = &cx.required_count_guard;
            let prefix_test = em.class_test(&prefix, &quote! { ch });
            let separator_test = em.unit_test(&separator, &quote! { ch });
            let body_test = em.unit_test(&body, &quote! { ch });
            let terminal_test = em.unit_test(&terminal, &quote! { ch });
            let delimiter = Literal::u8_unsuffixed(delimiter);
            let body_end = if let SingleUnit::Notone(excluded) = body
                && excluded.is_ascii()
            {
                let excluded = Literal::u8_unsuffixed(excluded as u8);
                quote! {
                    let body_end = #rt::scan_to(bytes, at, &[#excluded]);
                }
            } else {
                quote! {
                    let mut body_end = at;
                    while body_end < bytes.len() {
                        let (ch, width) = #rt::decode_char(bytes, body_end);
                        if !(#body_test) {
                            break;
                        }
                        body_end += width;
                    }
                }
            };
            let keywords = keywords.iter().map(|keyword| {
                let keyword = Literal::byte_string(keyword.as_bytes());
                quote! {
                    if bytes[at..].starts_with(#keyword) {
                        let separator_at = at + #keyword.len();
                        if separator_at < bytes.len() {
                            let (ch, width) = #rt::decode_char(bytes, separator_at);
                            if (#separator_test)
                                && anchored_keyword_field(bytes, separator_at + width)
                            {
                                return 1;
                            }
                        }
                    }
                }
            });
            quote! {
                #[inline(never)]
                fn anchored_keyword_field(bytes: &[u8], mut at: usize) -> bool {
                    if at == bytes.len() {
                        return false;
                    }
                    let (ch, width) = #rt::decode_char(bytes, at);
                    if !(#body_test) {
                        return false;
                    }
                    at += width;
                    #body_end
                    let mut search_end = body_end.saturating_add(1).min(bytes.len());
                    while let Some(candidate) =
                        #rt::last_byte_from(&bytes[..search_end], at, #delimiter)
                    {
                        if candidate + 1 < bytes.len() {
                            let (ch, _) = #rt::decode_char(bytes, candidate + 1);
                            if #terminal_test {
                                return true;
                            }
                        }
                        search_end = candidate;
                    }
                    false
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #anchored_prefix_count_guard
                    #required_guard
                    let mut at = 0usize;
                    while at < bytes.len() {
                        let (ch, width) = #rt::decode_char(bytes, at);
                        if !(#prefix_test) {
                            break;
                        }
                        at += width;
                    }
                    #(#keywords)*
                    0
                }
            }
        }
        DirectAnchoredStartCount::DecimalUnit {
            digits,
            whitespace,
            sign,
            point,
            units,
        } => {
            let scan = |name: &str, class: &CharClass| {
                let name = format_ident!("{name}");
                let scanner = format_ident!("{name}_scanner");
                let test = em.class_test(class, &quote! { ch });
                let mask = Literal::u128_suffixed((0u8..128).fold(0u128, |mask, byte| {
                    mask | (u128::from(class.contains(byte as char)) << byte)
                }));
                let mut ascii_ranges = Vec::new();
                let mut byte = 0u16;
                while byte < 128 {
                    if !class.contains(byte as u8 as char) {
                        byte += 1;
                        continue;
                    }
                    let first = byte;
                    while byte + 1 < 128 && class.contains((byte + 1) as u8 as char) {
                        byte += 1;
                    }
                    let first = Literal::u8_unsuffixed(first as u8);
                    let last = Literal::u8_unsuffixed(byte as u8);
                    ascii_ranges.push(quote! { #first..=#last });
                    byte += 1;
                }
                let ascii_member = if ascii_ranges.is_empty() {
                    quote! { false }
                } else {
                    quote! { matches!(bytes[at], #(#ascii_ranges)|*) }
                };
                let ascii_bytes = (0u8..128)
                    .filter(|byte| class.contains(*byte as char))
                    .collect::<Vec<_>>();
                let repeated = match ascii_bytes.as_slice() {
                    [byte] => {
                        let chunk = Literal::byte_string(&[*byte; 16]);
                        quote! {
                            while bytes.get(at..at + 16) == Some(#chunk.as_slice()) {
                                at += 16;
                            }
                        }
                    }
                    _ => TokenStream::new(),
                };
                let ranges = (0u8..128)
                    .filter(|byte| class.contains(*byte as char))
                    .map(|byte| {
                        let byte = Literal::u8_unsuffixed(byte);
                        quote! { (#byte, #byte) }
                    });
                quote! {
                    #[inline(always)]
                    fn #name(bytes: &[u8], mut at: usize) -> usize {
                        static #scanner: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        let mut cached_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                            ::core::option::Option::None;
                        #repeated
                        let warm_end = bytes.len().min(at.saturating_add(64));
                        while at < bytes.len() {
                            let byte = bytes[at];
                            if byte < 128 {
                                if (#mask >> byte) & 1 == 0 {
                                    break;
                                }
                                if at >= warm_end && bytes.len() - at >= 256 {
                                    let scanner = *cached_scanner.get_or_insert_with(|| {
                                        #scanner.get_or_init(|| {
                                            #rt::RangeScanner::new(&[#(#ranges),*], false)
                                        })
                                    });
                                    at = scanner.find_complement(bytes, at).unwrap_or(bytes.len());
                                    if at == bytes.len() || bytes[at] < 128 {
                                        break;
                                    }
                                } else {
                                    let scalar_end = if at < warm_end { warm_end } else { bytes.len() };
                                    while at < scalar_end && #ascii_member
                                    {
                                        at += 1;
                                    }
                                    continue;
                                }
                            }
                            let (ch, width) = #rt::decode_char(bytes, at);
                            if !(#test) {
                                break;
                            }
                            at += width;
                        }
                        at
                    }
                }
            };
            let digits_scan = scan("decimal_unit_digits", &digits);
            let spacing_scan = scan("decimal_unit_spacing", &whitespace);
            let sign = Literal::u8_unsuffixed(sign);
            let point = Literal::u8_unsuffixed(point);
            let units = units
                .iter()
                .map(|unit| Literal::byte_string(unit.as_bytes()));
            let prefix_guard = cx.anchored_prefix_count_guard;
            let required_guard = cx.required_count_guard;
            let terminal_guard = decimal_terminal_guard;
            quote! {
                #digits_scan
                #spacing_scan
                #[inline(never)]
                fn anchored_decimal_unit_match(bytes: &[u8]) -> bool {
                    let mut at = usize::from(bytes.first() == Some(&#sign));
                    let end = decimal_unit_digits(bytes, at);
                    if bytes.get(end) == Some(&#point) {
                        at = decimal_unit_digits(bytes, end + 1);
                        if at == end + 1 {
                            return false;
                        }
                    } else {
                        if end == at {
                            return false;
                        }
                        at = end;
                    }
                    at = decimal_unit_spacing(bytes, at);
                    let suffix = &bytes[at..];
                    suffix.is_empty() #(|| suffix == #units)*
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #prefix_guard
                    #required_guard
                    #terminal_guard
                    usize::from(anchored_decimal_unit_match(bytes))
                }
            }
        }
        DirectAnchoredStartCount::DottedAssignment {
            word,
            whitespace,
            assignment,
            separator,
        } => {
            let ascii_scan = |name: &str, class: &CharClass| {
                let name = format_ident!("{name}");
                let mut ranges = Vec::new();
                let mut at = 0u16;
                while at < 128 {
                    if !class.contains(at as u8 as char) {
                        at += 1;
                        continue;
                    }
                    let first = at;
                    while at + 1 < 128 && class.contains((at + 1) as u8 as char) {
                        at += 1;
                    }
                    let first = Literal::u8_unsuffixed(first as u8);
                    let last = Literal::u8_unsuffixed(at as u8);
                    ranges.push(quote! { #first..=#last });
                    at += 1;
                }
                let member = if ranges.is_empty() {
                    quote! { false }
                } else {
                    quote! { matches!(bytes[at], #(#ranges)|*) }
                };
                quote! {
                    #[inline(always)]
                    fn #name(bytes: &[u8], mut at: usize) -> usize {
                        while at < bytes.len() && #member {
                            at += 1;
                        }
                        at
                    }
                }
            };
            let ascii_word = ascii_scan("assignment_ascii_word", &word);
            let ascii_whitespace = ascii_scan("assignment_ascii_whitespace", &whitespace);
            let scan = |name: &str, class: &CharClass| {
                let name = format_ident!("{name}");
                let scanner = format_ident!("{name}_scanner");
                let test = em.class_test(class, &quote! { ch });
                let mask = Literal::u128_suffixed((0u8..128).fold(0u128, |mask, byte| {
                    mask | (u128::from(class.contains(byte as char)) << byte)
                }));
                let ranges = (0u8..128)
                    .filter(|byte| class.contains(*byte as char))
                    .map(|byte| {
                        let byte = Literal::u8_unsuffixed(byte);
                        quote! { (#byte, #byte) }
                    });
                quote! {
                    #[inline(always)]
                    fn #name(bytes: &[u8], mut at: usize) -> usize {
                        static #scanner: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        let mut cached_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                            ::core::option::Option::None;
                        let warm_end = bytes.len().min(at.saturating_add(64));
                        while at < bytes.len() {
                            let byte = bytes[at];
                            if byte < 128 {
                                if (#mask >> byte) & 1 == 0 {
                                    break;
                                }
                                if at >= warm_end && bytes.len() - at >= 256 {
                                    let scanner = *cached_scanner.get_or_insert_with(|| {
                                        #scanner.get_or_init(|| {
                                            #rt::RangeScanner::new(&[#(#ranges),*], false)
                                        })
                                    });
                                    at = scanner.find_complement(bytes, at).unwrap_or(bytes.len());
                                    if at == bytes.len() || bytes[at] < 128 {
                                        break;
                                    }
                                } else {
                                    let scalar_end = if at < warm_end { warm_end } else { bytes.len() };
                                    while at < scalar_end && bytes[at] < 128
                                        && (#mask >> bytes[at]) & 1 != 0
                                    {
                                        at += 1;
                                    }
                                    continue;
                                }
                            }
                            let (ch, width) = #rt::decode_char(bytes, at);
                            if !(#test) {
                                break;
                            }
                            at += width;
                        }
                        at
                    }
                }
            };
            let word_scan = scan("assignment_word", &word);
            let whitespace_scan = scan("assignment_whitespace", &whitespace);
            let assignment = Literal::u8_unsuffixed(assignment);
            let separator = Literal::u8_unsuffixed(separator);
            let prefix_guard = cx.anchored_prefix_count_guard;
            let required_guard = cx.required_count_guard;
            let terminal_guard = decimal_terminal_guard;
            quote! {
                #word_scan
                #whitespace_scan
                #ascii_word
                #ascii_whitespace
                #[inline(never)]
                fn anchored_ascii_assignment_match(bytes: &[u8]) -> bool {
                    let mut at = assignment_ascii_word(bytes, 0);
                    if at == 0 {
                        return false;
                    }
                    at = assignment_ascii_whitespace(bytes, at);
                    if bytes.get(at) != Some(&#assignment) {
                        return false;
                    }
                    at = assignment_ascii_whitespace(bytes, at + 1);
                    let end = assignment_ascii_word(bytes, at);
                    if end == at || bytes.get(end) != Some(&#separator) {
                        return false;
                    }
                    at = end;
                    loop {
                        let end = assignment_ascii_word(bytes, at + 1);
                        if end == at + 1 {
                            return false;
                        }
                        at = end;
                        if bytes.get(at) != Some(&#separator) {
                            break;
                        }
                    }
                    assignment_ascii_whitespace(bytes, at) == bytes.len()
                }
                #[inline(never)]
                fn anchored_dotted_assignment_match(bytes: &[u8]) -> bool {
                    let mut at = assignment_word(bytes, 0);
                    if at == 0 {
                        return false;
                    }
                    at = assignment_whitespace(bytes, at);
                    if bytes.get(at) != Some(&#assignment) {
                        return false;
                    }
                    at = assignment_whitespace(bytes, at + 1);
                    let end = assignment_word(bytes, at);
                    if end == at || bytes.get(end) != Some(&#separator) {
                        return false;
                    }
                    at = end;
                    while bytes.get(at) == Some(&#separator) {
                        let end = assignment_word(bytes, at + 1);
                        if end == at + 1 {
                            return false;
                        }
                        at = end;
                    }
                    assignment_whitespace(bytes, at) == bytes.len()
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #prefix_guard
                    #required_guard
                    #terminal_guard
                    usize::from(if #rt::is_ascii(bytes) {
                        anchored_ascii_assignment_match(bytes)
                    } else {
                        anchored_dotted_assignment_match(bytes)
                    })
                }
            }
        }
        DirectAnchoredStartCount::SeparatedFields {
            prefix,
            first,
            terminal,
            delimiter,
            excluded,
            fields,
        } => {
            let prefix = Literal::byte_string(prefix.as_bytes());
            let delimiter = Literal::u8_unsuffixed(delimiter);
            let excluded = Literal::u8_unsuffixed(excluded);
            let fields = Literal::usize_unsuffixed(fields);
            let terminal_subset = first == terminal
                || matches!(
                    (first.items.as_slice(), terminal.items.as_slice()),
                    (
                        [ClassItem::Builtin(Builtin::Word)],
                        [ClassItem::Builtin(Builtin::Digit)]
                    )
                )
                || terminal.items.iter().all(|item| match item {
                    ClassItem::Range(start, end) if end.is_ascii() => (*start as u32..=*end as u32)
                        .all(|ch| first.contains(char::from_u32(ch).unwrap())),
                    ClassItem::Builtin(Builtin::AsciiDigit) => {
                        ('0'..='9').all(|ch| first.contains(ch))
                    }
                    _ => false,
                });
            let first_mask = Literal::u128_suffixed((0u8..128).fold(0u128, |mask, byte| {
                mask | (u128::from(first.contains(byte as char)) << byte)
            }));
            let terminal_mask = Literal::u128_suffixed((0u8..128).fold(0u128, |mask, byte| {
                mask | (u128::from(terminal.contains(byte as char)) << byte)
            }));
            let first_ranges =
                (0u8..128)
                    .filter(|byte| first.contains(*byte as char))
                    .map(|byte| {
                        let byte = Literal::u8_unsuffixed(byte);
                        quote! { (#byte, #byte) }
                    });
            let first = em.class_test(&first, &quote! { ch });
            let terminal = em.class_test(&terminal, &quote! { ch });
            let prefix_guard = cx.anchored_prefix_count_guard;
            let required_guard = cx.required_count_guard;
            let terminal_guard = decimal_terminal_guard;
            let header = if terminal_subset {
                quote! {
                    static HEADER_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    let mut header_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                        ::core::option::Option::None;
                    let first_end = at + #rt::decode_char(bytes, at).1;
                    while at < bytes.len() {
                        let byte = bytes[at];
                        if byte < 128 {
                            if (#first_mask >> byte) & 1 == 0 {
                                break;
                            }
                            if at - #prefix.len() >= 64 && bytes.len() - at >= 256 {
                                let scanner = *header_scanner.get_or_insert_with(|| {
                                    HEADER_SCANNER.get_or_init(|| {
                                        #rt::RangeScanner::new(&[#(#first_ranges),*], false)
                                    })
                                });
                                at = scanner.find_complement(bytes, at).unwrap_or(bytes.len());
                                if at == bytes.len() || bytes[at] < 128 {
                                    break;
                                }
                            } else {
                                let scalar_end = if at - #prefix.len() < 64 {
                                    bytes.len().min(#prefix.len() + 64)
                                } else {
                                    bytes.len()
                                };
                                while at < scalar_end && bytes[at] < 128
                                    && (#first_mask >> bytes[at]) & 1 != 0
                                {
                                    at += 1;
                                }
                                continue;
                            }
                        }
                        let (ch, width) = #rt::decode_char(bytes, at);
                        if !(#first) {
                            break;
                        }
                        at += width;
                    }
                    if at <= first_end || bytes.get(at) != Some(&#delimiter) {
                        return false;
                    }
                    let last = #rt::prev_char_boundary(bytes, at);
                    let terminal = if bytes[last] < 128 {
                        (#terminal_mask >> bytes[last]) & 1 != 0
                    } else {
                        let (ch, _) = #rt::decode_char(bytes, last);
                        #terminal
                    };
                    if !terminal {
                        return false;
                    }
                }
            } else {
                quote! {
                    let mut first_active = true;
                    let mut terminal_active = false;
                    let mut header_scalars = 0usize;
                    while at < bytes.len() && bytes[at] != #delimiter {
                        let byte = bytes[at];
                        let (first, terminal, width) = if byte < 128 {
                            ((#first_mask >> byte) & 1 != 0,
                             (#terminal_mask >> byte) & 1 != 0, 1)
                        } else {
                            let (ch, width) = #rt::decode_char(bytes, at);
                            (#first, #terminal, width)
                        };
                        terminal_active = header_scalars > 0
                            && (first_active || terminal_active) && terminal;
                        first_active &= first;
                        if !first_active && !terminal_active {
                            return false;
                        }
                        header_scalars += 1;
                        at += width;
                    }
                    if !terminal_active || at == bytes.len() {
                        return false;
                    }
                }
            };
            quote! {
                #[inline(never)]
                fn anchored_separated_fields_match(bytes: &[u8]) -> bool {
                    let mut at = #prefix.len();
                    if bytes.len() < #prefix.len() + 2 + #fields * 2 {
                        return false;
                    }
                    #header
                    at += 1;
                    if bytes.len() - at < #fields * 2 - 1 {
                        return false;
                    }
                    if #rt::scan_to(bytes, at, &[#excluded]) != bytes.len() {
                        return false;
                    }
                    for _ in 1..#fields {
                        if at == bytes.len() {
                            return false;
                        }
                        at += if bytes[at] < 128 {
                            1
                        } else {
                            #rt::decode_char(bytes, at).1
                        };
                        at = #rt::scan_to(bytes, at, &[#delimiter]);
                        if at == bytes.len() {
                            return false;
                        }
                        at += 1;
                    }
                    at < bytes.len()
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #prefix_guard
                    #required_guard
                    #terminal_guard
                    if !bytes.starts_with(#prefix) {
                        return 0;
                    }
                    usize::from(anchored_separated_fields_match(bytes))
                }
            }
        }
        DirectAnchoredStartCount::DecimalFields {
            whitespace,
            digits,
            decimal,
            delimiter,
            markers,
            optional_tail,
        } => {
            let anchored_prefix_count_guard = cx.anchored_prefix_count_guard;
            let required_guard = cx.required_count_guard;
            let terminal_guard = decimal_terminal_guard;
            let scan = |name: &str, class: &CharClass| {
                let name = format_ident!("{name}");
                let scanner = format_ident!("{name}_scanner");
                let test = em.class_test(class, &quote! { ch });
                let mask = Literal::u128_suffixed((0u8..128).fold(0u128, |mask, byte| {
                    mask | (u128::from(class.contains(byte as char)) << byte)
                }));
                let ranges = (0u8..128)
                    .filter(|byte| class.contains(*byte as char))
                    .map(|byte| {
                        let byte = Literal::u8_unsuffixed(byte);
                        quote! { (#byte, #byte) }
                    });
                quote! {
                    #[inline(always)]
                    fn #name(bytes: &[u8], mut at: usize) -> usize {
                        static #scanner: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        if bytes.len() < 32 {
                            while at < bytes.len() {
                                let byte = bytes[at];
                                if byte < 128 {
                                    if (#mask >> byte) & 1 == 0 {
                                        break;
                                    }
                                    at += 1;
                                } else {
                                    let (ch, width) = #rt::decode_char(bytes, at);
                                    if !(#test) {
                                        break;
                                    }
                                    at += width;
                                }
                            }
                            return at;
                        }
                        let mut cached_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                            ::core::option::Option::None;
                        while at < bytes.len() {
                            let byte = bytes[at];
                            if byte < 128 {
                                if (#mask >> byte) & 1 == 0 {
                                    break;
                                }
                                if bytes.len() - at >= 256 {
                                    let scanner = *cached_scanner.get_or_insert_with(|| {
                                        #scanner.get_or_init(|| {
                                            #rt::RangeScanner::new(&[#(#ranges),*], false)
                                        })
                                    });
                                    at = scanner.find_complement(bytes, at).unwrap_or(bytes.len());
                                    if at == bytes.len() || bytes[at] < 128 {
                                        break;
                                    }
                                } else {
                                    while at < bytes.len() && bytes[at] < 128
                                        && (#mask >> bytes[at]) & 1 != 0
                                    {
                                        at += 1;
                                    }
                                    continue;
                                }
                            }
                            let (ch, width) = #rt::decode_char(bytes, at);
                            if !(#test) {
                                break;
                            }
                            at += width;
                        }
                        at
                    }
                }
            };
            let whitespace_scan = scan("decimal_field_whitespace", &whitespace);
            let digits_scan = scan("decimal_field_digits", &digits);
            let decimal = Literal::u8_unsuffixed(decimal);
            let delimiter = Literal::u8_unsuffixed(delimiter);
            let fields = markers.iter().enumerate().map(|(index, marker)| {
                let separator = (index > 0).then(|| {
                    quote! {
                        if bytes.get(at) != Some(&#delimiter) {
                            return false;
                        }
                        at += 1;
                        at = decimal_field_whitespace(bytes, at);
                    }
                });
                let marker = marker.map(|marker| {
                    let marker = Literal::u8_unsuffixed(marker);
                    quote! {
                        if bytes.get(at) != Some(&#marker) {
                            return false;
                        }
                        at += 1;
                    }
                });
                quote! {
                    #separator
                    let Some(end) = decimal_field_number(bytes, at) else {
                        return false;
                    };
                    at = end;
                    #marker
                    at = decimal_field_whitespace(bytes, at);
                }
            });
            let optional_tail = optional_tail.then(|| {
                quote! {
                    if bytes.get(at) == Some(&#delimiter) {
                        at += 1;
                        at = decimal_field_whitespace(bytes, at);
                        let Some(end) = decimal_field_number(bytes, at) else {
                            return false;
                        };
                        at = decimal_field_whitespace(bytes, end);
                    }
                }
            });
            quote! {
                #whitespace_scan
                #digits_scan
                #[inline]
                fn decimal_field_number(bytes: &[u8], at: usize) -> Option<usize> {
                    let end = decimal_field_digits(bytes, at);
                    if bytes.get(end) == Some(&#decimal) {
                        let fraction = decimal_field_digits(bytes, end + 1);
                        return (fraction > end + 1).then_some(fraction);
                    }
                    (end > at).then_some(end)
                }
                #[inline(never)]
                fn anchored_decimal_fields_match(bytes: &[u8]) -> bool {
                    let mut at = decimal_field_whitespace(bytes, 0);
                    #(#fields)*
                    #optional_tail
                    at == bytes.len()
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() < MIN_LEN {
                        return 0;
                    }
                    #anchored_prefix_count_guard
                    #required_guard
                    #terminal_guard
                    usize::from(anchored_decimal_fields_match(bytes))
                }
            }
        }
        DirectAnchoredStartCount::ListMarker {
            whitespace,
            digit,
            marker_mask,
        } => {
            let marker_mask = Literal::u128_suffixed(marker_mask);
            let whitespace_ascii_mask = (0u8..0x80).fold(0u128, |mask, byte| {
                mask | (u128::from(whitespace.contains(byte as char)) << byte)
            });
            let whitespace_ascii_mask = Literal::u128_suffixed(whitespace_ascii_mask);
            let whitespace = em.class_test(&whitespace, &quote! { ch });
            let digit = em.class_test(&digit, &quote! { ch });
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_anchored_list_marker(
                        bytes,
                        #marker_mask,
                        #whitespace_ascii_mask,
                        (|ch| #whitespace) as fn(char) -> bool,
                        (|ch| #digit) as fn(char) -> bool,
                    )
                }
            }
        }
    }
}

pub(super) fn lower_anchored_folded_marker(
    plan: AnchoredFoldedMarkerCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let marker = Literal::u8_unsuffixed(plan.marker);
    let marker_min = Literal::usize_unsuffixed(plan.marker_min as usize);
    let marker_max = Literal::usize_unsuffixed(plan.marker_max as usize);
    let whitespace_min = Literal::usize_unsuffixed(plan.whitespace_min as usize);
    let keywords = plan
        .keywords
        .iter()
        .map(|keyword| Literal::byte_string(keyword.as_bytes()));
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let end = match plan.end {
        AnchorKind::End => quote! { position == bytes.len() },
        AnchorKind::EndZ => quote! { #rt::is_end_z(bytes, position, #terminator) },
        _ => unreachable!("recognizer accepts only absolute end anchors"),
    };
    quote! {
        static ANCHORED_FOLDED_MARKER_KEYWORDS: &[&[u8]] = &[#(#keywords),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_anchored_folded_marker(
                bytes,
                #marker,
                #marker_min,
                #marker_max,
                #whitespace_min,
                ANCHORED_FOLDED_MARKER_KEYWORDS,
                |ch| #whitespace,
                |position| #end,
            )
        }
    }
}

pub(super) fn lower_anchored_bounded_run(
    plan: AnchoredBoundedRunCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let run = em.unit_test(&plan.run, &quote! { ch });
    let final_unit = em.unit_test(&plan.final_unit, &quote! { ch });
    let min = Literal::u32_unsuffixed(plan.min);
    let max = Literal::u32_unsuffixed(plan.max);
    let min_len = Literal::usize_unsuffixed(plan.min as usize + 1);
    let max_len = Literal::usize_unsuffixed(plan.max as usize + 1);
    let max_bytes = Literal::usize_unsuffixed((plan.max as usize + 1) * 4);
    let run_forbidden = plan.ascii_run_forbidden.iter();
    let run_forbidden_len = plan.ascii_run_forbidden.len();
    let final_forbidden_mask = Literal::u128_suffixed(plan.ascii_final_forbidden_mask);
    quote! {
        static BOUNDED_RUN_FORBIDDEN: [u8; #run_forbidden_len] =
            [#(#run_forbidden),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #min_len || bytes.len() > #max_bytes {
                return 0;
            }
            if #rt::is_ascii(bytes) {
                if bytes.len() > #max_len {
                    return 0;
                }
                let (&last, interior) = bytes.split_last().expect("minimum length checked");
                if ((#final_forbidden_mask >> last) & 1) != 0 {
                    return 0;
                }
                return usize::from(
                    #rt::count_byte_set(interior, &BOUNDED_RUN_FORBIDDEN) == 0,
                );
            }
            let mut pos = 0;
            let mut count = 0u32;
            while pos < bytes.len() {
                let (ch, clen) = #rt::decode_char(bytes, pos);
                let next = pos + clen;
                if next == bytes.len() {
                    return usize::from(
                        count >= #min && count <= #max && { #final_unit },
                    );
                }
                if count == #max || !(#run) {
                    return 0;
                }
                count += 1;
                pos = next;
            }
            0
        }
    }
}

pub(super) fn lower_anchored_bounded_class(
    plan: AnchoredBoundedClassCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let first_test = em.class_test(&plan.first, &quote! { ch });
    let tail_test = em.class_test(&plan.tail, &quote! { ch });
    let first_allowed = (0u8..0x80)
        .map(|byte| plan.first.contains(byte as char))
        .collect::<Vec<_>>();
    let tail_allowed = (0u8..0x80)
        .map(|byte| plan.tail.contains(byte as char))
        .collect::<Vec<_>>();
    let tail_ranges = plan
        .tail_ranges
        .iter()
        .map(|(lo, hi)| quote! { (#lo, #hi) })
        .collect::<Vec<_>>();
    let end_z = plan.end == AnchorKind::EndZ;
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    if plan.unbounded {
        let minimum = Literal::u32_unsuffixed(if plan.empty_allowed {
            0
        } else {
            plan.tail_min + 1
        });
        let tail_high = plan.tail_high;
        return quote! {
            static UNBOUNDED_CLASS_VALIDATOR: #rt::OnceLock<#rt::RangeScanner> =
                #rt::OnceLock::new();
            static UNBOUNDED_CLASS_ASCII: [bool; 128] = [#(#tail_allowed),*];

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                let validate = |end: usize| {
                    if end == 0 {
                        return #minimum == 0;
                    }
                    let input = &bytes[..end];
                    let first = input[0];
                    let last = input[input.len() - 1];
                    if first < 0x80 && !UNBOUNDED_CLASS_ASCII[first as usize]
                        || last < 0x80 && !UNBOUNDED_CLASS_ASCII[last as usize]
                    {
                        return false;
                    }
                    if !#tail_high {
                        if first >= 0x80 || last >= 0x80 {
                            return false;
                        }
                        if input.len() <= 32 {
                            return input
                                .iter()
                                .all(|&byte| {
                                    byte < 0x80
                                        && UNBOUNDED_CLASS_ASCII[byte as usize]
                                })
                                && input.len() >= #minimum as usize;
                        }
                        let probe_end = input.len().min(16);
                        if !input[..probe_end]
                            .iter()
                            .all(|&byte| byte < 0x80 && UNBOUNDED_CLASS_ASCII[byte as usize])
                        {
                            return false;
                        }
                        let scanner = UNBOUNDED_CLASS_VALIDATOR.get_or_init(|| {
                            #rt::RangeScanner::new(&[#(#tail_ranges),*], false)
                        });
                        return scanner.find_complement(input, 0).is_none()
                            && input.len() >= #minimum as usize;
                    }
                    let probe_end = input.len().min(16);
                    for &byte in &input[..probe_end] {
                        if byte < 0x80 && !UNBOUNDED_CLASS_ASCII[byte as usize] {
                            return false;
                        }
                    }
                    if input.is_ascii() {
                        if input.len() <= 32 {
                            return input
                                .iter()
                                .all(|&byte| UNBOUNDED_CLASS_ASCII[byte as usize])
                                && input.len() >= #minimum as usize;
                        }
                        let scanner = UNBOUNDED_CLASS_VALIDATOR.get_or_init(|| {
                            #rt::RangeScanner::new(&[#(#tail_ranges),*], false)
                        });
                        return scanner.find_complement(input, 0).is_none()
                            && input.len() >= #minimum as usize;
                    }
                    if !#tail_high {
                        return false;
                    }
                    let mut pos = 0usize;
                    let mut count = 0u32;
                    while pos < end {
                        let (ch, width) = #rt::decode_char(input, pos);
                        if !(#tail_test) {
                            return false;
                        }
                        pos += width;
                        count += 1;
                    }
                    count >= #minimum
                };
                if validate(bytes.len()) {
                    return 1;
                }
                if #end_z && bytes.last() == Some(&#terminator) {
                    return usize::from(validate(bytes.len() - 1));
                }
                0
            }
        };
    }
    let tail_min = Literal::u32_unsuffixed(plan.tail_min);
    let tail_max = Literal::u32_unsuffixed(plan.tail_max);
    let min_len = Literal::usize_unsuffixed(plan.tail_min as usize + 1);
    let max_len = Literal::usize_unsuffixed(plan.tail_max as usize + 1);
    let max_bytes = Literal::usize_unsuffixed((plan.tail_max as usize + 1) * 4);
    let max_input_bytes = Literal::usize_unsuffixed(
        (plan.tail_max as usize + 1) * 4 + usize::from(plan.end == AnchorKind::EndZ),
    );
    let first_high = plan.first_high;
    let tail_high = plan.tail_high;
    quote! {
        static BOUNDED_CLASS_TAIL: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();
        static BOUNDED_CLASS_FIRST_ASCII: [bool; 128] = [#(#first_allowed),*];
        static BOUNDED_CLASS_TAIL_ASCII: [bool; 128] = [#(#tail_allowed),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #min_len || bytes.len() > #max_input_bytes {
                return 0;
            }
            let validate = |end: usize| {
                if end < #min_len || end > #max_bytes {
                    return false;
                }
                let input = &bytes[..end];
                if input.is_ascii() {
                    if end > #max_len
                        || !BOUNDED_CLASS_FIRST_ASCII[input[0] as usize]
                    {
                        return false;
                    }
                    let tail = &input[1..];
                    if tail.len() < #tail_min as usize {
                        return false;
                    }
                    if tail.len() <= 32 {
                        return tail
                            .iter()
                            .all(|&byte| BOUNDED_CLASS_TAIL_ASCII[byte as usize]);
                    }
                    let scanner = BOUNDED_CLASS_TAIL.get_or_init(|| {
                        #rt::RangeScanner::new(&[#(#tail_ranges),*], false)
                    });
                    return scanner.find_complement(tail, 0).is_none();
                }
                if !#first_high && !#tail_high {
                    return false;
                }
                let (ch, width) = #rt::decode_char(input, 0);
                if !(#first_test) {
                    return false;
                }
                let mut pos = width;
                let mut tail_count = 0u32;
                while pos < end {
                    if tail_count == #tail_max {
                        return false;
                    }
                    let (ch, width) = #rt::decode_char(input, pos);
                    if !(#tail_test) {
                        return false;
                    }
                    pos += width;
                    tail_count += 1;
                }
                tail_count >= #tail_min
            };
            if validate(bytes.len()) {
                return 1;
            }
            if #end_z && bytes.last() == Some(&#terminator) {
                return usize::from(validate(bytes.len() - 1));
            }
            0
        }
    }
}

pub(super) fn lower_anchored_class_envelope(
    plan: AnchoredClassEnvelopeCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let prefix = Literal::byte_string(plan.prefix.as_bytes());
    let prefix_len = Literal::usize_unsuffixed(plan.prefix.len());
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let suffix_len = Literal::usize_unsuffixed(plan.suffix.len());
    let minimum_len = Literal::usize_unsuffixed(plan.prefix.len() + 1 + plan.suffix.len());
    let first_allowed = (0u8..0x80)
        .map(|byte| plan.first.contains(byte as char))
        .collect::<Vec<_>>();
    let tail_allowed = (0u8..0x80)
        .map(|byte| plan.tail.contains(byte as char))
        .collect::<Vec<_>>();
    let tail_ranges = plan
        .tail_ranges
        .iter()
        .map(|(lo, hi)| quote! { (#lo, #hi) })
        .collect::<Vec<_>>();
    let first_test = em.class_test(&plan.first, &quote! { ch });
    let tail_test = em.class_test(&plan.tail, &quote! { ch });
    let first_high = plan.first_high;
    let tail_high = plan.tail_high;
    let require_end = plan.end.is_some();
    let end_z = plan.end == Some(AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        static ANCHORED_CLASS_ENVELOPE_SCANNER: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();
        static ANCHORED_CLASS_ENVELOPE_FIRST_ASCII: [bool; 128] =
            [#(#first_allowed),*];
        static ANCHORED_CLASS_ENVELOPE_TAIL_ASCII: [bool; 128] =
            [#(#tail_allowed),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let validate = |limit: usize| {
                if limit < #minimum_len
                    || !bytes[..limit].starts_with(#prefix)
                {
                    return false;
                }
                let first_at = #prefix_len;
                let input = &bytes[..limit];
                let first = input[first_at];
                let width = if first < 0x80 {
                    if !ANCHORED_CLASS_ENVELOPE_FIRST_ASCII[first as usize] {
                        return false;
                    }
                    1
                } else {
                    if !#first_high {
                        return false;
                    }
                    let (ch, width) = #rt::decode_char(input, first_at);
                    if !(#first_test) {
                        return false;
                    }
                    width
                };
                let tail_at = first_at + width;
                // Both scans stop at high bytes so Unicode resumes without
                // rescanning the accepted ASCII prefix or inspecting its suffix.
                let mut at = if limit - tail_at <= 32 {
                    input[tail_at..]
                        .iter()
                        .position(|&byte| {
                            byte >= 0x80
                                || !ANCHORED_CLASS_ENVELOPE_TAIL_ASCII[byte as usize]
                        })
                        .map_or(limit, |relative| tail_at + relative)
                } else {
                    ANCHORED_CLASS_ENVELOPE_SCANNER
                        .get_or_init(|| {
                            #rt::RangeScanner::new(&[#(#tail_ranges),*], false)
                        })
                        .find_complement(input, tail_at)
                        .unwrap_or(limit)
                };
                loop {
                    if input[at..].starts_with(#suffix) {
                        let matched_end = at + #suffix_len;
                        return !#require_end || matched_end == limit;
                    }
                    if at == limit || !#tail_high {
                        return false;
                    }
                    let (ch, width) = #rt::decode_char(input, at);
                    if !(#tail_test) {
                        return false;
                    }
                    at += width;
                }
            };
            if validate(bytes.len()) {
                return 1;
            }
            if #end_z && bytes.last() == Some(&#terminator) {
                return usize::from(validate(bytes.len() - 1));
            }
            0
        }
    }
}

pub(super) fn lower_anchored_identifier_assignment(
    plan: AnchoredIdentifierAssignmentCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let first = em.class_test(&plan.first, &quote! { ch });
    let rest = em.class_test(&plan.rest, &quote! { ch });
    let whitespace = em.class_test(&plan.whitespace, &quote! { ch });
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let mut ranges = Vec::new();
    let mut byte = 0u16;
    while byte < 128 {
        if !plan.rest.contains(byte as u8 as char) {
            byte += 1;
            continue;
        }
        let start = byte as u8;
        while byte < 127 && plan.rest.contains((byte + 1) as u8 as char) {
            byte += 1;
        }
        ranges.push((start, byte as u8));
        byte += 1;
    }
    let ranges = ranges.iter().map(|(start, end)| {
        let start = Literal::u8_unsuffixed(*start);
        let end = Literal::u8_unsuffixed(*end);
        quote! { (#start, #end) }
    });
    quote! {
        static IDENTIFIER_ASSIGNMENT_REST: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_anchored_identifier_assignment(
                bytes,
                #suffix,
                IDENTIFIER_ASSIGNMENT_REST.get_or_init(|| {
                    #rt::RangeScanner::new(&[#(#ranges),*], false)
                }),
                (|ch| #first) as fn(char) -> bool,
                (|ch| #rest) as fn(char) -> bool,
                (|ch| #whitespace) as fn(char) -> bool,
            )
        }
    }
}

pub(super) fn lower_anchored_numeric_product(
    plan: AnchoredNumericProductCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let digit = em.class_test(&plan.digit, &quote! { ch });
    let decimal_separators = plan
        .decimal_separators
        .iter()
        .map(|byte| Literal::u8_unsuffixed(*byte));
    let spacing = Literal::u8_unsuffixed(plan.spacing);
    let product = Literal::u8_unsuffixed(plan.product);
    let end_z = plan.end_anchor == AnchorKind::EndZ;
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_anchored_numeric_product(
                bytes,
                &[#(#decimal_separators),*],
                #spacing,
                #product,
                #end_z,
                #terminator,
                (|ch| #digit) as fn(char) -> bool,
            )
        }
    }
}

pub(super) fn lower_anchored_prefix_validation(
    plan: AnchoredPrefixValidationCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let first = em.class_test(&plan.first, &quote! { ch });
    let rest = em.unit_test(&plan.rest, &quote! { ch });
    let extra_body = em.unit_test(&plan.extra_body, &quote! { ch });
    let pre_comparator = em.unit_test(&plan.pre_comparator, &quote! { ch });
    let post_comparator = em.unit_test(&plan.post_comparator, &quote! { ch });
    let value = em.unit_test(&plan.value, &quote! { ch });
    let extra_open = Literal::u8_unsuffixed(plan.extra_open);
    let extra_close = Literal::u8_unsuffixed(plan.extra_close);
    let rest_contains = |character| match &plan.rest {
        SingleUnit::One(expected) => *expected == character,
        SingleUnit::Notone(excluded) => *excluded != character,
        SingleUnit::Set(class) => class.contains(character),
    };
    let mut rest_ranges = Vec::new();
    let mut byte = 0u16;
    while byte < 128 {
        if !rest_contains(byte as u8 as char) {
            byte += 1;
            continue;
        }
        let start = byte as u8;
        while byte < 127 && rest_contains((byte + 1) as u8 as char) {
            byte += 1;
        }
        rest_ranges.push((start, byte as u8));
        byte += 1;
    }
    let rest_ranges = rest_ranges.iter().map(|(start, end)| {
        let start = Literal::u8_unsuffixed(*start);
        let end = Literal::u8_unsuffixed(*end);
        quote! { (#start, #end) }
    });
    let comparators = plan.comparators.iter().map(|comparator| {
        let comparator = Literal::byte_string(comparator.as_bytes());
        quote! { #comparator as &[u8] }
    });
    quote! {
        static REQUIREMENT_REST: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_anchored_requirement(
                bytes,
                #extra_open,
                #extra_close,
                &[#(#comparators),*],
                REQUIREMENT_REST.get_or_init(|| {
                    #rt::RangeScanner::new(&[#(#rest_ranges),*], false)
                }),
                (|ch| #first) as fn(char) -> bool,
                (|ch| #rest) as fn(char) -> bool,
                (|ch| #extra_body) as fn(char) -> bool,
                (|ch| #pre_comparator) as fn(char) -> bool,
                (|ch| #post_comparator) as fn(char) -> bool,
                (|ch| #value) as fn(char) -> bool,
            )
        }
    }
}

pub(super) fn lower_shared_anchored_prefix(
    plan: SharedAnchoredPrefixCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let run = em.unit_test(&plan.run, &quote! { ch });
    let run_min = Literal::u32_unsuffixed(plan.run_min);
    let delimiter = Literal::byte_string(plan.delimiter.as_bytes());
    let delimiter_len = Literal::usize_unsuffixed(plan.delimiter.len());
    let delimiter_first = Literal::u8_unsuffixed(plan.delimiter.as_bytes()[0]);
    let end_test = |anchor: &AnchorKind, at: TokenStream| match anchor {
        AnchorKind::End => quote! { #at == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, #at, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, #at, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    let empty = end_test(&plan.empty_anchor, quote! { 0 });
    let suffixes = plan.suffixes.iter().map(|suffix| match suffix {
        AnchoredPrefixSuffix::End(anchor) => end_test(anchor, quote! { delimiter_end }),
        AnchoredPrefixSuffix::Fixed(pieces) => {
            let pieces = pieces.iter().map(|piece| match piece {
                AnchoredPrefixPiece::Literal(literal) => {
                    let len = Literal::usize_unsuffixed(literal.len());
                    let literal = Literal::byte_string(literal.as_bytes());
                    quote! {
                        if valid
                            && bytes
                                .get(suffix_at..)
                                .is_some_and(|tail| tail.starts_with(#literal))
                        {
                            suffix_at += #len;
                        } else {
                            valid = false;
                        }
                    }
                }
                AnchoredPrefixPiece::Run { unit, min, max } => {
                    let unit = em.unit_test(unit, &quote! { suffix_ch });
                    let min = Literal::u32_unsuffixed(*min);
                    let max_guard = if *max == INFINITE {
                        quote! {}
                    } else {
                        let max = Literal::u32_unsuffixed(*max);
                        quote! { if suffix_count == #max { break; } }
                    };
                    quote! {
                        if valid {
                            let mut suffix_count = 0u32;
                            while suffix_at < bytes.len() {
                                #max_guard
                                let (suffix_ch, suffix_width) =
                                    #rt::decode_char(bytes, suffix_at);
                                if !(#unit) {
                                    break;
                                }
                                suffix_at += suffix_width;
                                suffix_count += 1;
                            }
                            valid = suffix_count >= #min;
                        }
                    }
                }
            });
            quote! {
                {
                    let mut suffix_at = delimiter_end;
                    let mut valid = true;
                    #(#pieces)*
                    valid
                }
            }
        }
    });
    let candidate = quote! {
        if run_count >= #run_min
            && bytes
                .get(run_end..)
                .is_some_and(|tail| tail.starts_with(#delimiter))
        {
            let delimiter_end = run_end + #delimiter_len;
            if false #(|| #suffixes)* {
                return 1;
            }
        }
    };
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if #empty {
                return 1;
            }
            if !#rt::contains_byte(bytes, 0, #delimiter_first) {
                return 0;
            }
            let mut run_end = 0usize;
            let mut run_count = 0u32;
            if #rt::is_ascii(bytes) {
                while run_end < bytes.len() {
                    let ch = bytes[run_end] as char;
                    if !(#run) {
                        break;
                    }
                    run_end += 1;
                    run_count += 1;
                    #candidate
                }
            } else {
                while run_end < bytes.len() {
                    let (ch, width) = #rt::decode_char(bytes, run_end);
                    if !(#run) {
                        break;
                    }
                    run_end += width;
                    run_count += 1;
                    #candidate
                }
            }
            0
        }
    }
}

pub(super) fn lower_anchored_run_tail(
    plan: AnchoredRunTailCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let ranges = plan
        .leading_ranges
        .iter()
        .map(|(lo, hi)| quote! { (#lo, #hi) });
    let terminal_ascii = (0u8..0x80)
        .map(|byte| plan.terminal.contains(byte as char))
        .collect::<Vec<_>>();
    let leading_test = em.class_test(&plan.leading, &quote! { ch });
    let terminal_test = em.class_test(&plan.terminal, &quote! { ch });
    let min = Literal::usize_unsuffixed(plan.min as usize);
    let ascii_prefix = plan.prefix.map_or_else(
        || quote! { return 0; },
        |prefix| {
            let prefix = Literal::u8_unsuffixed(prefix as u8);
            quote! {
                if byte != #prefix {
                    return 0;
                }
                at += 1;
                if at >= bytes.len() || !TERMINAL[bytes[at] as usize] {
                    return 0;
                }
                at += 1;
            }
        },
    );
    let unicode_prefix = plan.prefix.map_or_else(
        || quote! { return 0; },
        |prefix| {
            let prefix = Literal::character(prefix);
            quote! {
                if ch != #prefix {
                    return 0;
                }
                at += width;
                if at >= bytes.len() {
                    return 0;
                }
                let (ch, width) = #rt::decode_char(bytes, at);
                if !(#terminal_test) {
                    return 0;
                }
                at += width;
            }
        },
    );
    quote! {
        static VALIDATOR_LEADING: #rt::OnceLock<#rt::RangeScanner> =
            #rt::OnceLock::new();
        static TERMINAL: [bool; 128] = [#(#terminal_ascii),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if #rt::is_ascii(bytes) {
                let leading = VALIDATOR_LEADING.get_or_init(|| {
                    #rt::RangeScanner::new(&[#(#ranges),*], false)
                });
                let mut at = leading
                    .find_complement(bytes, 0)
                    .unwrap_or(bytes.len());
                if at < #min {
                    return 0;
                }
                while at < bytes.len() {
                    let byte = bytes[at];
                    if TERMINAL[byte as usize] {
                        at += 1;
                        continue;
                    }
                    #ascii_prefix
                }
                return 1;
            }

            let mut at = 0;
            let mut leading_count = 0;
            while at < bytes.len() {
                let (ch, width) = #rt::decode_char(bytes, at);
                if !(#leading_test) {
                    break;
                }
                at += width;
                leading_count += 1;
            }
            if leading_count < #min {
                return 0;
            }
            while at < bytes.len() {
                let (ch, width) = #rt::decode_char(bytes, at);
                if #terminal_test {
                    at += width;
                    continue;
                }
                #unicode_prefix
            }
            1
        }
    }
}

pub(super) fn lower_anchored_segmented_path(
    plan: AnchoredSegmentedPathCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let leading_separator = plan.leading_separator.map_or_else(
        || quote! { None },
        |separator| {
            let separator = Literal::u8_unsuffixed(separator);
            quote! { Some(#separator) }
        },
    );
    let segment_separator = Literal::u8_unsuffixed(plan.segment_separator);
    let ascii_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(plan.segment_class.contains(byte as char)) << byte)
    });
    let ascii_mask = Literal::u128_suffixed(ascii_mask);
    let segment_character = em.class_test(&plan.segment_class, &quote! { character });
    let terminals = plan
        .terminals
        .iter()
        .map(|terminal| Literal::byte_string(terminal.as_bytes()));
    let end_z = matches!(plan.end, AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        static ANCHORED_PATH_TERMINALS: &[&[u8]] = &[#(#terminals),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_anchored_segmented_path(
                bytes,
                #leading_separator,
                #segment_separator,
                #ascii_mask,
                |character| #segment_character,
                ANCHORED_PATH_TERMINALS,
                #end_z,
                #terminator,
            )
        }
    }
}

pub(super) fn lower_anchored_greedy_path(
    plan: AnchoredGreedyPathCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let opener = plan
        .opener
        .iter()
        .map(|part| Literal::i16_unsuffixed(*part));
    let opener_probe = Literal::byte_string(plan.opener_probe.as_bytes());
    let middle = Literal::byte_string(plan.middle.as_bytes());
    let optional_byte = plan.optional_byte.map_or_else(
        || quote! { None },
        |byte| {
            let byte = Literal::u8_unsuffixed(byte);
            quote! { Some(#byte) }
        },
    );
    let optional_tail_marker = plan.optional_tail_marker.map_or_else(
        || quote! { None },
        |byte| {
            let byte = Literal::u8_unsuffixed(byte);
            quote! { Some(#byte) }
        },
    );
    let trailing_any = plan.trailing_any;
    let end_z = matches!(plan.end, AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_anchored_greedy_path(
                bytes,
                &[#(#opener),*],
                #opener_probe,
                #middle,
                #optional_byte,
                #optional_tail_marker,
                #trailing_any,
                #end_z,
                #terminator,
            )
        }
    }
}

pub(super) fn lower_ascii_optional_assignment(
    plan: &AnchoredFieldValidatorCount,
    cx: &RegexCountContext<'_>,
) -> Option<TokenStream> {
    let AnchoredFieldValidatorCount::OptionalAssignment {
        whitespace,
        optional_prefix,
        optional_marker,
        quotes,
        first,
        rest,
        separators,
        end_anchor: AnchorKind::End,
    } = plan
    else {
        return None;
    };
    if first.negated || rest.negated {
        return None;
    }
    let first = Literal::u128_suffixed(ascii_bitmap(first)?);
    let rest = Literal::u128_suffixed(ascii_bitmap(rest)?);
    let rt = &cx.opts.runtime_path;
    let whitespace_class = byte_class(whitespace, UpperRole::Member, false);
    let whitespace_test = cx.emitter.class_test(whitespace, &quote! { ch });
    let optional_prefix = Literal::byte_string(optional_prefix.as_bytes());
    let optional_marker = Literal::byte_string(optional_marker.as_bytes());
    let quotes = Literal::byte_string(quotes);
    let separators = separators.iter().map(|separator| {
        let separator = Literal::byte_string(separator.as_bytes());
        quote! { #separator as &[u8] }
    });
    Some(quote! {
        static ASSIGNMENT_FIRST: #rt::ByteClass = #rt::ByteClass::new(#first, 0);
        static ASSIGNMENT_REST: #rt::ByteClass = #rt::ByteClass::new(#rest, 0);
        static ASSIGNMENT_SPACE: #rt::ByteClass = #rt::ByteClass::new(#whitespace_class);

        #[inline]
        fn assignment_space_end(bytes: &[u8], mut at: usize) -> usize {
            loop {
                at = ASSIGNMENT_SPACE.run_end(bytes, at, bytes.len());
                if at == bytes.len() || bytes[at] < 128 {
                    return at;
                }
                let (ch, width) = #rt::decode_char(bytes, at);
                if !(#whitespace_test) {
                    return at;
                }
                at += width;
            }
        }

        #[inline]
        fn assignment_valid_at(bytes: &[u8], mut at: usize) -> bool {
            if at < bytes.len() && #quotes.contains(&bytes[at]) {
                at += 1;
            }
            if at == bytes.len() || !ASSIGNMENT_FIRST.contains(bytes[at]) {
                return false;
            }
            at = ASSIGNMENT_REST.run_end(bytes, at + 1, bytes.len());
            if at == bytes.len() {
                return false;
            }
            if #quotes.contains(&bytes[at]) {
                at += 1;
            }
            at = assignment_space_end(bytes, at);
            let Some(separator) = [#(#separators),*]
                .into_iter()
                .find(|separator| bytes[at..].starts_with(separator))
            else {
                return false;
            };
            at += separator.len();
            at = assignment_space_end(bytes, at);
            #rt::scan_to(bytes, at, &[b'\n']) == bytes.len()
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < MIN_LEN {
                return 0;
            }
            let base = assignment_space_end(bytes, 0);
            if bytes[base..].starts_with(#optional_prefix) {
                let mut at = assignment_space_end(bytes, base + #optional_prefix.len());
                if bytes[at..].starts_with(#optional_marker) {
                    at = assignment_space_end(bytes, at + #optional_marker.len());
                    if assignment_valid_at(bytes, at) {
                        return 1;
                    }
                }
            }
            usize::from(assignment_valid_at(bytes, base))
        }
    })
}

pub(super) fn lower_forward_whitespace_record(
    plan: &AnchoredFieldValidatorCount,
    cx: &RegexCountContext<'_>,
) -> Option<TokenStream> {
    let AnchoredFieldValidatorCount::WhitespaceRecord {
        whitespace,
        fields,
        greedy_prefix: false,
        trailing_whitespace,
        end_anchor,
    } = plan
    else {
        return None;
    };
    if cx.opts.bytes
        || fields
            .iter()
            .any(|field| matches!(field, AnchoredWhitespaceFieldPlan::Literal(_)))
        || (*trailing_whitespace
            && matches!(fields.last(), Some(AnchoredWhitespaceFieldPlan::DotTail(_))))
    {
        return None;
    }

    let rt = &cx.opts.runtime_path;
    let mut helpers = Vec::new();
    let mut run_end = |class: &CharClass, name: Ident| {
        let members = byte_class(class, UpperRole::Member, false);
        let test = cx.emitter.class_test(class, &quote! { ch });
        helpers.push(quote! {
            #[inline]
            fn #name(bytes: &[u8], mut at: usize) -> usize {
                static MEMBERS: #rt::ByteClass = #rt::ByteClass::new(#members);
                loop {
                    at = MEMBERS.run_end(bytes, at, bytes.len());
                    if at == bytes.len() || bytes[at] < 128 {
                        return at;
                    }
                    let (ch, width) = #rt::decode_char(bytes, at);
                    if !(#test) {
                        return at;
                    }
                    at += width;
                }
            }
        });
        name
    };
    let space_end = run_end(whitespace, format_ident!("record_space_end"));
    let whitespace_test = cx.emitter.class_test(whitespace, &quote! { ch });
    let mut steps = Vec::new();
    for (index, field) in fields.iter().enumerate() {
        let field_end = match field {
            AnchoredWhitespaceFieldPlan::Run(class) => {
                let scan = run_end(class, format_ident!("record_run_{index}"));
                quote! { at = #scan(bytes, at); }
            }
            AnchoredWhitespaceFieldPlan::DotTail(excluded) => {
                let excluded = Literal::u8_unsuffixed(*excluded);
                quote! {
                    if #rt::scan_to(bytes, at, &[#excluded]) != bytes.len() {
                        return 0;
                    }
                    at = bytes.len();
                }
            }
            AnchoredWhitespaceFieldPlan::Literal(_) => unreachable!(),
        };
        let separator = match fields.get(index + 1) {
            Some(AnchoredWhitespaceFieldPlan::DotTail(_)) => quote! {
                if at == bytes.len() {
                    return 0;
                }
                let (ch, width) = #rt::decode_char(bytes, at);
                if !(#whitespace_test) {
                    return 0;
                }
                at += width;
            },
            Some(_) => quote! {
                let separator_start = at;
                at = #space_end(bytes, at);
                if at == separator_start {
                    return 0;
                }
            },
            None => TokenStream::new(),
        };
        steps.push(quote! {
            let field_start = at;
            #field_end
            if at == field_start {
                return 0;
            }
            #separator
        });
    }
    let trim_terminator = if matches!(end_anchor, AnchorKind::EndZ) {
        let terminator = Literal::u8_unsuffixed(cx.opts.line_terminator);
        quote! {
            let bytes = if bytes.last() == Some(&#terminator) {
                &bytes[..bytes.len() - 1]
            } else {
                bytes
            };
        }
    } else {
        TokenStream::new()
    };
    let trailing = trailing_whitespace.then(|| quote! { at = #space_end(bytes, at); });
    Some(quote! {
        #(#helpers)*

        #[inline(never)]
        fn count_forward_record(bytes: &[u8]) -> usize {
            #trim_terminator
            let mut at = #space_end(bytes, 0);
            #(#steps)*
            #trailing
            usize::from(at == bytes.len())
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            count_forward_record(bytes)
        }
    })
}

pub(super) fn lower_anchored_field_validator(
    plan: AnchoredFieldValidatorCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    if let Some(lowered) = lower_ascii_optional_assignment(&plan, cx) {
        return lowered;
    }
    if let Some(lowered) = lower_forward_whitespace_record(&plan, cx) {
        return lowered;
    }
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    match plan {
        AnchoredFieldValidatorCount::IdentifierList {
            first,
            rest,
            whitespace,
            separator,
            keyword,
            end_anchor,
        } => {
            let first = em.class_test(&first, &quote! { ch });
            let rest = em.class_test(&rest, &quote! { ch });
            let whitespace = em.class_test(&whitespace, &quote! { ch });
            let separator = Literal::u8_unsuffixed(separator);
            let keyword = Literal::byte_string(keyword.as_bytes());
            let end_z = matches!(end_anchor, AnchorKind::EndZ);
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_anchored_identifier_list(
                        bytes,
                        #separator,
                        #keyword,
                        #end_z,
                        #terminator,
                        |ch| #first,
                        |ch| #rest,
                        |ch| #whitespace,
                    )
                }
            }
        }
        AnchoredFieldValidatorCount::OptionalAssignment {
            whitespace,
            optional_prefix,
            optional_marker,
            quotes,
            first,
            rest,
            separators,
            end_anchor,
        } => {
            let whitespace = em.class_test(&whitespace, &quote! { ch });
            let first = em.class_test(&first, &quote! { ch });
            let rest = em.class_test(&rest, &quote! { ch });
            let optional_prefix = Literal::byte_string(optional_prefix.as_bytes());
            let optional_marker = Literal::byte_string(optional_marker.as_bytes());
            let quotes = Literal::byte_string(&quotes);
            let separators = separators.iter().map(|separator| {
                let separator = Literal::byte_string(separator.as_bytes());
                quote! { #separator as &[u8] }
            });
            let end_z = matches!(end_anchor, AnchorKind::EndZ);
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_anchored_optional_assignment(
                        bytes,
                        #optional_prefix,
                        #optional_marker,
                        #quotes,
                        &[#(#separators),*],
                        #end_z,
                        #terminator,
                        |ch| #first,
                        |ch| #rest,
                        |ch| #whitespace,
                    )
                }
            }
        }
        AnchoredFieldValidatorCount::WhitespaceRecord {
            whitespace,
            fields,
            greedy_prefix,
            trailing_whitespace,
            end_anchor,
        } => {
            let whitespace = em.class_test(&whitespace, &quote! { ch });
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            let prefix = if greedy_prefix
                && fields.len() > 1
                && opts.heuristics
                && !opts.bytes
                && !opts.right_to_left
                && opts.forced_backend.is_none()
                && opts.forced_operation.is_none()
                && opts.line_terminator.is_ascii()
            {
                match fields.first() {
                    Some(AnchoredWhitespaceFieldPlan::Literal(literal)) => literal
                        .as_bytes()
                        .windows(2)
                        .enumerate()
                        .min_by_key(|(_, pair)| byte_rank(pair[0]))
                        .map(|(offset, pair)| {
                            let first = Literal::u8_unsuffixed(pair[0]);
                            let second = Literal::u8_unsuffixed(pair[1]);
                            let width = literal.len();
                            let literal = Literal::byte_string(literal.as_bytes());
                            quote! {
                                #[inline(never)]
                                fn record_prefix_possible(bytes: &[u8]) -> bool {
                                    if bytes.is_empty() {
                                        return false;
                                    }
                                    let (ch, _) = #rt::decode_char(bytes, 0);
                                    if #whitespace {
                                        return true;
                                    }
                                    let prefix = &bytes[..bytes.len().min(128)];
                                    let latest_start = match #rt::find_byte_set(prefix, 0, &[#terminator]) {
                                        Some(line_end) if line_end + 1 < bytes.len() => {
                                            let (ch, _) = #rt::decode_char(bytes, line_end + 1);
                                            if #whitespace {
                                                return true;
                                            }
                                            line_end + 1
                                        }
                                        _ => bytes.len(),
                                    };
                                    static PREFIXES: #rt::OnceLock<#rt::FixedByteSetScanner<1>> =
                                        #rt::OnceLock::new();
                                    let set = PREFIXES.get_or_init(|| {
                                        #rt::FixedByteSetScanner::new_with_required_seconds(
                                            [#first], [#second],
                                        )
                                    });
                                    let limit = bytes.len().min(latest_start.saturating_add(#width));
                                    let mut matches = set.matches(&bytes[..limit]);
                                    while let Some((base, mut mask)) = matches.next_window() {
                                        while mask != 0 {
                                            let probe = base + mask.trailing_zeros() as usize;
                                            if let Some(start) = probe.checked_sub(#offset) {
                                                let end = start + #width;
                                                if start > 0 && start <= latest_start && end < bytes.len()
                                                    && bytes[start..].starts_with(#literal)
                                                {
                                                    let before = #rt::prev_char_boundary(bytes, start);
                                                    let (ch, _) = #rt::decode_char(bytes, before);
                                                    if #whitespace {
                                                        let (ch, _) = #rt::decode_char(bytes, end);
                                                        if #whitespace {
                                                            return true;
                                                        }
                                                    }
                                                }
                                            }
                                            mask &= mask - 1;
                                        }
                                    }
                                    false
                                }
                            }
                        }),
                    _ => None,
                }
            } else {
                None
            };
            let prefix_guard = prefix.as_ref().map(|_| {
                quote! {
                    if bytes.first().is_some_and(|&first| first > b' ')
                        && !record_prefix_possible(bytes)
                    {
                        return 0;
                    }
                }
            });
            let fields = fields.iter().map(|field| match field {
                AnchoredWhitespaceFieldPlan::Literal(literal) => {
                    let literal = Literal::byte_string(literal.as_bytes());
                    quote! { #rt::AnchoredWhitespaceField::Literal(#literal) }
                }
                AnchoredWhitespaceFieldPlan::Run(class) => {
                    let test = em.class_test(class, &quote! { ch });
                    quote! {
                        #rt::AnchoredWhitespaceField::Run(
                            (|ch| #test) as fn(char) -> bool
                        )
                    }
                }
                AnchoredWhitespaceFieldPlan::DotTail(excluded) => {
                    let excluded = Literal::u8_unsuffixed(*excluded);
                    quote! { #rt::AnchoredWhitespaceField::DotTail(#excluded) }
                }
            });
            let end_z = matches!(end_anchor, AnchorKind::EndZ);
            quote! {
                #prefix
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #prefix_guard
                    #rt::count_anchored_whitespace_record(
                        bytes,
                        &[#(#fields),*],
                        #greedy_prefix,
                        #trailing_whitespace,
                        #end_z,
                        #terminator,
                        (|ch| #whitespace) as fn(char) -> bool,
                    )
                }
            }
        }
    }
}

pub(super) fn lower_anchored(plan: AnchoredCount, cx: &RegexCountContext<'_>) -> TokenStream {
    lower_anchored_with_entry(&plan, cx, &quote! { run_from })
}

/// Compiles a DFA for `root` after rewriting `EndZ`/`EndZAny` to `AnchorKind::End`,
/// falling back to `ascii_projection` when Unicode classes exceed the direct DFA
/// budget. Returns `(dfa, quit_non_ascii, rewritten_ast)`.
pub(super) fn compile_end_z_rewritten_dfa(
    root: &Node,
    opts: &EmitContext,
    forward_only: bool,
) -> Option<(CompiledDfa, bool, Node)> {
    if !opts.heuristics
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return None;
    }
    if has_large_bounded_general_loop(root)
        && bounded_match_bytes(root).is_some()
        && matches!(opts.cps_bound(root), CpsWorkBound::Polynomial { .. })
    {
        return None;
    }
    let compile_root = opts.programs.root().unwrap_or(root);
    let rewritten = replace_end_z_with_end(compile_root);
    let compile_fn = if forward_only {
        crate::dfa::compile_forward_only
    } else {
        crate::dfa::compile
    };
    if let Ok(dfa) = compile_fn(&rewritten, opts.line_terminator, opts.bytes) {
        let quit = dfa.quit_non_ascii;
        return Some((dfa, quit, rewritten));
    }
    if !opts.bytes {
        let projected = super::ascii_projection(&rewritten)?;
        if let Ok(dfa) = compile_fn(&projected, opts.line_terminator, false) {
            return Some((dfa, true, rewritten));
        }
    }
    None
}

/// Emits an expression returning `Option<usize>` for the unique pre-EOF
/// position `cut < bytes.len()` where `kind` (`EndZ` or `EndZAny`) matches.
pub(super) fn emit_end_z_cut_expr(
    kind: AnchorKind,
    terminator: u8,
    rt: &TokenStream,
) -> TokenStream {
    match kind {
        AnchorKind::EndZ => {
            let term = Literal::u8_unsuffixed(terminator);
            quote! {
                if bytes.last() == ::core::option::Option::Some(&#term) {
                    ::core::option::Option::Some(bytes.len() - 1)
                } else {
                    ::core::option::Option::None
                }
            }
        }
        AnchorKind::EndZAny(set) => {
            let chars: Vec<Literal> = set.iter().map(|&ch| Literal::character(ch)).collect();
            quote! {
                {
                    let len = bytes.len();
                    let mut cut = ::core::option::Option::None;
                    let mut width = 1usize;
                    while width <= 3 {
                        if let ::core::option::Option::Some(pos) = len.checked_sub(width)
                            && #rt::is_end_z_any(bytes, pos, &[#(#chars),*])
                        {
                            cut = ::core::option::Option::Some(pos);
                            break;
                        }
                        width += 1;
                    }
                    cut
                }
            }
        }
        _ => quote! { ::core::option::Option::None },
    }
}

/// Emits a boolean expression checking whether evaluating the `AnchorKind::End`
/// rewrite on `&bytes[..cut]` is semantically identical to matching `root`
/// ending at `cut` on `bytes`.
pub(super) fn emit_end_z_cut_safe_expr(
    root: &Node,
    kind: AnchorKind,
    terminator: u8,
) -> TokenStream {
    if contains_anchor_end(root) || contains_bol_not_at_end(root) {
        return quote! { false };
    }
    let mut checks = Vec::new();
    if contains_python_not_word_boundary(root) {
        checks.push(quote! { cut > 0 });
    }
    if matches!(kind, AnchorKind::EndZAny(_)) && contains_eol_anchor(root) {
        let term = Literal::u8_unsuffixed(terminator);
        checks.push(quote! { bytes[cut] == #term });
    }
    if checks.is_empty() {
        quote! { true }
    } else {
        quote! { #(#checks)&&* }
    }
}

/// Emits a support table/walk and a `slice: &[u8] -> Option<bool>` evaluator for
/// a forward `EndZ`-rewritten DFA.
pub(super) fn emit_end_z_slice_eval(
    dfa: &CompiledDfa,
    quit: bool,
    rewritten: &Node,
    opts: &EmitContext,
) -> (TokenStream, TokenStream) {
    let rt = &opts.runtime_path;
    let terminator = Literal::u8_unsuffixed(dfa.terminator);
    let projector = quit
        .then(|| super::count::unicode_projection::UnicodeCountProjection::analyze(rewritten, opts))
        .flatten()
        .and_then(|plan| plan.projector("single_count_project", rt));
    if quit
        && let Some(walk) =
            super::quit_existence::emit(&dfa.forward, "single_count", false, projector.as_ref(), rt)
    {
        return (walk, quote! { single_count_exists });
    }
    if quit {
        let table = emit_table(
            &dfa.forward,
            "SINGLE_COUNT_F",
            true,
            dfa.start_literals.as_ref(),
            rt,
            &quote! {},
        );
        let eval = quote! {
            |slice: &[u8]| match single_count_f_find_any_end(slice, 0, #terminator) {
                #rt::DfaOutcome::Found(_) => ::core::option::Option::Some(true),
                #rt::DfaOutcome::NoMatch => ::core::option::Option::Some(false),
                #rt::DfaOutcome::Quit => ::core::option::Option::None,
            }
        };
        (table, eval)
    } else {
        let table = emit_table(
            &dfa.forward,
            "SINGLE_COUNT_F",
            false,
            dfa.start_literals.as_ref(),
            rt,
            &quote! {},
        );
        let eval = quote! {
            |slice: &[u8]| ::core::option::Option::Some(single_count_f_is_match(
                slice,
                0,
                #terminator,
            ))
        };
        (table, eval)
    }
}

#[expect(
    clippy::type_complexity,
    reason = "this private tuple bundles the dependent components of one generated plan or scanner"
)]
/// One-shot forward DFA count for start-anchored patterns containing `EndZ` or
/// `EndZAny` (`^...$`, `^\s*(\n|$)`).
pub(super) fn single_result_end_z_count_dfa(
    cx: &RegexCountContext<'_>,
    entry: &TokenStream,
) -> Option<(TokenStream, TokenStream, Option<(TokenStream, TokenStream)>)> {
    let root = cx.reverse_count_root;
    let end_z_kind = end_z_flavor(root)?;
    let (dfa, quit, rewritten) = compile_end_z_rewritten_dfa(root, cx.opts, true)?;
    let rt = &cx.opts.runtime_path;
    let (support, eval) = emit_end_z_slice_eval(&dfa, quit, &rewritten, cx.opts);
    let cut_expr = emit_end_z_cut_expr(end_z_kind, dfa.terminator, rt);
    let tail_only = end_anchor_kind(root) == Some(end_z_kind)
        && end_z_flavor(&end_anchor_to_end(root)).is_none();
    let matched = if tail_only {
        let cut_safe = emit_end_z_cut_safe_expr(root, end_z_kind, dfa.terminator);
        quote! {
            {
                let eval = #eval;
                let at_end = eval(bytes);
                if at_end == ::core::option::Option::Some(true) {
                    true
                } else if let ::core::option::Option::Some(cut) = #cut_expr {
                    let at_cut = if #cut_safe {
                        eval(&bytes[..cut])
                    } else {
                        ::core::option::Option::None
                    };
                    if at_cut == ::core::option::Option::Some(true) {
                        true
                    } else if at_end == ::core::option::Option::Some(false)
                        && at_cut == ::core::option::Option::Some(false)
                    {
                        false
                    } else {
                        #entry(bytes, 0).is_some()
                    }
                } else {
                    at_end.unwrap_or_else(|| #entry(bytes, 0).is_some())
                }
            }
        }
    } else {
        quote! {
            {
                let eval = #eval;
                let at_end = eval(bytes);
                if at_end == ::core::option::Option::Some(true) {
                    true
                } else if (#cut_expr).is_some() {
                    #entry(bytes, 0).is_some()
                } else {
                    at_end.unwrap_or_else(|| #entry(bytes, 0).is_some())
                }
            }
        }
    };
    Some((support, matched, None))
}

#[expect(
    clippy::type_complexity,
    reason = "this private tuple bundles the dependent components of one generated plan or scanner"
)]
pub(super) fn single_result_count_dfa(
    cx: &RegexCountContext<'_>,
    from_end: bool,
    entry: &TokenStream,
) -> Option<(TokenStream, TokenStream, Option<(TokenStream, TokenStream)>)> {
    let opts = cx.opts;
    if !opts.heuristics || opts.right_to_left {
        return None;
    }
    // Keep proven finite counted loops compact instead of expanding a second
    // matcher into a table with one state per repetition.
    if opts.dfa.is_none()
        && has_large_bounded_general_loop(cx.reverse_count_root)
        && bounded_match_bytes(cx.reverse_count_root).is_some()
        && matches!(
            opts.cps_bound(cx.reverse_count_root),
            CpsWorkBound::Polynomial { .. }
        )
    {
        return None;
    }
    let (dfa, quit) = match opts
        .dfa
        .as_deref()
        .or_else(|| opts.operation_dfa_program(from_end))
    {
        Some(dfa) => (dfa, dfa.quit_non_ascii),
        // Exact on ASCII subjects only, so every other subject quits to `entry`.
        None if !opts.bytes && opts.forced_backend.is_none() && opts.forced_operation.is_none() => {
            match opts.programs.ascii_dfa() {
                Some(dfa) => (dfa, true),
                None if !from_end => return single_result_end_z_count_dfa(cx, entry),
                None => return None,
            }
        }
        None if !from_end => return single_result_end_z_count_dfa(cx, entry),
        None => return None,
    };
    let rt = &opts.runtime_path;
    let terminator = Literal::u8_unsuffixed(dfa.terminator);
    let reverse = from_end && end_anchor_kind(cx.reverse_count_root) == Some(AnchorKind::End);
    let projector = (quit && !reverse)
        .then(|| {
            super::count::unicode_projection::UnicodeCountProjection::analyze(
                cx.reverse_count_root,
                opts,
            )
        })
        .flatten()
        .and_then(|plan| plan.projector("single_count_project", rt));
    if quit
        && let Some(walk) = super::quit_existence::emit(
            if reverse { &dfa.reverse } else { &dfa.forward },
            "single_count",
            reverse,
            projector.as_ref(),
            rt,
        )
    {
        let matched =
            quote! { single_count_exists(bytes).unwrap_or_else(|| #entry(bytes, 0).is_some()) };
        let probe = (!reverse).then(|| {
            (
                quote! {
                    {
                        let _ = &mut cursor;
                        single_count_probe(bytes, budget)
                    }
                },
                matched.clone(),
            )
        });
        return Some((walk, matched, probe));
    }
    let quit_to_entry = |walk: TokenStream| {
        quote! {
            match #walk {
                #rt::DfaOutcome::Found(_) => true,
                #rt::DfaOutcome::NoMatch => false,
                #rt::DfaOutcome::Quit => #entry(bytes, 0).is_some(),
            }
        }
    };
    // The probe stores where it stopped in `cursor`, and the walk after the
    // guards goes on from there rather than read those bytes again.
    let probe = quote! {
        match single_count_f_probe_end(bytes, 0, #terminator, budget, &mut cursor) {
            #rt::DfaOutcome::Found(_) => ::core::option::Option::Some(true),
            #rt::DfaOutcome::NoMatch => ::core::option::Option::Some(false),
            #rt::DfaOutcome::Quit => ::core::option::Option::None,
        }
    };
    let resumed = quote! { single_count_f_resume_any_end(bytes, cursor, #terminator) };
    Some(if reverse {
        (
            emit_table(&dfa.reverse, "SINGLE_COUNT_R", quit, None, rt, &quote! {}),
            quit_to_entry(quote! {
                #rt::dfa_find_any_start(
                    &single_count_r_tables(), bytes, bytes.len(), 0, #terminator,
                )
            }),
            None,
        )
    } else if quit {
        (
            emit_table(
                &dfa.forward,
                "SINGLE_COUNT_F",
                true,
                dfa.start_literals.as_ref(),
                rt,
                &quote! {},
            ),
            quit_to_entry(quote! { single_count_f_find_any_end(bytes, 0, #terminator) }),
            Some((probe, quit_to_entry(resumed))),
        )
    } else {
        (
            emit_table(
                &dfa.forward,
                "SINGLE_COUNT_F",
                false,
                dfa.start_literals.as_ref(),
                rt,
                &quote! {},
            ),
            quote! { single_count_f_is_match(bytes, 0, #terminator) },
            Some((
                probe,
                quote! { ::core::matches!(#resumed, #rt::DfaOutcome::Found(_)) },
            )),
        )
    })
}

pub(super) fn anchored_class_byte_unicode_count(
    root: &Node,
    cx: &RegexCountContext<'_>,
) -> Option<(TokenStream, Ident, Ident)> {
    if cx.opts.bytes || cx.opts.forced_backend.is_some() || cx.opts.forced_operation.is_some() {
        return None;
    }
    let Node::Concatenate(nodes) = root else {
        return None;
    };
    let [
        Node::Anchor(AnchorKind::Beginning),
        Node::SingleLoop {
            unit: SingleUnit::Set(class),
            min: minimum,
            max: INFINITE,
            kind,
        },
        Node::One(marker),
    ] = nodes.as_slice()
    else {
        return None;
    };
    if !marker.is_ascii() || class.has_ops() {
        return None;
    }
    let disjoint_minimum = *minimum >= 2
        && matches!(kind, LoopKind::Greedy | LoopKind::Atomic)
        && !class.contains(*marker)
        && !class_matches_no_non_ascii(class);
    let overlapping_nonspace = *minimum == 1
        && matches!(kind, LoopKind::Greedy)
        && class.contains(*marker)
        && matches!(
            (class.negated, class.items.as_slice()),
            (
                true,
                [ClassItem::Builtin(Builtin::Space | Builtin::PythonSpace)]
            ) | (
                false,
                [ClassItem::Builtin(
                    Builtin::NotSpace | Builtin::PythonNotSpace
                )]
            )
        );
    if !disjoint_minimum && !overlapping_nonspace {
        return None;
    }
    let ascii = (0u8..128).fold(0u128, |mask, byte| {
        mask | (u128::from(byte != *marker as u8 && class.contains(byte as char)) << byte)
    });
    let ascii = Literal::u128_suffixed(ascii);
    let upper = Literal::u128_suffixed(utf8_upper_bytes(class, UpperRole::Member));
    let marker = Literal::u8_unsuffixed(*marker as u8);
    let test = cx.emitter.class_test(class, &quote! { ch });
    let rt = &cx.opts.runtime_path;
    let unicode_fn = Ident::new(
        if disjoint_minimum {
            "count_disjoint_prefix_unicode"
        } else {
            "count_nonspace_prefix_unicode"
        },
        Span::call_site(),
    );
    let ascii_fn = Ident::new(
        if disjoint_minimum {
            "count_disjoint_prefix_ascii"
        } else {
            "count_nonspace_prefix_ascii"
        },
        Span::call_site(),
    );
    let matched = if disjoint_minimum {
        let minimum = Literal::usize_unsuffixed(*minimum as usize);
        quote! {
            usize::from(
                bytes[..at].iter()
                    .filter(|byte| **byte & 0xC0 != 0x80)
                    .take(#minimum)
                    .count() == #minimum
            )
        }
    } else {
        quote! { 1 }
    };
    let first_guard = disjoint_minimum.then(|| {
        quote! {
            if !SKIP.contains(bytes[0]) {
                let (ch, width) = #rt::decode_char(bytes, 0);
                if !(#test) {
                    return 0;
                }
                at = width;
            }
        }
    });
    let support = quote! {
        #[inline(never)]
        fn #unicode_fn(bytes: &[u8]) -> usize {
            static SKIP: #rt::ByteClass = #rt::ByteClass::new(#ascii, #upper);
            let mut at = 0usize;
            #first_guard
            loop {
                at = SKIP.run_end(bytes, at, bytes.len());
                if at == bytes.len() {
                    return 0;
                }
                let byte = bytes[at];
                if byte == #marker {
                    return #matched;
                }
                if byte.is_ascii() {
                    return 0;
                }
                let (ch, width) = #rt::decode_char(bytes, at);
                if !(#test) {
                    return 0;
                }
                at += width;
            }
        }
    };
    Some((support, unicode_fn, ascii_fn))
}

fn start_anchored_haystack_clamp(root: &Node, opts: &EmitContext) -> TokenStream {
    fn scan_anchors(node: &Node, has_boundary: &mut bool) -> bool {
        match node {
            Node::Anchor(AnchorKind::Beginning | AnchorKind::Bol | AnchorKind::Start) => true,
            Node::Boundary(_) => {
                *has_boundary = true;
                true
            }
            Node::Concatenate(children) | Node::Alternate(children) => children
                .iter()
                .all(|child| scan_anchors(child, has_boundary)),
            Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
                scan_anchors(child, has_boundary)
            }
            Node::Empty
            | Node::Nothing
            | Node::One(_)
            | Node::Notone(_)
            | Node::Set(_)
            | Node::Multi(_)
            | Node::SingleLoop { .. }
            | Node::MatchStartReset => true,
            _ => false,
        }
    }
    if !opts.heuristics || opts.right_to_left || !anchored_to_start(root) {
        return TokenStream::new();
    }
    let (_, max_chars) = root.width();
    if max_chars == INFINITE || max_chars == 0 {
        return TokenStream::new();
    }
    let mut has_boundary = false;
    if !scan_anchors(root, &mut has_boundary) {
        return TokenStream::new();
    }
    let slack = usize::from(has_boundary);
    let max_ascii = (max_chars as usize).saturating_add(slack);
    if opts.bytes {
        let limit = Literal::usize_unsuffixed(max_ascii);
        return quote! {
            let bytes = if bytes.len() > #limit { &bytes[..#limit] } else { bytes };
        };
    }
    let rt = &opts.runtime_path;
    let max_utf8 = max_ascii.saturating_mul(4);
    let limit_ascii = Literal::usize_unsuffixed(max_ascii);
    let limit_utf8 = Literal::usize_unsuffixed(max_utf8);
    quote! {
        let bytes = if bytes.len() > #limit_ascii && #rt::is_ascii(&bytes[..#limit_ascii]) {
            &bytes[..#limit_ascii]
        } else if bytes.len() > #limit_utf8 {
            let mut end = #limit_utf8;
            while end < bytes.len() && (bytes[end] & 0xC0) == 0x80 {
                end += 1;
            }
            &bytes[..end]
        } else {
            bytes
        };
    }
}

pub(super) fn lower_anchored_with_entry(
    plan: &AnchoredCount,
    cx: &RegexCountContext<'_>,
    entry: &TokenStream,
) -> TokenStream {
    let end_class_count_guard = cx.end_class_count_guard;
    let anchored_prefix_count_guard = cx.anchored_prefix_count_guard;
    let end_suffix_count_guard = cx.end_suffix_count_guard;
    let terminal_guard = end_count_terminal_guard(cx);
    let haystack_clamp = start_anchored_haystack_clamp(cx.reverse_count_root, cx.opts);
    let single_count_dfa = single_result_count_dfa(cx, false, entry);
    let unicode_prefix = single_count_dfa
        .as_ref()
        .and_then(|_| anchored_class_byte_unicode_count(cx.reverse_count_root, cx));
    let broad_prefix_probe = if single_count_dfa.is_some() {
        anchored_prefix_count_probe(cx.reverse_count_root, cx.opts)
    } else {
        TokenStream::new()
    };
    // Let a fixed-prefix table reject locally rather than scan global contents first.
    let required_count_guard = (single_count_dfa.is_none()
        || has_leading_unbounded_run(cx.reverse_count_root))
    .then_some(cx.required_count_guard);
    let whole_ascii_count_guard = if cx.opts.heuristics && required_count_guard.is_none() {
        emit_whole_ascii_count_guard(cx.reverse_count_root, &cx.opts.runtime_path)
    } else {
        TokenStream::new()
    };
    // A single-result counter needs existence, not an extent or capture replay.
    let (support, matched, probe) = single_count_dfa.unwrap_or_else(|| {
        if cx.opts.heuristics
            && cx.opts.forced_backend.is_none()
            && cx.opts.forced_operation.is_none()
            && !cx.opts.right_to_left
            && !cx.opts.bytes
            && let Some(lazy) = cx.opts.programs.lazy_forward()
        {
            let rt = &cx.opts.runtime_path;
            let terminator = Literal::u8_unsuffixed(cx.opts.line_terminator);
            let forward =
                super::super::lazydfa::emit_lazy_native_program(&lazy.program, &lazy.classes, rt);
            (
                quote! {
                    mod anchored_lazy_count_f {
                        #forward
                    }
                },
                quote! {
                    match #rt::helpers::native_lazy_find_end(
                        &anchored_lazy_count_f::dir(),
                        bytes,
                        0,
                        #terminator,
                    ) {
                        #rt::LazyOutcome::Found(_) => true,
                        #rt::LazyOutcome::NoMatch => false,
                        #rt::LazyOutcome::Quit => #entry(bytes, 0).is_some(),
                    }
                },
                None,
            )
        } else {
            (
                TokenStream::new(),
                quote! { #entry(bytes, 0).is_some() },
                None,
            )
        }
    });
    // A short walk from the anchor often settles the answer before the
    // required guard scans the whole haystack, and settles any short one. A
    // guard of byte scans that end at a stop byte costs less than the walk.
    let forward_probe = probe
        .filter(|_| {
            !cx.required_count_guard_bounded
                && required_count_guard.is_some_and(|guard| !guard.is_empty())
        })
        .map(|(probe, resumed)| {
            let min_budget = Literal::usize_unsuffixed(FORWARD_PROBE_MIN_BUDGET);
            let max_budget = Literal::usize_unsuffixed(REVERSE_PROBE_MAX_BUDGET);
            let rt = &cx.opts.runtime_path;
            (
                quote! {
                    let budget = (bytes.len() >> 6).clamp(#min_budget, #max_budget);
                    let mut cursor = #rt::helpers::DfaCursor::default();
                    if let ::core::option::Option::Some(found) = #probe {
                        return usize::from(found);
                    }
                },
                resumed,
            )
        });
    let (forward_probe, matched) = match forward_probe {
        Some((probe, resumed)) => (Some(probe), resumed),
        None => (None, matched),
    };
    let maximum_count_gate = plan
        .max_haystack_bytes
        .map(|max_len| {
            let max_len = Literal::usize_unsuffixed(max_len);
            quote! {
                if bytes.len() > #max_len {
                    return 0;
                }
            }
        })
        .unwrap_or_default();
    let body = quote! {
            if bytes.len() < MIN_LEN {
                return 0;
            }
            #maximum_count_gate
            #haystack_clamp
            #anchored_prefix_count_guard
            #end_suffix_count_guard
            #end_class_count_guard
            // The edge guards read a few bytes; the required guard scans the haystack.
            #terminal_guard
            #whole_ascii_count_guard
            #broad_prefix_probe
            #forward_probe
            #required_count_guard
            usize::from(#matched)
    };
    if let Some((unicode_prefix, unicode_fn, ascii_fn)) = unicode_prefix {
        quote! {
            #support
            #unicode_prefix

            #[inline(never)]
            fn #ascii_fn(bytes: &[u8]) -> usize {
                #body
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < 2 {
                    return 0;
                }
                if bytes[0].is_ascii() {
                    #ascii_fn(bytes)
                } else {
                    #unicode_fn(bytes)
                }
            }
        }
    } else {
        quote! {
            #support
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #body
            }
        }
    }
}

pub(super) fn lower_end_anchored(cx: &RegexCountContext<'_>) -> TokenStream {
    let opts = cx.opts;
    let root = cx.reverse_count_root;
    if opts.heuristics
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !opts.right_to_left
        && unconditionally_matches_at_end(root)
    {
        return quote! {
            #[inline]
            pub fn count(_bytes: &[u8]) -> usize {
                1
            }
        };
    }
    let single_count_dfa = single_result_count_dfa(cx, true, &quote! { run_from });
    // Only the original entry owns its end guards; the Boolean table does not.
    let guarded_forward_end = cx.guarded_forward_end && single_count_dfa.is_none();
    let bounded_end = (opts.heuristics && !opts.right_to_left && !requires_runtime_budget(root))
        .then(|| end_anchored_max_match_bytes(root, opts.bytes))
        .flatten();
    let (support, matched, _) = single_count_dfa.unwrap_or_else(|| {
        let call = if let Some(max) = bounded_end {
            let max = Literal::usize_unsuffixed(max);
            let align = (!opts.bytes).then(|| {
                quote! {
                    while start > 0 && bytes[start] & 0xC0 == 0x80 {
                        start -= 1;
                    }
                }
            });
            quote! {
                {
                    let mut start = bytes.len().saturating_sub(#max);
                    #align
                    run_from(bytes, start).is_some()
                }
            }
        } else {
            quote! { run_from(bytes, 0).is_some() }
        };
        (TokenStream::new(), call, None)
    });
    let end_class_count_guard = cx.end_class_count_guard;
    let required_count_guard = cx.required_count_guard;
    let end_suffix_count_guard = cx.end_suffix_count_guard;
    let terminal_guard = end_count_terminal_guard(cx);
    if guarded_forward_end {
        let long_required_guard = (!required_count_guard.is_empty()).then(|| {
            quote! {
                if bytes.len() > 64 {
                    #required_count_guard
                }
            }
        });
        return quote! {
            #support
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #end_suffix_count_guard
                #end_class_count_guard
                #terminal_guard
                #long_required_guard
                usize::from(#matched)
            }
        };
    }
    quote! {
        #support
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #end_suffix_count_guard
            #end_class_count_guard
            #terminal_guard
            #required_count_guard
            usize::from(#matched)
        }
    }
}

pub(super) fn lower_end_z_anchored(cx: &RegexCountContext<'_>) -> TokenStream {
    lower_end_z_anchored_with_entry(
        cx,
        quote! { |bytes, from| run_from(bytes, from).map(|(start, end, _)| (start, end)) },
    )
}

pub(super) fn lower_end_z_anchored_with_entry(
    cx: &RegexCountContext<'_>,
    span_runner: TokenStream,
) -> TokenStream {
    let root = cx.reverse_count_root;
    let opts = cx.opts;
    let rt = &opts.runtime_path;
    let utf8 = !opts.bytes;
    let bounded_end = (opts.heuristics && !opts.right_to_left && !requires_runtime_budget(root))
        .then(|| end_anchored_max_match_bytes(root, opts.bytes))
        .flatten();
    let end_z_kind = end_anchor_kind(root);
    let last_line_only = opts.heuristics
        && !opts.right_to_left
        && !requires_runtime_budget(root)
        && bounded_end.is_none()
        && matches!(end_z_kind, Some(AnchorKind::EndZ))
        && readable_ascii_mask(root).is_some_and(|mask| (mask >> opts.line_terminator) & 1 == 0);
    let fallback = if let Some(max) = bounded_end {
        let max = Literal::usize_unsuffixed(max);
        let align = (!opts.bytes).then(|| {
            quote! {
                while start > 0 && bytes[start] & 0xC0 == 0x80 {
                    start -= 1;
                }
            }
        });
        quote! {
            {
                let mut start = bytes.len().saturating_sub(#max);
                #align
                #rt::count_spans_from(bytes, start, #utf8, MIN_LEN, #span_runner)
            }
        }
    } else if last_line_only {
        let terminator = Literal::u8_suffixed(opts.line_terminator);
        quote! {
            {
                let start = if bytes.len() <= 1 {
                    0
                } else {
                    #rt::rfind_byte(#terminator, &bytes[..bytes.len() - 1]).map_or(0, |at| at + 1)
                };
                #rt::count_spans_from(bytes, start, #utf8, MIN_LEN, #span_runner)
            }
        }
    } else {
        quote! {
            #rt::count_spans(bytes, #utf8, MIN_LEN, #span_runner)
        }
    };
    let Some(end_z_kind) = end_z_kind else {
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #fallback
            }
        };
    };
    if opts.heuristics
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !opts.right_to_left
        && matches!(end_z_kind, AnchorKind::EndZ)
        && unconditionally_matches_at_end(root)
        && readable_ascii_mask(root).is_some_and(|mask| (mask >> opts.line_terminator) & 1 == 0)
    {
        let terminator = Literal::u8_suffixed(opts.line_terminator);
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                1 + usize::from(bytes.last() == ::core::option::Option::Some(&#terminator))
            }
        };
    }
    let Some((dfa, quit, _)) = compile_end_z_rewritten_dfa(root, opts, false) else {
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #fallback
            }
        };
    };
    let min_len_val = crate::reduce::min_length(root) as usize;
    let terminator = Literal::u8_suffixed(dfa.terminator);
    let cut_expr = emit_end_z_cut_expr(end_z_kind, dfa.terminator, rt);
    let cut_safe = emit_end_z_cut_safe_expr(root, end_z_kind, dfa.terminator);
    let end_suffix_count_guard = cx.end_suffix_count_guard;
    let end_class_count_guard = cx.end_class_count_guard;
    let required_count_guard = cx.required_count_guard;
    if min_len_val == 0 {
        let table = emit_table(&dfa.reverse, "END_Z_FLOOR_R", quit, None, rt, &quote! {});
        return quote! {
            #table
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #end_suffix_count_guard
                #end_class_count_guard
                #required_count_guard
                let tables = end_z_floor_r_tables();
                let len = bytes.len();
                let floor = if let ::core::option::Option::Some(cut) = #cut_expr {
                    let start_end = #rt::dfa_find_start_tail(&tables, bytes, len, #terminator);
                    let start_cut = if #cut_safe {
                        #rt::dfa_find_start_tail(&tables, &bytes[..cut], cut, #terminator)
                    } else {
                        #rt::DfaOutcome::Quit
                    };
                    match (start_end, start_cut) {
                        (#rt::DfaOutcome::NoMatch, #rt::DfaOutcome::NoMatch) => return 0,
                        (#rt::DfaOutcome::Found(a), #rt::DfaOutcome::Found(b)) => a.min(b),
                        (#rt::DfaOutcome::Found(a), #rt::DfaOutcome::NoMatch) => a,
                        (#rt::DfaOutcome::NoMatch, #rt::DfaOutcome::Found(b)) => b,
                        _ => return #fallback,
                    }
                } else {
                    match #rt::dfa_find_start_tail(&tables, bytes, len, #terminator) {
                        #rt::DfaOutcome::NoMatch => return 0,
                        #rt::DfaOutcome::Found(a) => a,
                        #rt::DfaOutcome::Quit => return #fallback,
                    }
                };
                #rt::count_spans_from(bytes, floor, #utf8, MIN_LEN, #span_runner)
            }
        };
    }
    let table = emit_table(&dfa.reverse, "SINGLE_COUNT_R", quit, None, rt, &quote! {});
    let min_len = Literal::usize_unsuffixed(min_len_val);
    quote! {
        #table
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #end_suffix_count_guard
            #end_class_count_guard
            #required_count_guard
            let tables = single_count_r_tables();
            let eval = |slice: &[u8]| match #rt::dfa_find_any_start_tail(
                &tables,
                slice,
                slice.len(),
                #terminator,
            ) {
                #rt::DfaOutcome::Found(_) => ::core::option::Option::Some(true),
                #rt::DfaOutcome::NoMatch => ::core::option::Option::Some(false),
                #rt::DfaOutcome::Quit => ::core::option::Option::None,
            };
            let len = bytes.len();
            if let ::core::option::Option::Some(cut) = #cut_expr {
                let at_end = eval(bytes);
                let cut_safe = #cut_safe;
                let at_cut = if cut_safe {
                    eval(&bytes[..cut])
                } else {
                    ::core::option::Option::None
                };
                match (at_end, at_cut) {
                    (::core::option::Option::Some(false), ::core::option::Option::Some(false)) => 0,
                    (::core::option::Option::Some(true), ::core::option::Option::Some(false))
                    | (::core::option::Option::Some(false), ::core::option::Option::Some(true)) => 1,
                    (::core::option::Option::Some(true), ::core::option::Option::Some(true))
                        if #min_len > len - cut =>
                    {
                        1
                    }
                    _ => {
                        let start_end = #rt::dfa_find_start_tail(
                            &tables,
                            bytes,
                            len,
                            #terminator,
                        );
                        let start_cut = if cut_safe {
                            #rt::dfa_find_start_tail(
                                &tables,
                                &bytes[..cut],
                                cut,
                                #terminator,
                            )
                        } else {
                            #rt::DfaOutcome::Quit
                        };
                        let floor = match (start_end, start_cut) {
                            (#rt::DfaOutcome::Found(a), #rt::DfaOutcome::Found(b)) => a.min(b),
                            (#rt::DfaOutcome::Found(a), #rt::DfaOutcome::NoMatch) => a,
                            (#rt::DfaOutcome::NoMatch, #rt::DfaOutcome::Found(b)) => b,
                            _ => 0,
                        };
                        #rt::count_spans_from(bytes, floor, #utf8, MIN_LEN, #span_runner)
                    }
                }
            } else {
                match eval(bytes) {
                    ::core::option::Option::Some(found) => usize::from(found),
                    ::core::option::Option::None => #fallback,
                }
            }
        }
    }
}

pub(super) fn end_count_terminal_guard(cx: &RegexCountContext<'_>) -> TokenStream {
    let terminal_boundary_guard = if cx.opts.bytes
        || cx.opts.right_to_left
        || !cx.opts.heuristics
        || end_anchor_kind(cx.reverse_count_root) != Some(AnchorKind::End)
    {
        TokenStream::new()
    } else {
        end_required_boundary(cx.reverse_count_root).map_or_else(TokenStream::new, |kind| {
            let test = boundary_test(
                kind,
                &quote! { bytes },
                &quote! { bytes.len() },
                &cx.opts.runtime_path,
            );
            quote! {
                if bytes.last().is_some_and(|byte| byte.is_ascii()) && !(#test) {
                    return 0;
                }
            }
        })
    };
    let terminal_class_guard = if cx.end_suffix_count_guard.is_empty() {
        end_terminal_class_guard(cx.reverse_count_root, cx.opts, quote! { return 0; })
    } else {
        TokenStream::new()
    };
    quote! {
        #terminal_boundary_guard
        #terminal_class_guard
    }
}
