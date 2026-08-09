//! Full `emit_regex_selected` assembly for the chosen backend plan.

use super::*;

/// Tie-breaker among ASCII punctuation bytes that share the same `BYTE_RANK`:
/// rare structural punctuation (e.g. `@`, `;`, `[`, `]`, `{`, `}`, `|`, `=`)
/// sorts before ubiquitous prose/path punctuation (`.`, `,`, `-`, `/`, `:`).
const fn punctuation_selectivity_tier(byte: u8) -> u8 {
    match byte {
        b'.' | b',' | b'-' | b'/' | b':' | b'(' | b')' | b'\'' | b'"' | b'_' => 2,
        b if b.is_ascii_punctuation() => 0,
        _ => 1,
    }
}

/// Inspect a generated suffix matcher token stream for
/// `pub fn count(bytes: &[u8])` and `pub fn is_match(bytes: &[u8])` without
/// stringifying the token stream.
fn suffix_token_exports(stream: &TokenStream) -> (bool, bool) {
    fn is_bytes_slice_params(group: &proc_macro2::Group) -> bool {
        if group.delimiter() != Delimiter::Parenthesis {
            return false;
        }
        let mut iter = group.stream().into_iter();
        let Some(TokenTree::Ident(arg)) = iter.next() else {
            return false;
        };
        if arg != "bytes" {
            return false;
        }
        let Some(TokenTree::Punct(colon)) = iter.next() else {
            return false;
        };
        if colon.as_char() != ':' {
            return false;
        }
        let Some(TokenTree::Punct(amp)) = iter.next() else {
            return false;
        };
        if amp.as_char() != '&' {
            return false;
        }
        let Some(TokenTree::Group(bracket)) = iter.next() else {
            return false;
        };
        if bracket.delimiter() != Delimiter::Bracket || iter.next().is_some() {
            return false;
        }
        let mut elem = bracket.stream().into_iter();
        matches!(elem.next(), Some(TokenTree::Ident(ty)) if ty == "u8") && elem.next().is_none()
    }

    fn scan(stream: TokenStream, has_count: &mut bool, has_is_match: &mut bool) {
        if *has_count && *has_is_match {
            return;
        }
        // State machine matching `pub` -> `fn` -> `count`|`is_match` -> `(bytes: &[u8])`.
        let mut state = 0u8;
        for tt in stream {
            match tt {
                TokenTree::Ident(id) => {
                    state = match state {
                        1 if id == "fn" => 2,
                        2 if id == "count" => 3,
                        2 if id == "is_match" => 4,
                        _ if id == "pub" => 1,
                        _ => 0,
                    };
                }
                TokenTree::Group(group) => {
                    if (state == 3 || state == 4) && is_bytes_slice_params(&group) {
                        if state == 3 {
                            *has_count = true;
                        } else {
                            *has_is_match = true;
                        }
                        if *has_count && *has_is_match {
                            return;
                        }
                    } else {
                        scan(group.stream(), has_count, has_is_match);
                        if *has_count && *has_is_match {
                            return;
                        }
                    }
                    state = 0;
                }
                _ => state = 0,
            }
        }
    }

    let mut has_count = false;
    let mut has_is_match = false;
    scan(stream.clone(), &mut has_count, &mut has_is_match);
    (has_count, has_is_match)
}

/// The complete selection, from forcing through the primary family portfolio
/// down to the general emitter this function's own body is, before
/// [`bounded_floor`] has had its say.
///
/// The specialized families are compared by [`emit_primary_portfolio`] rather
/// than tried in order here; what remains in this function is the general
/// lowering, which that portfolio offers as its lowest-ranked candidate and
/// which therefore runs exactly when no specialized family won.
///
/// `count_fn_out` is an output parameter, not a return value, so that the
/// early return above (a specialized family, with its own unrelated count
/// plan) does not have to name a third value it has nothing to contribute --
/// it simply leaves it untouched at its caller-supplied default of `None`.
/// Only the general lowering below builds a real [`CountPortfolio`], and it
/// sets this to that portfolio's own winning `pub fn count` tokens (or leaves
/// it `None` when the winner is [`RegexCountBody::Empty`], the generic
/// derivation). See [`emit_nfa`]'s `specialized_count` docs for why
/// [`bounded_floor`] wants it.
#[derive(Clone, Copy)]
pub(super) enum SelectedEmitMode {
    /// Emit the full module tokens and facts.
    Assemble,
    /// Compute full `CodegenFacts` (including CPS emission counts) without assembling module tokens.
    FactsOnly,
    /// Only the portable `count_fn_out` matters; CPS body and module tokens are discarded.
    CountOnly,
    /// Caller will immediately pass the result to `floor_or_dfa_rescue`, which
    /// unconditionally replaces an unbounded unforced CPS primary with the bounded floor.
    FloorCandidate { assemble: bool },
}

#[expect(
    clippy::type_complexity,
    reason = "this private tuple bundles the dependent components of one generated plan or scanner"
)]
pub(super) fn emit_regex_selected(
    root: &Node,
    opts: &EmitContext,
    tables: &DfaTableSource<'_>,
    count_fn_out: &mut Option<ReroutableCount>,
    retain_general: bool,
    retained_count: Option<&ReroutableCount>,
    mode: SelectedEmitMode,
) -> (TokenStream, CodegenFacts) {
    fn assertion_wrapped_alternation(node: &Node) -> Option<&[Node]> {
        match node {
            Node::Alternate(branches) => Some(branches),
            Node::Capture { child, .. } | Node::Atomic(child) => {
                assertion_wrapped_alternation(child)
            }
            Node::Concatenate(children) => {
                let mut consuming = children.iter().filter(|child| {
                    !matches!(child, Node::Empty | Node::Anchor(_) | Node::Boundary(_))
                });
                let child = consuming.next()?;
                consuming
                    .next()
                    .is_none()
                    .then(|| assertion_wrapped_alternation(child))
                    .flatten()
            }
            _ => None,
        }
    }

    // Forcing a Count family must leave primary selection independent. Route the
    // request into each Count portfolio without forcing the whole matcher.
    if let Some(forced) = opts.forced_backend
        && !matches!(forced, PlanBackend::CountKernel(_) | PlanBackend::Span)
    {
        return emit_forced_backend(forced, root, opts, tables);
    }
    // Compare every specialized family before lowering the winner.
    // The general emitter is the final candidate in the same portfolio.
    let primary = select_primary_family(root, opts, retain_general);
    let primary_complexity = primary.complexity;
    let primary_work = primary.work;
    let primary_candidate = primary.candidate;
    let primary_declines = match primary.body {
        // Lowered here, by the general emitter that is the rest of this
        // function; what it needs from the comparison is the record of what
        // it beat.
        PrimaryBody::General(branch_candidates) => (primary.declines, branch_candidates),
        body => {
            let assemble = matches!(
                mode,
                SelectedEmitMode::Assemble | SelectedEmitMode::FloorCandidate { assemble: true }
            );
            let mut general_count = None;
            if matches!(
                body,
                PrimaryBody::StaticCps
                    | PrimaryBody::OnePass
                    | PrimaryBody::Nfa
                    | PrimaryBody::Reverse
            ) {
                emit_regex_selected(
                    root,
                    opts,
                    tables,
                    &mut general_count,
                    true,
                    None,
                    SelectedEmitMode::CountOnly,
                );
            }
            let selected_count = if matches!(body, PrimaryBody::EagerDfa) {
                retained_count
            } else {
                general_count.as_ref().filter(|count| count.portable)
            };
            let lowered = lower_primary_family(
                body,
                primary.chosen,
                primary_complexity,
                primary_work,
                primary.declines,
                root,
                opts,
                tables,
                selected_count,
                assemble,
            );
            *count_fn_out = general_count;
            return lowered;
        }
    };
    let (primary_declines, branch_candidates) = primary_declines;
    let branch_candidate = branch_candidates.as_ref().map(|plan| {
        plan.candidate(
            opts.pattern_facts.requirements(opts.semantic_profile),
            opts.capture_count > 0,
            bounded_match_bytes(root),
        )
    });
    // A DFA has forgotten which path supplied a capture, but it has not
    // forgotten the whole-match span. For captured patterns it finds that span
    // first, then the ordinary emitted matcher runs once at the exact start to
    // recover groups. If the two ever disagree about the end, `run_from` falls
    // back to the ordinary search rather than returning a wrong answer.
    let neutral_for_count = (opts.heuristics
        && !opts.right_to_left
        && opts
            .forced_for(RegexOperation::Count)
            .or(opts.forced_backend)
            .is_none())
    .then(|| count_neutral_lazy_edges(root, opts.bytes))
    .flatten();
    let erased_for_count = neutral_for_count
        .as_ref()
        .or_else(|| (opts.capture_count > 0).then_some(root))
        .map(|root| flatten_erased(erase_captures(root)));
    let erased_required_facts = erased_for_count
        .as_ref()
        .map(|erased| RequiredFacts::analyze(erased, opts.bytes, opts.heuristics));
    let prefix_any_end_count = (opts.heuristics && !opts.right_to_left && !opts.bytes)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(prefix_any_end_count);
    let greedy_any_literal_count = (opts.heuristics && !opts.right_to_left && !opts.bytes)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(greedy_any_literal_count);
    let nullable_greedy_suffix_count =
        (opts.heuristics && opts.specialized_count && !opts.right_to_left && !opts.bytes)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(nullable_greedy_suffix_count);
    let unicode_nullable_greedy_suffix_count = (opts.heuristics
        && opts.specialized_count
        && !opts.right_to_left
        && !opts.bytes
        && opts.forced_for(RegexOperation::Count) != Some(PlanBackend::Dfa))
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(unicode_nullable_greedy_suffix_count);
    let guarded_nullable_greedy_suffix_count = (opts.heuristics
        && opts.specialized_count
        && !opts.right_to_left
        && !opts.bytes
        && opts
            .forced_for(RegexOperation::Count)
            .is_none_or(|backend| backend == PlanBackend::CountKernel(CountKernel::Record)))
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(guarded_nullable_greedy_suffix_count);
    let unit_fallback_greedy_suffix_count = (opts.heuristics
        && opts.specialized_count
        && !opts.right_to_left
        && !opts.bytes
        && opts.forced_for(RegexOperation::Count) != Some(PlanBackend::Dfa))
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(unit_fallback_greedy_suffix_count)
    .filter(|plan| {
        plan.start_boundary.is_none()
            || opts
                .forced_for(RegexOperation::Count)
                .is_none_or(|backend| backend == PlanBackend::CountKernel(CountKernel::Record))
    });
    let class_nullable_greedy_suffix_count = (opts.heuristics
        && opts.specialized_count
        && !opts.right_to_left
        && !opts.bytes
        && opts.forced_for(RegexOperation::Count) != Some(PlanBackend::Dfa))
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(class_nullable_greedy_suffix_count)
    .filter(|plan| {
        plan.start_boundary.is_none()
            || opts
                .forced_for(RegexOperation::Count)
                .is_none_or(|backend| backend == PlanBackend::CountKernel(CountKernel::Record))
    });
    let greedy_class_segment_count = (opts.heuristics
        && opts.specialized_count
        && !opts.right_to_left
        && !opts.bytes
        && opts
            .forced_for(RegexOperation::Count)
            .is_none_or(|backend| backend == PlanBackend::CountKernel(CountKernel::Record)))
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(greedy_class_segment_count);
    let greedy_negated_range_alternation_count = (opts.heuristics && !opts.right_to_left)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(greedy_negated_range_alternation_count);
    let bounded_ascii_letter_context_count = (opts.heuristics && !opts.right_to_left && opts.bytes)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(bounded_ascii_letter_context_count);
    let end_class_literal_count = (opts.heuristics && !opts.right_to_left && !opts.bytes)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(end_class_literal_count);
    let hybrid_dfa = opts
        .dfa
        .as_deref()
        .or_else(|| opts.operation_dfa())
        .filter(|_| prefix_any_end_count.is_none())
        .filter(|_| {
            opts.dfa_floor_rescue
                || dfa_beats_the_alternative(root, opts.bytes, &opts.required_facts)
                || (opts.capture_count == 0
                    && matches!(root, Node::Alternate(branches) if branches.len() >= 3))
                || ((1..=8).contains(&opts.capture_count)
                    && root.memo_safe()
                    && !anchored_to_start(root)
                    && end_anchor_kind(root).is_none()
                    && !is_line_spanning_lazy_match(root)
                    && line_record_count(erased_for_count.as_ref().map_or(root, |erased| erased))
                        .is_none()
                    && opts
                        .required_facts
                        .leading_literal()
                        .is_none_or(|literal| literal.len() < 2)
                    && opts
                        .required_facts
                        .trailing_literal
                        .as_ref()
                        .is_none_or(|literal| literal.len() < 2))
        });
    // Emitting the pattern twice is not free: at nine groups it grew the
    // Apache-log codegen case by 67%. Sixteen keeps ordinary structured
    // patterns on one matcher while covering the 89- and 97-slot rebar cases
    // where copying capture state consumed a material part of the runtime.
    let literal_span_matcher = opts.specialized_count
        && erased_required_facts.as_ref().is_some_and(|required| {
            required.pure_literals.as_ref().is_some_and(|literals| {
                literals.sequence.original.len() >= 2
                    && literals
                        .sequence
                        .original
                        .iter()
                        .all(|literal| !literal.is_empty())
            })
        });
    let boundary_literal_span_matcher = opts.specialized_count
        && erased_for_count
            .as_ref()
            .is_some_and(|erased| boundary_wrapped_literal_count(erased).is_some());
    let mut memo_nodes = FastHashSet::default();
    collect_memo_points(root, &mut memo_nodes);
    let simple_count_memo_free = memo_nodes.is_empty();
    let strong_count_prefilter = erased_required_facts.as_ref().is_some_and(|required| {
        let selected = required.selected.fact();
        required
            .leading_literal()
            .is_some_and(|literal| literal.len() >= 2)
            || required
                .trailing_literal
                .as_ref()
                .is_some_and(|literal| literal.len() >= 2)
            || matches!(selected.content, RequiredContent::Literal { bytes } if bytes >= 2)
            || matches!(
                selected.content,
                RequiredContent::LiteralSet { min_bytes, .. } if min_bytes >= 2
            )
            || (selected.direction == RequiredDirection::Reverse
                && selected.estimated_density <= 50)
    });
    let simple_count_span_matcher = opts.specialized_count
        && erased_for_count.as_ref().is_some_and(|erased| {
            (4..=8).contains(&opts.capture_count)
                && root.memo_safe()
                && (simple_count_memo_free
                    || strong_count_prefilter
                    || modified_keyword_count(root).is_some())
                && !anchored_to_start(root)
                && !node_nullable(erased)
        });
    let flatten_span_count = matches!(root, Node::Alternate(branches) if branches.len() >= 64);
    let shared_span_count = literal_span_matcher
        || boundary_literal_span_matcher
        || flatten_span_count
        || simple_count_span_matcher
        || (opts.heuristics
            && (opts.required_facts.trailing_literal.is_some()
                || !opts.required_facts.ascii_bytes.is_empty()
                || !opts.required_facts.classes.is_empty()));
    // The bodies a subroutine call runs, resolved from the tree once so that
    // both `emit_all` passes see the same map.
    let subroutines = collect_subroutines(root);
    // `\K` edits a capture slot, and the span-only matcher is compiled with no
    // capture slots at all -- it would report the unadjusted start. A subroutine
    // call is worse than that: `erase_captures` deletes the very groups it
    // names, so the copy would not even be the same language.
    let has_k_reset = has_match_start_reset(root);
    let k_reset = has_k_reset || !opts.specialized_count || bounded_class_sequence(root);
    let anchored_ascii_validator = (opts.heuristics && !opts.right_to_left && !has_k_reset)
        .then(|| anchored_ascii_validator(root))
        .flatten()
        .filter(|plan| {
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
                } if opts.line_terminator < 0x80
                    && mask & (1u128 << opts.line_terminator) != 0
            )
        });
    let anchored_ascii_validator_tokens = anchored_ascii_validator
        .as_ref()
        .map(|plan| emit_anchored_ascii_validator(plan, &opts.runtime_path, opts.line_terminator));
    let inner_assignment_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| inner_assignment_count(root))
            .flatten();
    let required_inner_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(required_inner_field_count);
    let deterministic_numeric_sequence_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset)
        .then_some(root)
        .and_then(|root| {
            deterministic_numeric_sequence_count(root).or_else(|| {
                if opts.semantic_profile.dialect != Dialect::Rust
                    || opts.forced_backend.is_some()
                    || opts.forced_operation.is_some()
                {
                    return None;
                }
                let erased = erased_for_count.as_ref()?;
                let Node::Concatenate(parts) = erased else {
                    return None;
                };
                if !parts.iter().all(|node| match node {
                    Node::One(_) | Node::Multi(_) => true,
                    Node::SingleLoop { kind, .. } => {
                        matches!(kind, LoopKind::Greedy | LoopKind::Atomic)
                    }
                    _ => false,
                }) {
                    return None;
                }
                let mut plan = deterministic_numeric_sequence_count(erased)?;
                let DeterministicNumericSequenceCount::Token {
                    prefix,
                    optional_prefix,
                    fields,
                    tail,
                    suffix,
                    end_anchor,
                    probe_required_context,
                    ..
                } = &mut plan
                else {
                    return None;
                };
                let admitted = prefix.len() == 1
                    && prefix.is_ascii()
                    && optional_prefix.is_empty()
                    && fields.len() == 2
                    && fields[1].separator.len() == 1
                    && fields[1].separator.is_ascii()
                    && fields.iter().all(|field| {
                        !field.group_optional && !field.separator_optional && !field.field_optional
                    })
                    && tail.is_none()
                    && suffix.is_empty()
                    && end_anchor.is_none();
                *probe_required_context = admitted;
                admitted.then_some(plan)
            })
        });
    let delimiter_line_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(delimiter_line_count);
    let required_class_delimited_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| required_class_delimited_count(root))
            .flatten();
    let mixed_gap_alternation_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && opts.capture_count == 0
        && !k_reset)
        .then(|| mixed_gap_alternation_count(root))
        .flatten();
    let modified_keyword_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| modified_keyword_count(root))
            .flatten();
    let direct_anchored_start_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset)
        .then_some(root)
        .and_then(direct_anchored_start_count)
        .filter(|plan| {
            !matches!(
                plan,
                DirectAnchoredStartCount::ClassKeywords { .. }
                    | DirectAnchoredStartCount::PrefixGapMarker { .. }
                    | DirectAnchoredStartCount::IdentifierList { .. }
                    | DirectAnchoredStartCount::PathFields { .. }
                    | DirectAnchoredStartCount::HeadedSegments { .. }
                    | DirectAnchoredStartCount::KeywordBoundary { .. }
                    | DirectAnchoredStartCount::SeparatedFields { .. }
                    | DirectAnchoredStartCount::DottedAssignment { .. }
                    | DirectAnchoredStartCount::DecimalUnit { .. }
                    | DirectAnchoredStartCount::DecimalFields { .. }
                    | DirectAnchoredStartCount::KeywordField { .. }
                    | DirectAnchoredStartCount::DelimitedRecord { .. }
                    | DirectAnchoredStartCount::DelimitedTerminal { .. }
            ) || opts
                .forced_for(RegexOperation::Count)
                .is_none_or(|backend| backend == PlanBackend::CountKernel(CountKernel::Anchored))
        });
    let anchored_bounded_run_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| anchored_bounded_run_count(root))
            .flatten();
    let anchored_bounded_class_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| anchored_bounded_class_count(root))
            .flatten();
    let anchored_class_envelope_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| anchored_class_envelope_count(root))
            .flatten();
    let fixed_byte_run_class_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(fixed_byte_run_class_count);
    let anchored_prefix_validation_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| anchored_prefix_validation_count(root))
            .flatten();
    let anchored_identifier_assignment_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| anchored_identifier_assignment_count(root))
            .flatten();
    let anchored_numeric_product_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| anchored_numeric_product_count(root))
            .flatten();
    let bounded_numeric_suffix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(bounded_numeric_suffix_count);
    let boundary_numeric_fields_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(boundary_numeric_fields_count);
    let labeled_numeric_identifier_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(labeled_numeric_identifier_count);
    let boundary_fixed_class_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(boundary_fixed_class_count);
    let boundary_class_suffix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(boundary_class_suffix_count);
    let boundary_word_suffix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(boundary_word_suffix_count);
    let repeated_delimited_core_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(repeated_delimited_core_count);
    let boundary_prefixed_class_tail_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(boundary_prefixed_class_tail_count);
    let suffix_decimal_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(suffix_decimal_field_count);
    let reverse_numeric_field_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset
        && opts.required_facts.trailing_literal.is_none())
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(reverse_numeric_field_count);
    let reverse_end_finite_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset
        && opts.required_facts.trailing_literal.is_none())
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(reverse_end_finite_count);
    let independent_end_literal_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(independent_end_literal_count);
    let reverse_end_word_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset
        && opts.required_facts.trailing_literal.is_none())
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(reverse_end_word_count)
    .filter(|plan| {
        !matches!(
            plan,
            ReverseEndWordCount::NumericSuffix { .. }
                | ReverseEndWordCount::RepeatedTail { .. }
                | ReverseEndWordCount::FieldChains(_)
                | ReverseEndWordCount::OptionalSeparatorPair { .. }
                | ReverseEndWordCount::SegmentedSuffix { .. }
        ) || opts
            .forced_for(RegexOperation::Count)
            .is_none_or(|backend| backend == PlanBackend::CountKernel(CountKernel::EndAnchored))
    });
    let boundary_digit_marker_suffix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(boundary_digit_marker_suffix_count);
    let reverse_alternative_run_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset
        && opts.required_facts.trailing_literal.is_none())
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(reverse_alternative_run_count);
    let reverse_end_class_field_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset
        && opts.required_facts.trailing_literal.is_none())
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(reverse_end_class_field_count);
    let reverse_identifier_param_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset
        && opts.required_facts.trailing_literal.is_none())
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(reverse_identifier_param_count);
    let edge_pair_alternation_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(edge_pair_alternation_count);
    let shared_anchored_prefix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(shared_anchored_prefix_count);
    let heterogeneous_literal_alternation_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(heterogeneous_literal_alternation_count);
    let prefix_suffix_class_alternation_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(prefix_suffix_class_alternation_count);
    let anchored_alternative_count = (opts.heuristics
        && !opts.right_to_left
        && !opts.bytes
        && !k_reset
        && opts.semantic_profile.dialect == Dialect::Rust
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none())
    .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
    .and_then(anchored_alternative_count);
    let mixed_opener_atom_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(mixed_opener_atom_count);
    let escaped_delimited_class_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(escaped_delimited_class_count);
    let compact_literal_alternation_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(compact_literal_alternation_count)
            .filter(|plan| {
                plan.branches
                    .iter()
                    .any(|branch| !matches!(branch, CompactLiteralBranch::Exact(_)))
            });
    let path_opener_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(path_opener_count);
    let edge_path_literal_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(edge_path_literal_count);
    let candidate_path_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(candidate_path_field_count);
    let maximal_class_run_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(maximal_class_run_count);
    let fixed_class_run_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(|root| {
            fixed_class_run_count(root)
                .map(|(class, width)| RegexCountBody::FixedClassRun(Box::new(class), width))
                .or_else(|| {
                    opts.required_facts
                        .pure_literals
                        .is_none()
                        .then(|| disjoint_fixed_class_runs(root))
                        .flatten()
                        .map(RegexCountBody::DisjointFixedClassRuns)
                })
                .or_else(|| {
                    paired_class_count(root)
                        .map(|(class, pair)| RegexCountBody::PairedClass(Box::new(class), pair))
                })
                .or_else(|| {
                    disjoint_class_literals(root).map(|(class, literals)| {
                        RegexCountBody::DisjointClassLiterals(Box::new(class), literals)
                    })
                })
        });
    let class_run_suffix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(class_run_suffix_count)
            .map(Box::new)
            .map(RegexCountBody::ClassRunSuffix);
    let capitalized_token_sequence_count = (opts.heuristics && !opts.right_to_left && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(capitalized_token_sequence_count);
    let keyword_token_tail_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(keyword_token_tail_count);
    let fixed_command_record_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(fixed_command_record_count);
    let fixed_marker_record_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(fixed_marker_record_count);
    let line_record_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(line_record_count);
    let deterministic_identifier_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(deterministic_identifier_field_count);
    let whitespace_delimited_suffix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(whitespace_delimited_suffix_count);
    let prefixed_class_tail_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(prefixed_class_tail_count);
    let fixed_route_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(fixed_route_count);
    let fixed_prefix_tail_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(fixed_prefix_tail_count);
    let fixed_prefix_two_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(fixed_prefix_two_field_count);
    let folded_prefixed_ascii_tail_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(folded_prefixed_ascii_tail_count);
    let folded_keyword_suffix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(folded_keyword_suffix_count);
    let folded_keyword_delimited_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(folded_keyword_delimited_count);
    let finite_keyword_phrase_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(finite_keyword_phrase_count);
    let branch_keyword_phrase_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(branch_keyword_phrase_count)
            .filter(|plan| {
                !plan.first.first().is_some_and(|first| {
                    first.len() >= 3
                        && plan
                            .first
                            .iter()
                            .all(|literal| literal.as_bytes().starts_with(&first.as_bytes()[..3]))
                })
            });
    let newline_candidate_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(newline_candidate_count);
    let anchored_field_validator_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(anchored_field_validator_count);
    let anchored_segmented_path_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(anchored_segmented_path_count);
    let anchored_class_segments_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(anchored_class_segments_count);
    let anchored_greedy_path_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(anchored_greedy_path_count);
    let paired_block_delimiter_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(paired_block_delimiter_count);
    let paired_tag_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then_some(root)
        .and_then(paired_tag_count);
    let markup_lazy_block_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(markup_lazy_block_count);
    let markup_excluded_fields_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(markup_excluded_fields_count);
    let fixed_whitespace_literal_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(fixed_whitespace_literal_count);
    let fixed_label_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(fixed_label_field_count);
    let end_wrapped_numeric_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(|node| end_wrapped_numeric_count(node, opts.line_terminator));
    let folded_fixed_numeric_record_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(folded_fixed_numeric_record_count);
    let suffix_class_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(suffix_class_field_count);
    let folded_boundary_class_token_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(folded_boundary_class_token_count);
    let boundary_class_run_count = (opts.heuristics && !opts.right_to_left && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(|root| boundary_class_run_count(root, true))
        .filter(|plan| !opts.bytes || plan.ascii_word_min.is_some());
    let class_run_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(|node| class_run_count(node).or_else(|| required_class_run_count(node)));
    let class_segments_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(|node| class_segments_count(node).or_else(|| bridged_class_segments_count(node)));
    let alternate_prefix_class_run_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(alternate_prefix_class_run_count);
    let ascii_prefix_runs_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(super::count::ascii_prefix_runs::AsciiPrefixRunsCount::analyze);
    let whitespace_numeric_trailer_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(whitespace_numeric_trailer_count);
    let folded_labeled_numeric_token_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(folded_labeled_numeric_token_count);
    let anchored_folded_marker_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(anchored_folded_marker_count);
    let two_excluded_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(two_excluded_field_count);
    let fixed_word_record_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(fixed_word_record_count);
    let folded_tag_attribute_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(folded_tag_attribute_count);
    let fixed_opener_field_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(|root| {
                fixed_opener_field_count(
                    root,
                    opts.semantic_profile.dialect == Dialect::Rust
                        && opts.forced_backend.is_none()
                        && opts.forced_operation.is_none(),
                )
            })
            .filter(FixedOpenerFieldCount::anchors_are_selective);
    let placeholder_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(placeholder_count);
    let whitespace_separated_delimited_fields =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(whitespace_separated_delimited_fields);
    let delimited_span_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(delimited_span_count);
    let delimited_field_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(delimited_field_count);
    let delimited_word_list_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(delimited_word_list_count);
    let quoted_delimited_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then_some(root)
            .and_then(quoted_delimited_count);
    let nested_delimited_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(nested_delimited_count);
    let deterministic_delimited_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(deterministic_delimited_count);
    let token_alternation_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
            .and_then(token_alternation_count);
    let command_context_count = (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
        .then(|| erased_for_count.as_ref().map_or(root, |erased| erased))
        .and_then(command_context_count);
    let alternation_prefix_count =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| repeated_alternation_prefixes(root))
            .flatten()
            .filter(|(prefixes, _)| prefixes.iter().all(|prefix| prefix.len() >= 3));
    let unicode_folded_alternation =
        (opts.heuristics && !opts.right_to_left && !opts.bytes && !k_reset)
            .then(|| unicode_folded_alternation_count(root))
            .flatten();
    let span_backend = if opts.dfa.is_some() || opts.operation_dfa().is_some() {
        Some(PlanBackend::Dfa)
    } else if opts.lazydfa().is_some() {
        Some(PlanBackend::LazyDfa)
    } else if opts.nfa().is_some() {
        Some(PlanBackend::Nfa)
    } else {
        None
    };
    let capture_erased_fallback = erased_for_count.as_ref().is_some_and(|erased| {
        span_backend.is_some() && node_nullable(erased) && !anchored_to_start(root)
    });
    let mut span_count_body = None;
    let span_matcher = (opts.capture_count > 0
        && !opts.right_to_left
        && !k_reset
        && subroutines.is_empty()
        && ((opts.capture_count >= 16 && root.memo_safe())
            || literal_span_matcher
            || boundary_literal_span_matcher
            || simple_count_span_matcher
            || capture_erased_fallback))
        .then(|| {
            let span_type = format!("{}SpanOnly", opts.type_name);
            let span_module = Ident::new(
                &format!("__regexity_{}", span_type.to_lowercase()),
                Span::call_site(),
            );
            let erased = erased_for_count
                .clone()
                .expect("a span matcher is emitted only for a captured pattern");
            let required_facts = RequiredFacts::analyze(&erased, opts.bytes, opts.heuristics);
            let span_opts = EmitContext {
                type_name: span_type,
                pattern: opts.pattern.clone(),
                visibility: TokenStream::new(),
                attributes: generated_code_attr(),
                runtime_path: opts.runtime_path.clone(),
                public_runtime_path: opts.public_runtime_path.clone(),
                capture_count: 0,
                capture_names: FastHashMap::default(),
                right_to_left: false,
                line_terminator: opts.line_terminator,
                unset_backref: opts.unset_backref,
                bytes: opts.bytes,
                heuristics: opts.heuristics,
                bounded_cps_start_admission: false,
                specialized_count: opts.specialized_count,
                semantic_profile: opts.semantic_profile,
                pattern_facts: PatternFacts::single(&erased, &required_facts),
                required_facts,
                push: None,
                dfa: capture_erased_fallback
                    .then(|| {
                        opts.dfa
                            .clone()
                            .or_else(|| opts.operation_dfa().cloned().map(Rc::new))
                    })
                    .flatten(),
                dfa_decline: (!capture_erased_fallback).then_some(NO_TABLE_COMPILED),
                dfa_floor_rescue: capture_erased_fallback && opts.dfa_floor_rescue,
                programs: if capture_erased_fallback {
                    Rc::clone(&opts.programs)
                } else {
                    Rc::new(BackendPrograms::none())
                },
                forced_backend: if capture_erased_fallback {
                    span_backend
                } else {
                    None
                },
                internal_span_fallback: capture_erased_fallback
                    && opts.forced_backend.is_none()
                    && opts.forced_operation.is_none(),
                forced_operation: None,
                cps_bound: OnceCell::new(),
            };
            let (span_tokens, span_facts) = emit_regex_reporting(&erased, &span_opts);
            let optimized_span_count =
                !matches!(span_facts.plans.count.backend, PlanBackend::NotGenerated)
                    && module_exports_function(&span_tokens, &span_module, "count");
            // The forced Pike counter retains whole spans and the ordinary empty-match
            // advancement, while reusing its workspace across searches. An exported
            // count alone does not establish that contract for other forced backends.
            let nullable_pike_span_count = span_opts.forced_backend == Some(PlanBackend::Nfa)
                && span_facts.backends.chosen == PlanBackend::Nfa
                && matches!(
                    span_facts.plans.count.backend,
                    PlanBackend::Span | PlanBackend::Dfa
                )
                && span_facts.plans.count.captures == CapturePlan::Erased
                && span_facts.plans.count.advance == AdvancePlan::NonOverlappingForward;
            let span_attr = generated_code_attr();
            let span_rt = &opts.runtime_path;
            let span_utf8 = !opts.bytes;
            let span_count =
                if optimized_span_count && (!capture_erased_fallback || nullable_pike_span_count) {
                    span_count_body = module_function_body(&span_tokens, &span_module, "count");
                    quote! {
                        #[inline]
                        pub(super) fn count(bytes: &[u8]) -> usize {
                            self::#span_module::count(bytes)
                        }
                    }
                } else {
                    quote! {
                        #[inline]
                        pub(super) fn count(bytes: &[u8]) -> usize {
                            #span_rt::count_spans(
                                bytes,
                                #span_utf8,
                                #span_module::MIN_LEN,
                                run_from,
                            )
                        }
                    }
                };
            (
                quote! {
                    #span_attr
                    mod #span_module {
                        #span_tokens

                        #[inline]
                        pub(super) fn run_from(
                            bytes: &[u8],
                            from: usize,
                        ) -> ::core::option::Option<(usize, usize)> {
                            #span_module::run_from(bytes, from)
                                .map(|(start, end, _)| (start, end))
                        }

                        #span_count
                    }
                },
                span_module,
            )
        });
    let count_suffix_matcher = if opts.capture_count > 0
        && !opts.right_to_left
        && !k_reset
        && subroutines.is_empty()
        && (unbounded_wildcards(root) >= 2 || has_unbounded_wildcard_with_continuation(root))
        && let Some(suffix) =
            mandatory_suffix_after_optional_prefix(&erase_captures(root), opts.line_terminator)
    {
        fn suffix_is_ascii_friendly(node: &Node) -> bool {
            match node {
                Node::Empty
                | Node::Nothing
                | Node::Anchor(_)
                | Node::Boundary(_)
                | Node::MatchStartReset => true,
                Node::One(c) | Node::Notone(c) => c.is_ascii(),
                Node::Multi(s) => s.is_ascii(),
                Node::Set(class) => {
                    class.ops.is_empty()
                        && class.items.iter().all(|item| {
                            matches!(
                                item,
                                crate::char_class::ClassItem::Range(a, b)
                                    if a.is_ascii() && (b.is_ascii() || *b == char::MAX)
                            )
                        })
                }
                Node::SingleLoop { unit, .. } => match unit {
                    SingleUnit::One(c) | SingleUnit::Notone(c) => c.is_ascii(),
                    SingleUnit::Set(class) => {
                        class.ops.is_empty()
                            && class.items.iter().all(|item| {
                                matches!(
                                    item,
                                    crate::char_class::ClassItem::Range(a, b)
                                        if a.is_ascii() && (b.is_ascii() || *b == char::MAX)
                                )
                            })
                    }
                },
                Node::Concatenate(children) | Node::Alternate(children) => {
                    children.iter().all(suffix_is_ascii_friendly)
                }
                Node::Loop { child, .. }
                | Node::Capture { child, .. }
                | Node::Atomic(child)
                | Node::Lookaround { child, .. } => suffix_is_ascii_friendly(child),
                _ => false,
            }
        }
        let count_type = format!("{}CountOnly", opts.type_name);
        let count_module = Ident::new(
            &format!("__regexity_{}", count_type.to_lowercase()),
            Span::call_site(),
        );
        let required_facts = RequiredFacts::analyze(&suffix, opts.bytes, opts.heuristics);
        let (suffix_dfa, suffix_decline) =
            if opts.dfa.is_some() || suffix_is_ascii_friendly(&suffix) {
                let artifacts = Rc::new(crate::backend_programs::CompiledArtifacts::default());
                let dfa = artifacts
                    .eager(&suffix, opts.line_terminator, opts.bytes)
                    .ok();
                let decline = dfa.is_none().then_some(NO_TABLE_COMPILED);
                (dfa, decline)
            } else {
                (None, Some(NO_TABLE_COMPILED))
            };
        let count_opts = EmitContext {
            type_name: count_type,
            pattern: opts.pattern.clone(),
            visibility: TokenStream::new(),
            attributes: generated_code_attr(),
            runtime_path: opts.runtime_path.clone(),
            public_runtime_path: opts.public_runtime_path.clone(),
            capture_count: 0,
            capture_names: FastHashMap::default(),
            right_to_left: false,
            line_terminator: opts.line_terminator,
            unset_backref: opts.unset_backref,
            bytes: opts.bytes,
            heuristics: opts.heuristics,
            bounded_cps_start_admission: false,
            specialized_count: opts.specialized_count,
            semantic_profile: opts.semantic_profile,
            pattern_facts: PatternFacts::single(&suffix, &required_facts),
            required_facts,
            push: None,
            dfa_floor_rescue: suffix_dfa.is_some(),
            dfa: suffix_dfa,
            dfa_decline: suffix_decline,
            programs: Rc::new(BackendPrograms::none()),
            forced_backend: None,
            internal_span_fallback: false,
            forced_operation: None,
            cps_bound: OnceCell::new(),
        };
        let count_tokens = emit_regex(&suffix, &count_opts);
        let count_attr = generated_code_attr();
        let count_type_ident = Ident::new(&count_opts.type_name, Span::call_site());
        let public_rt = &opts.public_runtime_path;
        let suffix_is_match = if opts.bytes {
            quote! {
                <#count_type_ident as #public_rt::Regex<[u8]>>::is_match(bytes)
            }
        } else {
            quote! {
                #count_module::run_from(bytes, 0).is_some()
            }
        };
        let (has_inner_count, has_inner_is_match) = suffix_token_exports(&count_tokens);
        let unconditional_end_suffix = opts.heuristics
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && !opts.right_to_left
            && unconditionally_matches_at_end(&suffix)
            && matches!(
                end_anchor_kind(&suffix),
                Some(AnchorKind::End | AnchorKind::EndZ | AnchorKind::EndZAny(_))
            );
        let suffix_is_match = if unconditional_end_suffix {
            quote! { true }
        } else if has_inner_is_match {
            quote! { #count_module::is_match(bytes) }
        } else if has_inner_count {
            quote! { #count_module::count(bytes) != 0 }
        } else {
            suffix_is_match
        };
        Some((
            quote! {
                #count_attr
                mod #count_module {
                    #count_tokens

                    #[inline]
                    pub(super) fn is_match(bytes: &[u8]) -> bool {
                        #suffix_is_match
                    }
                }
            },
            count_module,
        ))
    } else {
        None
    };
    let dir = if opts.right_to_left {
        Dir::Backward
    } else {
        Dir::Forward
    };
    let rt0 = &opts.runtime_path;
    // Emission is what decides whether any memo point is actually wanted: an
    // alternation that compiles to a first-byte switch needs none. So try with
    // memoization available, and if nothing asked for it, emit again without it
    // rather than carry a `Ctx` no one reads.
    //
    // The count threshold measures a *static* chain of ambiguity points, whose
    // cost is 2^k. Two shapes are not that shape, and each bypasses the count.
    //
    // An ambiguous general loop is one point repeated once per iteration, so its
    // chain is as long as the input and a single one is already fatal.
    //
    // Ambiguous *unbounded single* loops are the polynomial cousin: each offers
    // O(n) split points rather than a constant number, so k of them cost O(n^k),
    // which the 2^k argument does not bound at all. Two is the line, because one
    // costs O(n) per start and an unanchored search already walks every start.
    // See `unbounded_ambiguity_exponent` for the full reasoning.
    // Position-only memoization is sound where no capture read at re-entry is
    // live. For example, ([ab]+) followed by its backreference writes group 1
    // before reading it. Patterns without backreferences allow every candidate.
    let mut memo_unsound = FastHashSet::default();
    if !root.memo_safe() {
        collect_memo_unsound(root, &FastHashSet::default(), &mut memo_unsound);
    }
    let unbounded_point = (if anchored_to_start(root) {
        has_nondeterministic_general_loop(root)
    } else {
        has_ambiguous_general_loop(root)
    }) || unbounded_ambiguity_exponent(root) >= 2;
    let guarded_forward_end = opts.heuristics
        && opts
            .required_facts
            .trailing_literal
            .as_ref()
            .is_some_and(|literal| literal_needle(opts.bytes, literal).len() >= 2)
        && matches!(end_anchor_kind(root), Some(AnchorKind::End));
    let class_guarded_forward_end = primary_candidate.is_some();
    // The leading class run `next_start` will confirm, if it will confirm one.
    // returned, so on that one call site the loop's first `min` characters are
    // already known to match -- but only when every member is ASCII, since it is
    // confirmed bytes that have to stand for confirmed characters.
    //
    // The confirmation has to come from the candidate that is actually emitted.
    // Reverse candidates can yield `start` as a completeness fallback and
    // therefore cannot justify skipping a fused leading run.
    //
    // `leading_class_run` supplies the concrete node pointer while the selected
    // required fact supplies the authoritative route decision.
    let (fuse_run, fuse_run_end) = if opts.right_to_left
        || !opts.heuristics
        || guarded_forward_end
        || class_guarded_forward_end
    {
        (None, false)
    } else {
        let run = leading_class_run(root).map(|(cc, min, _)| (cc, min));
        match (run, &opts.required_facts.selected) {
            (
                Some((cc, min)),
                RequiredCandidate::Forward {
                    start:
                        StartOpt::ClassRun {
                            include_high: false,
                            ..
                        },
                    ..
                },
            ) => (Some((ptr::from_ref(cc), min)), false),
            (
                Some((cc, min)),
                RequiredCandidate::Forward {
                    start: StartOpt::CharClassRun { .. },
                    ..
                },
            ) => (Some((ptr::from_ref(cc), min)), true),
            _ => (None, false),
        }
    };
    let floor_will_replace = matches!(mode, SelectedEmitMode::FloorCandidate { .. })
        && opts.forced_backend.is_none()
        && opts.nfa().is_some()
        && hybrid_dfa.is_none()
        && branch_candidates.is_none()
        && primary_candidate.is_none()
        && !primary_complexity.per_byte_worst_case_is_proven()
        && opts.cps_bound(root) == CpsWorkBound::Unbounded;
    let emit_module = match mode {
        SelectedEmitMode::Assemble => true,
        SelectedEmitMode::FactsOnly | SelectedEmitMode::CountOnly => false,
        SelectedEmitMode::FloorCandidate { assemble } => assemble && !floor_will_replace,
    };
    let count_only = matches!(mode, SelectedEmitMode::CountOnly);

    // The `bool` is whether `next_start` is a scanner *factory* (something was
    // hoisted out of the candidate loop) rather than the scanner itself.
    let emit_all = |memo: bool,
                    skip_cps_body: bool|
     -> (
        Emitter,
        Ident,
        TokenStream,
        bool,
        Option<Ident>,
        SearchStrategy,
        RequiredFact,
        Option<TokenStream>,
        Option<Vec<u8>>,
        Option<u8>,
    ) {
        let mut em = Emitter::new(
            opts.runtime_path.clone(),
            dir,
            opts.capture_count as usize + 1,
        );
        em.line_terminator = opts.line_terminator;
        em.unset_backref = opts.unset_backref;
        em.completed_capture_conditionals = matches!(
            opts.semantic_profile.dialect,
            crate::dialect::Dialect::Python
                | crate::dialect::Dialect::Pcre
                | crate::dialect::Dialect::DotNet
        );
        em.preserve_consuming_captures =
            opts.semantic_profile.dialect == crate::dialect::Dialect::Rust;
        em.subroutine_bodies.clone_from(&subroutines);
        em.trampoline = !subroutines.is_empty();
        em.bytes = opts.bytes;
        em.memo = memo;
        em.budget = requires_runtime_budget(root);
        em.fuse_run = fuse_run;
        let admitted_start = opts
            .bounded_cps_start_admission
            .then(|| super::prefilter::bounded_overlapping_literal_scan(&em, root, rt0))
            .flatten();
        em.bounded_suffix_admitted = admitted_start.is_some();
        if memo {
            em.memo_nodes.clone_from(&memo_nodes);
            em.memo_unsound.clone_from(&memo_unsound);
        }
        let accept = em.accept_ident();
        em.fuse_run_end = fuse_run_end;
        let entry = if skip_cps_body {
            accept
        } else {
            em.emit(root, &accept)
        };
        // Fusion applies only if the fused loop *is* the whole entry point; a
        // leading run nested under some other state is entered from positions
        // `next_start` never vouched for.
        let mut fused_entry = match em.fused.clone() {
            Some((plain, fused, _)) if plain == entry => Some(fused),
            Some((_, fused, idx)) if !em.fuse_run_end => {
                if let Some(prefix) = leading_assertions_for_run(root, em.fuse_run) {
                    Some(em.emit_concat(prefix, &fused))
                } else {
                    em.funcs.remove(idx);
                    None
                }
            }
            // Unreachable, so it is not emitted at all: a dead function is
            // generated source every user of the pattern compiles.
            Some((_, _, idx)) => {
                em.funcs.remove(idx);
                None
            }
            None => None,
        };
        if fused_entry.is_none() {
            em.fuse_run_end = false;
        }
        let mut hoisted = false;
        // Right-to-left emits no `next_start` at all, so no start strategy is
        // chosen for it -- reported as `None` rather than invented.
        let mut strategy = SearchStrategy::None;
        let mut required = RequiredFact::UNFILTERED;
        let mut count_gate = None;
        let mut count_gate_literal = None;
        let mut start_scan_byte = None;
        let next_start_def = if opts.right_to_left {
            quote! {}
        } else {
            let use_start_heuristics =
                (opts.heuristics && !guarded_forward_end && !class_guarded_forward_end)
                    || bounded_class_sequence(root);
            let structural_scan = admitted_start.or_else(|| {
                if opts.bounded_cps_start_admission {
                    super::prefilter::bounded_positional_class_literal_scan(&mut em, root, rt0)
                        .or_else(|| super::prefilter::unbounded_ascii_literal_scan(&em, root, rt0))
                        .or_else(|| {
                            if opts.heuristics {
                                None
                            } else {
                                super::prefilter::bounded_alternation_candidate_scan(
                                    &mut em, root, rt0,
                                )
                            }
                        })
                } else {
                    None
                }
            });
            let scan = structural_scan.unwrap_or_else(|| {
                emit_next_start(
                    &mut em,
                    root,
                    rt0,
                    use_start_heuristics,
                    &opts.required_facts,
                    branch_candidates.as_deref(),
                )
            });
            strategy = scan.strategy;
            required = scan.required;
            start_scan_byte = scan.first_byte;
            let windowed_word_skip = scan.outpaces_class_scan
                && matches!(
                    strategy,
                    SearchStrategy::Literal | SearchStrategy::Literals | SearchStrategy::FirstSet
                );
            if em.fuse_run_end && strategy != SearchStrategy::CharClassRun {
                em.fuse_run_end = false;
                fused_entry = None;
            }
            let (next_defs, next_prep, mut next_body) = (scan.defs, scan.prep, scan.body);
            hoisted = !next_prep.is_empty();
            let fused_result = em.fuse_run_end && fused_entry.is_some();
            let count_first_literal = scan.count_first_literal;
            let count_def = scan.count_body.filter(|_| !fused_result).map(|count_body| {
                count_gate_literal = count_first_literal;
                if next_prep.is_empty() {
                    count_gate = Some(quote! { count_next_start });
                    if emit_module {
                        quote! {
                            #[inline]
                            fn count_next_start(
                                bytes: &[u8],
                                start: usize,
                            ) -> ::core::option::Option<usize> {
                                #count_body
                            }
                        }
                    } else {
                        TokenStream::new()
                    }
                } else {
                    count_gate = Some(quote! { count_next_start() });
                    if emit_module {
                        quote! {
                            #[inline]
                            fn count_next_start(
                            ) -> impl ::core::ops::Fn(&[u8], usize) -> ::core::option::Option<usize>
                            {
                                #next_prep
                                move |bytes: &[u8], start: usize| { #count_body }
                            }
                        }
                    } else {
                        TokenStream::new()
                    }
                }
            });
            if emit_module {
                // A candidate strictly inside a run of ASCII word bytes fails the
                // leading boundary, and so does every later start in that run.
                if !fused_result
                    && matches!(
                        strategy,
                        SearchStrategy::Literal
                            | SearchStrategy::Literals
                            | SearchStrategy::FirstSet
                            | SearchStrategy::ShiftAnd
                            | SearchStrategy::CharClassRun
                            | SearchStrategy::None
                    )
                    && starts_with_word_run_boundary(root)
                {
                    next_body = quote! {
                        #rt0::skip_word_run_candidates(bytes, start, #windowed_word_skip, |bytes: &[u8], start: usize| {
                            #next_body
                        })
                    };
                }
                let next_start_result = if fused_result {
                    quote! { ::core::option::Option<(usize, usize)> }
                } else {
                    quote! { ::core::option::Option<usize> }
                };
                // With something to hoist, `next_start` *returns* the scanner rather
                // than being it: `next_prep` resolves the `OnceLock`-held prefilter
                // outside the closure, so the atomic probe is paid once per search
                // instead of once per candidate -- `run_forward` calls the scanner at
                // every candidate.
                //
                // With nothing to hoist, the plain function is emitted instead. The
                // wrapper is not free at build time: it costs about 35,000 retired
                // instructions per pattern in `codegen` under Gungraun, which is 4.8% of the
                // smallest case. Patterns that would gain nothing from it should not
                // pay that, and this is also why nothing here carries a doc comment
                // -- a six-line one cost ~400 bytes of generated source per pattern
                // and tripped the codegen-size gate.
                if next_prep.is_empty() {
                    quote! {
                        #next_defs
                        #count_def
                        #[inline]
                        fn next_start(bytes: &[u8], start: usize) -> #next_start_result {
                            #next_body
                        }
                    }
                } else {
                    quote! {
                        #next_defs
                        #count_def
                        #[inline]
                        fn next_start() -> impl ::core::ops::Fn(&[u8], usize) -> #next_start_result
                        {
                            #next_prep
                            move |bytes: &[u8], start: usize| { #next_body }
                        }
                    }
                }
            } else {
                TokenStream::new()
            }
        };
        (
            em,
            entry,
            next_start_def,
            hoisted,
            fused_entry,
            strategy,
            required,
            count_gate,
            count_gate_literal,
            start_scan_byte,
        )
    };
    let (
        mut em,
        entry,
        next_start_def,
        hoisted,
        fused_entry,
        strategy,
        selected_required,
        count_gate,
        count_gate_literal,
        start_scan_byte,
    ) = {
        // A subroutine call consults its own recursion-guard slot, so the same
        // vertex at the same position answers differently at different depths.
        // That is state the memo table's `(point, pos)` key does not carry, and
        // the liveness pass that vetoes individual points only tracks capture
        // slots, so the whole table is declined rather than a subset of it.
        let wanted =
            (unbounded_point || memo_nodes.len() >= MEMO_THRESHOLD) && subroutines.is_empty();
        // When the caller discards the CPS body (count-only re-entry or a
        // guaranteed unbounded bounded-floor replacement), skip `em.emit`
        // whenever `em.memo` is already determined for count selection: either
        // memoization is not wanted, or a capture-free unbounded pattern with
        // no unsound memo points is guaranteed to keep `em.memo = true` (where
        // `em.memo` only gates `shared_memo_count`).
        let skip_cps_memo = wanted
            && unbounded_point
            && memo_unsound.is_empty()
            && opts.capture_count == 0
            && opts.cps_bound(root) == CpsWorkBound::Unbounded;
        let skip_cps_body =
            (count_only || floor_will_replace) && !fuse_run_end && (!wanted || skip_cps_memo);
        if skip_cps_body {
            emit_all(skip_cps_memo, true)
        } else {
            let first = emit_all(wanted, false);
            // No point placed at all means emission found every candidate unsound --
            // typically under a nullable general loop -- and no bypass can change
            // that, so the second pass is always worth it. Otherwise only the count
            // path retries: the bypasses want memoization on whatever the count says.
            let useless = first.0.memo_points == 0
                || (!unbounded_point && first.0.memo_points < MEMO_THRESHOLD);
            if first.0.memo && useless {
                emit_all(false, false)
            } else {
                first
            }
        }
    };

    let rt = &opts.runtime_path;

    // Empty-match stepping advances by one character in text mode and by one byte
    // in byte mode, so the iteration helpers need to know which.
    let utf8_lit = !opts.bytes;
    // A match needs at least `min_length` characters of haystack left, and every
    // character is at least one byte, so a shorter remainder can be rejected in one
    // comparison rather than by scanning and failing. This is what makes a fully
    // anchored fixed-width pattern reject a wrong-length haystack in constant time.
    // Lookbehind is unaffected: the characters it needs sit *before* the search
    // position, which this never counts.
    //
    // Restricted to start-anchored forward patterns, and that restriction is load
    // bearing rather than conservative. An anchored `run_from` makes at most one
    // match attempt, so the gate can only remove work. An *unanchored* `run_from` is
    // the body of the counting and iteration loops, and growing it there costs more
    // than the gate saves: measured on the feature suite, gating unanchored patterns
    // too bought 20.3x on `length/unanchored-too-long` but paid 5.3% on
    // `loop/general` and 1-1.4% on four other scanning cases, for a check that on a
    // 64 KB haystack never fires. Revisit only with a benchmark that shows an
    // unanchored pattern being run against many short records.
    let min_len = crate::reduce::min_length(root);
    // Exported so the outer drivers can gate once per *search*. The `run_from`
    // gate below stays restricted to anchored patterns for the reason recorded
    // there; this constant is what lets an unanchored pattern be rejected too,
    // from `find_at`/`captures_at`/`captures_read_at`/`count`, where the check is
    // loop-invariant and cannot touch the scanning loop.
    //
    // Right-to-left is excluded: `run_from(bytes, end)` searches the prefix
    // ending at `end`, so a haystack-length comparison against `start` does not
    // describe what remains to be searched.
    let min_len_const = if opts.right_to_left {
        Literal::usize_unsuffixed(0)
    } else {
        Literal::usize_unsuffixed(min_len as usize)
    };
    let minimum_length_gate = if min_len == 0 || opts.right_to_left || !anchored_to_start(root) {
        quote! {}
    } else {
        let min_len = Literal::usize_unsuffixed(min_len as usize);
        quote! {
            // `find_at` permits a start past the end of the haystack, so this
            // subtraction has to saturate rather than wrap.
            if bytes.len().saturating_sub(from) < #min_len {
                return ::core::option::Option::None;
            }
        }
    };
    let maximum_length_gate =
        anchored_max_haystack_bytes(root, opts.bytes).map_or_else(TokenStream::new, |max_len| {
            let max_len = Literal::usize_unsuffixed(max_len);
            quote! {
                if bytes.len().saturating_sub(from) > #max_len {
                    return ::core::option::Option::None;
                }
            }
        });
    let end_anchored_start =
        end_anchored_max_match_bytes(root, opts.bytes).map_or_else(TokenStream::new, |max_len| {
            let ascii_max_len =
                (opts.bounded_cps_start_admission && !opts.bytes && !opts.right_to_left)
                    .then(|| end_anchored_max_match_bytes(root, true))
                    .flatten()
                    .filter(|&ascii_max| ascii_max < max_len);
            let max_len = Literal::usize_unsuffixed(max_len);
            let max_len = ascii_max_len.map_or_else(
                || quote! { #max_len },
                |ascii_max| {
                    let ascii_max = Literal::usize_unsuffixed(ascii_max);
                    // An ASCII tail makes the scalar-count bound a byte bound.
                    quote! {
                        if bytes.last().is_some_and(|byte| byte.is_ascii())
                            && bytes[bytes.len().saturating_sub(#ascii_max)..].is_ascii()
                        {
                            #ascii_max
                        } else {
                            #max_len
                        }
                    }
                },
            );
            let align = if opts.bytes {
                TokenStream::new()
            } else {
                quote! {
                    let mut from = from;
                    while from < bytes.len() && bytes[from] & 0xC0 == 0x80 {
                        from += 1;
                    }
                }
            };
            quote! {
                let from = from.max(bytes.len().saturating_sub(#max_len));
                #align
            }
        });
    let length_gate = quote! {
        #maximum_length_gate
        #end_anchored_start
        #minimum_length_gate
    };
    let end_suffix_guard = {
        let literal =
            end_literal_guard(root, opts, quote! { return ::core::option::Option::None; });
        let class = if class_guarded_forward_end {
            end_class_guard(
                root,
                opts,
                &em,
                quote! { return ::core::option::Option::None; },
            )
        } else {
            TokenStream::new()
        };
        let terminal = if literal.is_empty() && class.is_empty() {
            long_end_terminal_class_guard(
                root,
                opts,
                quote! { return ::core::option::Option::None; },
            )
        } else {
            TokenStream::new()
        };
        quote! { #literal #class #terminal }
    };
    let end_literal_count_guard = end_literal_guard(root, opts, quote! { return 0; });
    let has_end_literal_count_guard = !end_literal_count_guard.is_empty();
    // Every count entry opens with the end literal comparison, so each of its
    // characters is already proven present when the required guards run.
    let end_literal_proven = has_end_literal_count_guard
        .then(|| opts.required_facts.trailing_literal.clone())
        .flatten()
        .unwrap_or_default();
    let end_suffix_count_guard = {
        let literal = end_literal_count_guard;
        let class = if class_guarded_forward_end {
            end_class_guard(root, opts, &em, quote! { return 0; })
        } else {
            TokenStream::new()
        };
        quote! { #literal #class }
    };
    let end_class_count_guard = TokenStream::new();
    // Capture searches over short records otherwise construct the full generated
    // search state before the reverse-inner scanner can reject the record. A
    // required rare byte rejects sparse misses first; successful records merely
    // repeat one cheap probe. This cut rebar's line-oriented Ruff `noqa` case
    // from 368.7M to 180.7M retired instructions.
    let reverse_inner_guard =
        (opts.heuristics && opts.capture_count > 0 && !anchored_to_start(root))
            .then(|| match &opts.required_facts.selected {
                RequiredCandidate::ReverseLiteral {
                    literal,
                    case_insensitive: false,
                    ..
                } => Some(literal.clone()),
                _ => None,
            })
            .flatten();
    let guarded_literal = reverse_inner_guard.or_else(|| {
        (opts.heuristics && !anchored_to_start(root))
            .then(|| opts.required_facts.trailing_literal.clone())
            .flatten()
            .filter(|literal| !literal.is_empty())
            .filter(|_| {
                matches!(
                    strategy,
                    SearchStrategy::FirstSet
                        | SearchStrategy::Literal
                        | SearchStrategy::Literals
                        | SearchStrategy::ClassRun
                        | SearchStrategy::CharClassRun
                        | SearchStrategy::Dfa
                        | SearchStrategy::None
                        | SearchStrategy::LineStart
                )
            })
            .filter(|_| {
                // The *selected* stream decides, not the enumeration: the
                // analyzer offers every sound candidate, so asking whether any
                // reverse one exists suppresses this guard for patterns whose
                // plan never faces backward.
                opts.required_facts.selected.fact().direction != RequiredDirection::Reverse
            })
    });
    let guarded_literal_byte = guarded_literal
        .map(|literal| literal_needle(opts.bytes, &literal))
        .and_then(|needle| needle.into_iter().min_by_key(|&byte| byte_rank(byte)));
    let structural_required_byte = (opts.heuristics
        && !anchored_to_start(root)
        && ((strategy == SearchStrategy::None
            && (opts.capture_count > 0 || has_leading_nullable_unbounded_unit(root)))
            || (opts.capture_count > 0
                && matches!(
                    strategy,
                    SearchStrategy::FirstSet
                        | SearchStrategy::Literal
                        | SearchStrategy::ReverseInner { .. }
                        | SearchStrategy::ReverseInnerSet
                ))))
    .then(|| {
        opts.required_facts
            .ascii_bytes
            .iter()
            .copied()
            .min_by_key(|&byte| byte_rank(byte))
    })
    .flatten();
    let required_byte = guarded_literal_byte
        .into_iter()
        .chain(structural_required_byte)
        .min_by_key(|&byte| byte_rank(byte));
    let required_literal_alternation = (opts.heuristics && opts.capture_count > 0)
        .then(|| best_mandatory_literal_alternation(root, false))
        .flatten();
    let candidate_required_classes = &opts.required_facts.classes;
    let anchored = anchored_to_start(root);
    let anchored_prefix_tests = (anchored && !node_nullable(root))
        .then(|| first_chars(root))
        .flatten()
        .filter(|classes| !classes.is_empty())
        .map(|classes| {
            classes
                .iter()
                .map(|class| em.class_test(class, &quote! { ch }))
                .collect::<Vec<_>>()
        });
    let anchored_prefix_guard =
        anchored_prefix_tests
            .as_ref()
            .map_or_else(TokenStream::new, |tests| {
                let first_character = em.read_char(&quote! { 0 });
                quote! {
                    if from != 0 || bytes.is_empty() {
                        return ::core::option::Option::None;
                    }
                    #first_character
                    if !(#(#tests)||*) {
                        return ::core::option::Option::None;
                    }
                }
            });
    let anchored_literal_count_guard = if let Some((prefix, false)) =
        (anchored && opts.heuristics && !opts.right_to_left)
            .then(|| extract_lit(root))
            .flatten()
            .filter(|(prefix, _)| prefix.len() > 1)
    {
        let prefix: String = prefix.into_iter().collect();
        let prefix = Literal::byte_string(&literal_needle(opts.bytes, &prefix));
        quote! {
            if !bytes.starts_with(#prefix) {
                return 0;
            }
        }
    } else if anchored
        && opts.heuristics
        && !opts.right_to_left
        && let Some(prefixes) = optional_literal_count_prefixes(root)
    {
        let prefixes = prefixes
            .iter()
            .map(|prefix| Literal::byte_string(&literal_needle(opts.bytes, prefix)));
        quote! {
            if !(#(bytes.starts_with(#prefixes))||*) {
                return 0;
            }
        }
    } else {
        TokenStream::new()
    };
    let anchored_prefix_count_guard =
        anchored_prefix_tests.map_or_else(TokenStream::new, |tests| {
            let first_character = em.read_char(&quote! { 0 });
            quote! {
                if bytes.is_empty() {
                    return 0;
                }
                #first_character
                if !(#(#tests)||*) {
                    return 0;
                }
            }
        });
    let anchored_zero_run_count_guard = anchored_zero_run_count_guard(root, opts, &em);
    let anchored_prefix_count_guard = quote! {
        #anchored_prefix_count_guard
        #anchored_literal_count_guard
        #anchored_zero_run_count_guard
    };
    let anchored_guard_worthwhile = !anchored
        || leading_unbounded_unit(root).is_some()
        || has_leading_nullable_unbounded_unit(root);
    let has_selective_required_class = candidate_required_classes.iter().any(|class| {
        class_run_ranges(class).is_some_and(|(ranges, include_high)| {
            !include_high
                && ranges
                    .iter()
                    .map(|(lo, hi)| usize::from(*hi - *lo) + 1)
                    .sum::<usize>()
                    <= 32
        })
    });
    let required_classes = if required_byte.is_none()
        && opts.heuristics
        && !opts.bytes
        && opts.capture_count > 0
        && !anchored
        && anchored_guard_worthwhile
        && (has_selective_required_class
            || candidate_required_classes.iter().any(|class| {
                class_run_ranges(class).is_some_and(|(ranges, include_high)| {
                    include_high
                        && ranges
                            .iter()
                            .map(|(lo, hi)| usize::from(*hi - *lo) + 1)
                            .sum::<usize>()
                            < 128
                })
            })
            || candidate_required_classes.len() >= 2
            || (strategy == SearchStrategy::FirstSet
                && (leading_unbounded_unit(root).is_some()
                    || has_split_leading_unbounded_unit(root))))
    {
        candidate_required_classes.as_slice()
    } else {
        Default::default()
    };
    let required_search_byte = (!guarded_forward_end && required_literal_alternation.is_none())
        .then_some(required_byte)
        .flatten();
    let required_guard = if guarded_forward_end {
        quote! {}
    } else if let Some(literals) = &required_literal_alternation {
        emit_contextual_required_literal_guard(
            root,
            opts,
            literals,
            &quote! { from },
            &quote! { return ::core::option::Option::None; },
            true,
        )
    } else if let Some(required_byte) = required_byte {
        let required_byte = Literal::u8_suffixed(required_byte);
        quote! {
            if !#rt::contains_byte(bytes, from, #required_byte) {
                return ::core::option::Option::None;
            }
        }
    } else if !required_classes.is_empty() {
        let class_guards = required_classes
            .iter()
            .enumerate()
            .filter(|&(index, class)| !required_classes[..index].contains(class))
            .map(|(_, required_class)| {
                if let Some((mut ranges, include_high)) = class_run_ranges(required_class) {
                    if include_high {
                        ranges.push((128, 255));
                    }
                    let ranges = ranges.iter().map(|&(lo, hi)| {
                        let lo = Literal::u8_suffixed(lo);
                        let hi = Literal::u8_suffixed(hi);
                        quote! { (#lo, #hi) }
                    });
                    let scanner = em.push_static_scanner(quote! {
                        #rt::RangeScanner::new(&[#(#ranges),*], false)
                    });
                    return quote! {
                        if #scanner().find(bytes, from).is_none() {
                            return ::core::option::Option::None;
                        }
                    };
                }
                if let Some(guard) = emit_required_class_presence(
                    &em,
                    required_class,
                    root,
                    opts,
                    &quote! { from },
                    &quote! { return ::core::option::Option::None; },
                    false,
                ) {
                    return guard;
                }
                let required_test = em.class_test(required_class, &quote! { ch });
                quote! {
                    {
                        let mut required_at = from;
                        let mut required_found = false;
                        while required_at < bytes.len() {
                            let (ch, width) = #rt::decode_char(bytes, required_at);
                            if #required_test {
                                required_found = true;
                                break;
                            }
                            required_at += width;
                        }
                        if !required_found {
                            return ::core::option::Option::None;
                        }
                    }
                }
            });
        quote! {
            #( #class_guards )*
        }
    } else {
        quote! {}
    };
    let bounded_end = end_anchored_max_match_bytes(root, opts.bytes).is_some();
    let mut count_required_bytes = Vec::new();
    if opts.heuristics
        && !guarded_forward_end
        && (anchored_guard_worthwhile
            || anchored
            || span_matcher.is_some()
            || opts.capture_count > 0)
        && !bounded_end
    {
        if let Some(literal) = opts
            .required_facts
            .trailing_literal
            .as_ref()
            .filter(|literal| !literal.is_empty())
        {
            count_required_bytes.extend(literal_needle(opts.bytes, literal));
        }
        count_required_bytes.extend(opts.required_facts.ascii_bytes.iter().copied());
        let end_literal_needle = literal_needle(opts.bytes, &end_literal_proven);
        count_required_bytes.retain(|byte| !end_literal_needle.contains(byte));
        count_required_bytes.sort_unstable();
        count_required_bytes.dedup();
        count_required_bytes
            .sort_unstable_by_key(|&byte| (byte_rank(byte), punctuation_selectivity_tier(byte)));
        count_required_bytes.truncate(if span_matcher.is_some() && !anchored {
            1
        } else {
            2
        });
    }
    let mut structural_count_required_classes = if opts.capture_count > 0 {
        required_character_classes(root)
    } else {
        Vec::new()
    };
    structural_count_required_classes.retain(|class| {
        class_run_ranges(class).is_some_and(|(ranges, include_high)| {
            !include_high
                && ranges
                    .iter()
                    .map(|(lo, hi)| usize::from(*hi - *lo) + 1)
                    .sum::<usize>()
                    <= 32
        })
    });
    structural_count_required_classes.sort_by_key(|class| {
        class_run_ranges(class).map_or(usize::MAX, |(ranges, _)| {
            ranges
                .iter()
                .map(|(lo, hi)| usize::from(*hi - *lo) + 1)
                .sum()
        })
    });
    structural_count_required_classes.truncate(1);
    let count_required_classes = if count_required_bytes.is_empty()
        && opts.heuristics
        && anchored_guard_worthwhile
        && !opts.bytes
    {
        if opts.required_facts.classes.is_empty() {
            structural_count_required_classes.as_slice()
        } else {
            opts.required_facts.classes.as_slice()
        }
    } else {
        Default::default()
    }
    .iter()
    .filter(|class| !end_literal_proven.chars().any(|c| class.contains(c)))
    .collect::<Vec<_>>();
    let mut count_required_classes = without_implied_ascii_classes(root, count_required_classes);
    count_required_classes.sort_by_key(|class| {
        if !class.negated
            && !class.has_ops()
            && let [ClassItem::Range(low, high)] = class.items.as_slice()
            && low == high
        {
            let mut encoded = [0; 4];
            return contextual_literal_edges(root, low.encode_utf8(&mut encoded).as_bytes())
                .is_none();
        }
        true
    });
    // A start-anchored match begins at byte 0 with a member of its first set,
    // so a class holding that whole set is present in any haystack that can
    // match, and the anchored walk rejects the rest at its first byte.
    if anchored
        && !opts.right_to_left
        && let FirstSet::Required(Some(first)) = adjacent_required_set(root, Dir::Forward)
        && let Some(first) = ascii_class_mask(&first)
    {
        count_required_classes
            .retain(|class| ascii_class_mask(class).is_none_or(|mask| first & !mask != 0));
    }
    let nullable_count_required_bytes = (opts.heuristics && matches_empty_everywhere(root))
        .then(|| {
            opts.required_facts
                .nonempty_ascii_bytes
                .iter()
                .copied()
                .min_by_key(|&byte| byte_rank(byte))
                .map(|byte| vec![byte])
                .or_else(|| nullable_nonempty_trigger_bytes(root, opts.bytes))
        })
        .flatten()
        .unwrap_or_default();
    let nullable_empty_count = if opts.bytes {
        quote! { bytes.len() + 1 }
    } else {
        quote! {
            1 + bytes
                .iter()
                .filter(|&&byte| byte & 0b1100_0000 != 0b1000_0000)
                .count()
        }
    };
    let nullable_count_literals = (opts.heuristics && matches_empty_everywhere(root))
        .then(|| nullable_nonempty_trigger_literals(root, opts.bytes))
        .flatten();
    let nullable_count_guard = if let Some(literals) = nullable_count_literals {
        emit_required_literal_guard_with(
            &literals,
            rt,
            &quote! { 0 },
            &quote! { return #nullable_empty_count; },
        )
    } else if nullable_count_required_bytes.is_empty() {
        TokenStream::new()
    } else {
        let bytes = nullable_count_required_bytes
            .iter()
            .map(|byte| Literal::u8_suffixed(*byte));
        quote! {
            if #(!#rt::contains_byte(bytes, 0, #bytes))&&* {
                return #nullable_empty_count;
            }
        }
    };
    let non_dfa_count = opts.dfa.is_none() && opts.operation_dfa().is_none();
    let count_literal_alt_limit = if anchored && non_dfa_count { 160 } else { 32 };
    let count_required_literal_alternation = (opts.heuristics && !bounded_end)
        .then(|| {
            best_mandatory_literal_alternation_with_limit(
                root,
                !opts.bytes,
                count_literal_alt_limit,
            )
        })
        .flatten();

    let anchored_alternation_count_guard =
        if anchored && let Some(branches) = assertion_wrapped_alternation(root) {
            let branch_requirements = branches
                .iter()
                .map(|branch| {
                    let facts = RequiredFacts::analyze(branch, opts.bytes, opts.heuristics);
                    if let Some(byte) = facts
                        .ascii_bytes
                        .iter()
                        .copied()
                        .min_by_key(|&byte| byte_rank(byte))
                    {
                        let byte = Literal::u8_suffixed(byte);
                        return Some(quote! { #rt::contains_byte(bytes, 0, #byte) });
                    }
                    let ranges = required_character_classes(branch)
                        .into_iter()
                        .filter_map(|class| {
                            let (ranges, include_high) = class_run_ranges(&class)?;
                            let width = ranges
                                .iter()
                                .map(|(lo, hi)| usize::from(*hi - *lo) + 1)
                                .sum::<usize>();
                            (!include_high && width <= 32).then_some((width, ranges))
                        })
                        .min_by_key(|(width, _)| *width)
                        .map(|(_, ranges)| ranges)?;
                    let range_checks = ranges.iter().map(|&(lo, hi)| {
                        let lo_lit = Literal::u8_suffixed(lo);
                        if lo == hi {
                            quote! { b == #lo_lit }
                        } else {
                            let hi_lit = Literal::u8_suffixed(hi);
                            quote! { (#lo_lit..=#hi_lit).contains(&b) }
                        }
                    });
                    let range_pairs = ranges.iter().map(|&(lo, hi)| {
                        let lo = Literal::u8_suffixed(lo);
                        let hi = Literal::u8_suffixed(hi);
                        quote! { (#lo, #hi) }
                    });
                    Some(quote! {{
                        if bytes.len() <= 128 {
                            bytes.iter().any(|&b| #(#range_checks)||*)
                        } else {
                            static RANGE_SCANNER: #rt::OnceLock<#rt::RangeScanner> =
                                #rt::OnceLock::new();
                            RANGE_SCANNER
                                .get_or_init(|| #rt::RangeScanner::new(&[#(#range_pairs),*], false))
                                .find(bytes, 0)
                                .is_some()
                        }
                    }})
                })
                .collect::<Option<Vec<_>>>();
            branch_requirements.map_or_else(TokenStream::new, |requirements| {
                quote! {
                    if !(#(#requirements)||*) {
                        return 0;
                    }
                }
            })
        } else {
            TokenStream::new()
        };
    let literal_run_alternation_count_guard = (opts.heuristics
        && !anchored
        && !opts.right_to_left
        && !opts.bytes
        && root.memo_safe()
        && !has_match_start_reset(root))
    .then(|| assertion_wrapped_alternation(root))
    .flatten()
    .filter(|branches| (2..=4).contains(&branches.len()))
    .and_then(|branches| {
        if let Some(guard) = absent_alternative_neutral_literal_count_guard(root, opts) {
            return Some(guard);
        }
        let mut has_literal = false;
        let mut has_run = false;
        let mut has_single_byte = false;
        let mut singleton_bytes = Vec::new();
        let requirements = branches
            .iter()
            .map(|branch| {
                if let Some(literals) = as_pure_literal_set(branch)
                    && !literals.case_insensitive
                    && let [literal] = literals.sequence.original.as_slice()
                    && literal.is_ascii()
                    && literal.len() >= 8
                {
                    has_literal = true;
                    let literal = Literal::byte_string(literal.as_bytes());
                    return Some((
                        1u8,
                        quote! {{
                            static ALTERNATIVE_LITERAL: #rt::OnceLock<#rt::Substring> =
                                #rt::OnceLock::new();
                            ALTERNATIVE_LITERAL
                                .get_or_init(|| #rt::Substring::new_count_prefix(#literal))
                                .contains(bytes, 0)
                        }},
                    ));
                }
                if let Some(literals) = best_mandatory_literal_alternation(branch, true) {
                    has_literal = true;
                    let guard = emit_contextual_required_literal_guard(
                        branch,
                        opts,
                        &literals,
                        &quote! { 0 },
                        &quote! { break 'required_alternative false; },
                        false,
                    );
                    return Some((
                        2u8,
                        quote! {
                            'required_alternative: {
                                #guard
                                true
                            }
                        },
                    ));
                }
                let (minimum, ranges) = required_character_classes(branch)
                    .into_iter()
                    .filter_map(|class| {
                        let minimum = required_class_run_minimum(branch, &class).min(32);
                        let (ranges, high) = class_run_ranges(&class)?;
                        let width = ranges
                            .iter()
                            .map(|(low, high)| usize::from(*high - *low) + 1)
                            .sum::<usize>();
                        (!high && minimum >= 8 && width <= 32).then_some((minimum, ranges))
                    })
                    .max_by_key(|(minimum, _)| *minimum)
                    .or_else(|| {
                        let literal = longest_mandatory_literal(branch)?;
                        if literal.len() != 1 || !literal.is_ascii() {
                            return None;
                        }
                        has_single_byte = true;
                        Some((1, vec![(literal.as_bytes()[0], literal.as_bytes()[0])]))
                    })?;
                if minimum == 1 {
                    singleton_bytes.push(ranges[0].0);
                    let byte = Literal::u8_suffixed(ranges[0].0);
                    return Some((0u8, quote! { #rt::contains_byte(bytes, 0, #byte) }));
                }
                has_run = true;
                let minimum = Literal::usize_unsuffixed(minimum as usize);
                let ranges = ranges.iter().map(|&(low, high)| {
                    let low = Literal::u8_suffixed(low);
                    let high = Literal::u8_suffixed(high);
                    quote! { (#low, #high) }
                });
                Some((
                    3u8,
                    quote! {{
                        static ALTERNATIVE_RUN: #rt::OnceLock<#rt::RangeScanner> =
                            #rt::OnceLock::new();
                        ALTERNATIVE_RUN
                            .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false))
                            .find_run(bytes, 0, #minimum)
                            .is_some()
                    }},
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        (has_literal && (has_run || has_single_byte)).then(|| {
            let mut requirements = requirements
                .into_iter()
                .zip(branches)
                .filter(|((cost, _), branch)| {
                    *cost == 0
                        || opts.forced_backend.is_some()
                        || opts.forced_operation.is_some()
                        || !required_ascii_bytes(branch)
                            .iter()
                            .any(|byte| singleton_bytes.contains(byte))
                })
                .map(|(guard, _)| guard)
                .collect::<Vec<_>>();
            requirements.sort_by_key(|(cost, _)| *cost);
            let requirements = requirements.into_iter().map(|(_, guard)| guard);
            quote! {
                if !(#(#requirements)||*) {
                    return 0;
                }
            }
        })
    })
    .unwrap_or_default();
    let mut branch_candidate_count_guard = None;
    // Bytes the required guard proves present once it passes, so the
    // absent-alternative guards need not test them again.
    let mut required_present = Vec::new();
    // The part of `required_present` that the guard proves with a scan for
    // the byte alone.
    let mut required_scanned = Vec::new();
    let mut branch_candidate_present = Vec::new();
    // A literal that every match spells in some case is a far stronger gate
    // than the per-class scans below, which pass on any text with its letters.
    // It pays for itself only over a longer input, and runs after the byte
    // and class scans, which reject a haystack without them more cheaply.
    let folded_required_count_guard = (opts.heuristics
        && !bounded_end
        && !opts.bytes
        && count_required_literal_alternation.is_none()
        && !assertion_wrapped_literal_set(root))
    .then(|| best_mandatory_folded_literal_set(root))
    .flatten()
    .map(|literals| {
        // ASCII `k`/`s` carry non-ASCII Unicode case folds (`K`/`ſ`), which
        // stop `Prefilter`'s pure-ASCII folded prefix scanner early. For a
        // presence-only guard, any contiguous pure-ASCII-fold substring is
        // equally mandatory on non-ASCII text, while pure-ASCII haystacks can
        // safely check the full un-stripped literals (avoiding false positives
        // such as `"crape"` matching `"scrape"`).
        let pure_ascii_fold_byte = |byte: u8| !matches!(byte, b'k' | b'K' | b's' | b'S');
        let needs_substring = literals
            .iter()
            .any(|literal| literal.bytes().any(|b| !pure_ascii_fold_byte(b)));
        let stripped: Option<Vec<String>> = if needs_substring {
            let substrings: Vec<&str> = literals
                .iter()
                .map(|literal| {
                    literal
                        .split(|c: char| !pure_ascii_fold_byte(c as u8))
                        .max_by_key(|part| part.len())
                        .unwrap_or("")
                })
                .collect();
            substrings
                .iter()
                .all(|part| part.len() >= 3)
                .then(|| substrings.into_iter().map(str::to_owned).collect())
        } else {
            None
        };
        let folded_stops = if anchored && !opts.right_to_left {
            start_anchored_stop_bytes(root, opts)
        } else {
            Vec::new()
        };
        let folded_stop_clamp = (!folded_stops.is_empty()).then(|| {
            let stops = folded_stops.iter().copied().map(Literal::u8_unsuffixed);
            quote! {
                let bytes = #rt::stop_prefix(bytes, &[#(#stops),*]);
            }
        });
        let folded_prefix_clamp = (anchored && !opts.right_to_left)
            .then(|| {
                start_anchored_required_max_bytes(root, opts.bytes, &|node| {
                    best_mandatory_folded_literal_set(node).is_some()
                })
            })
            .flatten()
            .map(|max| {
                let max = Literal::usize_unsuffixed(max);
                quote! {
                    let mut end = bytes.len().min(#max);
                    while end < bytes.len() && bytes[end] & 0xC0 == 0x80 {
                        end += 1;
                    }
                    let bytes = &bytes[..end];
                }
            });
        let body = if let Some(stripped) = stripped {
            let full_lits = literals.iter().map(|literal| Literal::string(literal));
            let stripped_lits = stripped.iter().map(|literal| Literal::string(literal));
            quote! {
                #folded_prefix_clamp
                #folded_stop_clamp
                if #rt::is_ascii(bytes) {
                    static REQUIRED_FOLDED_ASCII: #rt::OnceLock<#rt::Prefilter> =
                        #rt::OnceLock::new();
                    let required_folded = REQUIRED_FOLDED_ASCII
                        .get_or_init(|| #rt::Prefilter::new(&[#(#full_lits),*], true));
                    if required_folded.find(bytes, 0).is_none() {
                        return 0;
                    }
                } else {
                    static REQUIRED_FOLDED: #rt::OnceLock<#rt::Prefilter> = #rt::OnceLock::new();
                    let required_folded = REQUIRED_FOLDED
                        .get_or_init(|| #rt::Prefilter::new(&[#(#stripped_lits),*], true));
                    if required_folded.find(bytes, 0).is_none() {
                        return 0;
                    }
                }
            }
        } else {
            let full_lits = literals.iter().map(|literal| Literal::string(literal));
            quote! {
                #folded_prefix_clamp
                #folded_stop_clamp
                static REQUIRED_FOLDED: #rt::OnceLock<#rt::Prefilter> = #rt::OnceLock::new();
                let required_folded = REQUIRED_FOLDED
                    .get_or_init(|| #rt::Prefilter::new(&[#(#full_lits),*], true));
                if required_folded.find(bytes, 0).is_none() {
                    return 0;
                }
            }
        };
        if non_dfa_count {
            quote! { { #body } }
        } else {
            quote! {
                if bytes.len() >= 256 {
                    #body
                }
            }
        }
    })
    .unwrap_or_default();
    // The leading part of a start-anchored match that holds what a guard
    // tests lies before the first byte no unit of that part can read, so the
    // literal and class guards below need not scan past it. The required-byte
    // guards already stop there on their own.
    let mut required_guard_stops = Vec::new();
    // Maximum byte prefix of a start-anchored `root` that covers the emitted
    // `base_required_count_guard` (even when a trailing unbounded group keeps
    // the full match length unbounded).
    let mut required_guard_max_bytes: Option<usize> = (anchored && !opts.right_to_left)
        .then(|| start_anchored_max_match_bytes(root, opts.bytes))
        .flatten();
    let mut required_guard_max_bytes_ascii: Option<usize> =
        (anchored && !opts.right_to_left && !opts.bytes)
            .then(|| start_anchored_max_match_bytes(root, true))
            .flatten();
    // Whether the guard is only byte or pair scans that each end at a stop
    // byte, so it reads no more than the first line of a start-anchored match.
    let mut required_guard_bounded_bytes = false;
    // A count that first finds the lone byte every match starts with proves
    // that byte present, so its guards may skip their test for it.
    let count_start_byte =
        (!anchored && !opts.right_to_left && whole_ascii_class_match(root).is_none())
            .then(|| finite_start_bytes(count_search_root(root), opts))
            .flatten()
            .and_then(|set| match set.as_slice() {
                [byte] => Some(*byte),
                _ => None,
            });
    // The guard less a literal test that the count's start scanner repeats as
    // its first search.
    let mut gated_base_required_count_guard = None;
    let mut span_base_required_count_guard = None;
    // The guard less a literal test that the span search repeats on its
    // first call, for a count that calls the span search before anything else.
    let mut spanned_base_required_count_guard = None;
    let (base_required_count_guard, base_count_guard_after_start) = if let Some(literals) =
        count_required_literal_alternation
    {
        let mut independent_bytes = count_required_bytes
            .iter()
            .chain(&opts.required_facts.ascii_bytes)
            .copied()
            .filter(|byte| {
                !literals
                    .iter()
                    .all(|literal| literal.as_bytes().contains(byte))
            })
            .collect::<Vec<_>>();
        independent_bytes.sort_unstable();
        independent_bytes.dedup();
        independent_bytes
            .sort_unstable_by_key(|&byte| (byte_rank(byte), punctuation_selectivity_tier(byte)));
        independent_bytes.truncate(2);
        required_present.clone_from(&independent_bytes);
        required_scanned.clone_from(&independent_bytes);
        required_guard_stops = if anchored_alternation_count_guard.is_empty() {
            let mut pending = independent_bytes.clone();
            let mut literal_found = false;
            start_anchored_prefix_stop_bytes(root, opts, |prefix| {
                let Some(child) = prefix.last() else {
                    return false;
                };
                let required = required_ascii_bytes(child);
                pending.retain(|byte| !required.contains(byte));
                literal_found |= best_mandatory_literal_alternation_with_limit(
                    child,
                    !opts.bytes,
                    count_literal_alt_limit,
                )
                .as_ref()
                    == Some(&literals);
                literal_found && pending.is_empty()
            })
        } else {
            start_anchored_stop_bytes(root, opts)
        };
        if required_guard_max_bytes.is_none()
            && anchored
            && !opts.right_to_left
            && anchored_alternation_count_guard.is_empty()
        {
            let lit_max = start_anchored_required_max_bytes(root, opts.bytes, &|node| {
                best_mandatory_literal_alternation_with_limit(
                    node,
                    !opts.bytes,
                    count_literal_alt_limit,
                )
                .as_ref()
                    == Some(&literals)
            });
            let bytes_max = independent_bytes.iter().try_fold(0usize, |acc, &byte| {
                let bmax = start_anchored_required_max_bytes(root, opts.bytes, &|node| {
                    required_ascii_bytes(node).contains(&byte)
                })?;
                Some(acc.max(bmax))
            });
            if let (Some(lit_max), Some(bytes_max)) = (lit_max, bytes_max) {
                required_guard_max_bytes = Some(lit_max.max(bytes_max));
            }
            if required_guard_max_bytes_ascii.is_none() && !opts.bytes {
                let lit_max_ascii = start_anchored_required_max_bytes(root, true, &|node| {
                    best_mandatory_literal_alternation_with_limit(
                        node,
                        !opts.bytes,
                        count_literal_alt_limit,
                    )
                    .as_ref()
                        == Some(&literals)
                });
                let bytes_max_ascii = independent_bytes.iter().try_fold(0usize, |acc, &byte| {
                    let bmax = start_anchored_required_max_bytes(root, true, &|node| {
                        required_ascii_bytes(node).contains(&byte)
                    })?;
                    Some(acc.max(bmax))
                });
                if let (Some(lit_max), Some(bytes_max)) = (lit_max_ascii, bytes_max_ascii) {
                    required_guard_max_bytes_ascii = Some(lit_max.max(bytes_max));
                }
            }
        }
        let byte_guard = |skip: Option<u8>| {
            let guards = independent_bytes
                .iter()
                .filter(|&&byte| Some(byte) != skip)
                .enumerate()
                .map(|(index, byte)| {
                    let byte = Literal::u8_suffixed(*byte);
                    if index == 0 {
                        quote! {
                            if !#rt::contains_byte(bytes, 0, #byte) {
                                return 0;
                            }
                        }
                    } else {
                        quote! {
                            if bytes.len() >= 128 && !#rt::contains_byte(bytes, 0, #byte) {
                                return 0;
                            }
                        }
                    }
                });
            quote! { #(#guards)* }
        };
        let independent_guard = byte_guard(None);
        let independent_guard_after_start = byte_guard(count_start_byte);
        if strategy == SearchStrategy::BranchCandidates {
            branch_candidate_count_guard = Some(independent_guard.clone());
            branch_candidate_present.clone_from(&required_present);
        }
        let begins_at_start = |branch: &Node| {
            matches!(
                branch,
                Node::Concatenate(parts)
                    if matches!(parts.first(), Some(Node::Anchor(AnchorKind::Beginning)))
            )
        };
        let mixed_anchors = matches!(
            root,
            Node::Alternate(branches)
                if branches.len() == 2
                    && begins_at_start(&branches[0]) != begins_at_start(&branches[1])
        );
        let compact_literals = if opts.heuristics
            && opts.semantic_profile.dialect == Dialect::Rust
            && !opts.bytes
            && !opts.right_to_left
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && mixed_anchors
            && literals.len() == 2
            && literals.iter().all(|literal| literal.is_ascii())
        {
            literals
                .iter()
                .find(|literal| {
                    literal.len() >= 2
                        && literals
                            .iter()
                            .all(|other| other.contains(literal.as_str()))
                })
                .map_or(literals.as_slice(), std::slice::from_ref)
        } else {
            literals.as_slice()
        };
        let literal_guard = if compact_literals.len() < literals.len() {
            let literal = Literal::byte_string(compact_literals[0].as_bytes());
            quote! {
                static REQUIRED_LITERAL: #rt::OnceLock<#rt::Substring> =
                    #rt::OnceLock::new();
                if REQUIRED_LITERAL
                    .get_or_init(|| #rt::Substring::new_count_prefix(#literal))
                    .find_with_probe(bytes, 0)
                    .is_none()
                {
                    return 0;
                }
            }
        } else {
            emit_contextual_required_literal_guard(
                root,
                opts,
                &literals,
                &quote! { 0 },
                &quote! { return 0; },
                true,
            )
        };
        if let [literal] = literals.as_slice() {
            let needle = literal_needle(opts.bytes, literal);
            let has_selective_context = !opts.bytes
                && !opts.right_to_left
                && opts.heuristics
                && !has_match_start_reset(root)
                && literal.is_ascii()
                && contextual_literal_edges(root, literal.as_bytes()).is_some_and(
                    |(before, after)| {
                        selective_context_class(&before).is_some()
                            || selective_context_class(&after).is_some()
                    },
                );
            if let Some(gate_literal) = &count_gate_literal
                && strategy != SearchStrategy::ClassRun
                && needle == *gate_literal
            {
                let minimum = if literal.len() <= 2 {
                    quote! { MIN_LEN }
                } else if has_selective_context {
                    quote! { 64 }
                } else {
                    quote! { 256 }
                };
                // A contextual test rejects starts that the plain literal probe
                // admits; otherwise wait until the haystack is long enough to
                // pay for scanning ahead of `is_ascii`.
                gated_base_required_count_guard = Some(quote! {
                    #independent_guard
                    if bytes.len() >= #minimum {
                        #literal_guard
                    }
                });
            }
            if opts.heuristics
                && opts.forced_backend.is_none()
                && opts.forced_operation.is_none()
                && !opts.right_to_left
                && !node_nullable(root)
                && needle.len() >= 2
                && hybrid_dfa
                    .as_ref()
                    .is_none_or(|dfa| dfa.start_literals.is_some())
                && let StartOpt::Literal(start_literal) = compute_start_opt(root, opts.bytes)
                && literal_needle(opts.bytes, &start_literal.iter().collect::<String>()) == needle
            {
                if !has_selective_context {
                    span_base_required_count_guard = Some(independent_guard.clone());
                } else if compact_literals.len() == literals.len() {
                    let context_only = emit_contextual_required_literal_guard_without_standard(
                        root,
                        opts,
                        &literals,
                        &quote! { 0 },
                        &quote! { return 0; },
                        true,
                    );
                    span_base_required_count_guard = Some(quote! {
                        #independent_guard
                        #context_only
                    });
                }
            }
        } else if opts.heuristics
            && opts.forced_backend.is_none()
            && opts.forced_operation.is_none()
            && !opts.right_to_left
            && !node_nullable(root)
            && literals.len() >= 2
            && let StartOpt::Literals {
                literals: start_literals,
                ci: false,
            } = compute_start_opt(root, opts.bytes)
            && start_literals.len() == literals.len()
            && start_literals.iter().all(|start_literal| {
                let needle = literal_needle(opts.bytes, start_literal);
                literals
                    .iter()
                    .any(|literal| literal_needle(opts.bytes, literal) == needle)
            })
        {
            span_base_required_count_guard = Some(independent_guard.clone());
        }
        if hybrid_dfa.as_ref().is_some_and(|dfa| {
            dfa.start_literals.is_some() && super::dfa::walk_scans_start_literals(&dfa.forward)
        }) && !opts.right_to_left
            && crate::reduce::min_length(root) > 0
            && !guarded_forward_end
            && required_literal_alternation.as_ref() == Some(&literals)
        {
            spanned_base_required_count_guard = Some(independent_guard.clone());
        }
        if !literal_guard.is_empty()
            && let Some((first, rest)) = literals.split_first()
        {
            required_present.extend(
                first
                    .bytes()
                    .filter(|byte| rest.iter().all(|literal| literal.as_bytes().contains(byte))),
            );
        }
        let second_literal_guard =
            if !literals.is_empty() && !opts.bytes && !opts.right_to_left && opts.heuristics {
                let non_dfa = non_dfa_count;
                let max_extra = if non_dfa { 2 } else { 1 };
                let mut candidates: Vec<String> = required_literals(root)
                    .into_iter()
                    .filter(|other| {
                        other.len() >= 2
                            && other.is_ascii()
                            && !literals.iter().any(|lit| {
                                lit.contains(other.as_str()) || other.contains(lit.as_str())
                            })
                    })
                    .collect();
                candidates.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
                candidates.dedup();
                let mut chosen: Vec<String> = Vec::new();
                for candidate in candidates {
                    if chosen.iter().any(|prev| {
                        prev.contains(candidate.as_str()) || candidate.contains(prev.as_str())
                    }) {
                        continue;
                    }
                    chosen.push(candidate);
                    if chosen.len() == max_extra {
                        break;
                    }
                }
                let emit_short_probe_check = |needle: &str| {
                    let raw = needle.as_bytes();
                    let (probe_offset, &probe_byte) = raw
                        .iter()
                        .enumerate()
                        .min_by_key(|&(_, &byte)| {
                            (byte_rank(byte), punctuation_selectivity_tier(byte))
                        })
                        .expect("non-empty literal");
                    let lit = Literal::byte_string(raw);
                    let probe_lit = Literal::u8_unsuffixed(probe_byte);
                    let offset_lit = Literal::usize_unsuffixed(probe_offset);
                    let edges = contextual_literal_edges(root, raw).and_then(|(before, after)| {
                        let prev = selective_context_class(&before);
                        let next = selective_context_class(&after);
                        (prev.is_some() || next.is_some()).then_some((prev, next))
                    });
                    if let Some((prev, next)) = edges {
                        let require_prev = prev.is_some();
                        let (prev_mask, prev_high) = prev.unwrap_or((u128::MAX, true));
                        let require_next = next.is_some();
                        let (next_mask, next_high) = next.unwrap_or((u128::MAX, true));
                        let prev_mask = Literal::u128_suffixed(prev_mask);
                        let next_mask = Literal::u128_suffixed(next_mask);
                        quote! {
                            if !#rt::contains_short_literal_probe_edges(
                                bytes,
                                0,
                                #lit,
                                #probe_lit,
                                #offset_lit,
                                #require_prev,
                                #prev_mask,
                                #prev_high,
                                #require_next,
                                #next_mask,
                                #next_high,
                            ) {
                                return 0;
                            }
                        }
                    } else {
                        quote! {
                            if !#rt::contains_short_literal_probe(
                                bytes,
                                0,
                                #lit,
                                #probe_lit,
                                #offset_lit,
                            ) {
                                return 0;
                            }
                        }
                    }
                };
                let primary_short_edge_check = (non_dfa
                    && literals.len() == 1
                    && literals[0].len() >= 2
                    && literals[0].is_ascii())
                .then(|| {
                    let raw = literals[0].as_bytes();
                    let (before, after) = contextual_literal_edges(root, raw)?;
                    let prev = selective_context_class(&before);
                    let next = selective_context_class(&after);
                    if prev.is_none() && next.is_none() {
                        return None;
                    }
                    let check = emit_short_probe_check(&literals[0]);
                    Some(quote! {
                        if bytes.len() < 512 {
                            #check
                        }
                    })
                })
                .flatten();
                let checks = chosen.into_iter().enumerate().map(|(idx, extra)| {
                    let lit = Literal::byte_string(extra.as_bytes());
                    let static_name = if idx == 0 {
                        Ident::new("REQUIRED_LITERAL_SECOND", Span::call_site())
                    } else {
                        Ident::new("REQUIRED_LITERAL_THIRD", Span::call_site())
                    };
                    let short_check = emit_short_probe_check(&extra);
                    let long_check = quote! {
                        static #static_name: #rt::OnceLock<#rt::Substring> =
                            #rt::OnceLock::new();
                        if #static_name
                            .get_or_init(|| #rt::Substring::new_count_prefix(#lit))
                            .find_with_probe(bytes, 0)
                            .is_none()
                        {
                            return 0;
                        }
                    };
                    if non_dfa {
                        quote! {
                            if bytes.len() < 512 {
                                #short_check
                            } else {
                                #long_check
                            }
                        }
                    } else {
                        quote! {
                            if bytes.len() >= 512 {
                                #long_check
                            } else if bytes.len() >= 128 {
                                #short_check
                            }
                        }
                    }
                });
                quote! {
                    #primary_short_edge_check
                    #(#checks)*
                }
            } else {
                TokenStream::new()
            };
        if !second_literal_guard.is_empty() {
            if let Some(guard) = gated_base_required_count_guard.as_mut() {
                *guard = quote! {
                    #guard
                    #second_literal_guard
                };
            }
            if let Some(guard) = span_base_required_count_guard.as_mut() {
                *guard = quote! {
                    #guard
                    #second_literal_guard
                };
            }
        }
        (
            quote! {
                #independent_guard
                #literal_guard
                #second_literal_guard
            },
            quote! {
                #independent_guard_after_start
                #literal_guard
                #second_literal_guard
            },
        )
    } else if !count_required_bytes.is_empty() {
        required_present.clone_from(&count_required_bytes);
        required_scanned.clone_from(&count_required_bytes);
        let bounded_end = (!opts.right_to_left && !has_end_literal_count_guard)
            .then(|| end_anchored_max_match_bytes(root, opts.bytes))
            .flatten()
            .filter(|_| !requires_runtime_budget(root));
        if required_guard_max_bytes.is_none() && anchored && !opts.right_to_left {
            let bytes_max = count_required_bytes.iter().try_fold(0usize, |acc, &byte| {
                let bmax = start_anchored_required_max_bytes(root, opts.bytes, &|node| {
                    required_ascii_bytes(node).contains(&byte)
                })?;
                Some(acc.max(bmax))
            });
            let folded_max = if folded_required_count_guard.is_empty() {
                Some(0)
            } else {
                start_anchored_required_max_bytes(root, opts.bytes, &|node| {
                    best_mandatory_folded_literal_set(node).is_some()
                })
            };
            if let (Some(bytes_max), Some(folded_max)) = (bytes_max, folded_max) {
                required_guard_max_bytes = Some(bytes_max.max(folded_max));
            }
        }
        let zero = bounded_end.map_or_else(
            || quote! { 0 },
            |max| {
                let max = Literal::usize_unsuffixed(max);
                quote! { bytes.len().saturating_sub(#max) }
            },
        );
        let successors = if opts.right_to_left {
            Vec::new()
        } else {
            required_byte_successors(root)
        };
        // Only a line terminator stop reliably ends the scan early. A rarer
        // stop byte leaves it reading the whole haystack, where a short walk
        // from the anchor settles most answers first.
        required_guard_bounded_bytes = folded_required_count_guard.is_empty()
            && count_required_bytes.iter().all(|&byte| {
                start_anchored_required_byte_stops(root, opts, byte).contains(&opts.line_terminator)
            });
        let disjoint_class_guard = (opts.heuristics
            && !opts.bytes
            && !opts.right_to_left
            && count_required_bytes.len() == 1
            && {
                let single = count_required_bytes[0];
                single.is_ascii_whitespace()
                    || single.is_ascii_digit()
                    || single.is_ascii_lowercase()
            })
        .then(|| {
            let single = count_required_bytes[0];
            let structural = required_character_classes(root);
            opts.required_facts
                .classes
                .iter()
                .chain(structural.iter())
                .filter(|class| !class.contains(char::from(single)))
                .filter(|class| !end_literal_proven.chars().any(|c| class.contains(c)))
                .filter_map(|class| {
                    let (ranges, include_high) = class_run_ranges(class)?;
                    if ranges.is_empty() || ranges.len() > 16 {
                        return None;
                    }
                    let ascii_count: usize = ranges
                        .iter()
                        .map(|&(lo, hi)| usize::from(hi - lo) + 1)
                        .sum();
                    (ascii_count <= 64).then_some((ranges, include_high, ascii_count))
                })
                .min_by_key(|&(_, include_high, ascii_count)| (include_high, ascii_count))
                .map(|(ranges, include_high, ascii_count)| {
                    if !include_high && ascii_count <= 3 {
                        let needles: Vec<_> = ranges
                            .iter()
                            .flat_map(|&(lo, hi)| lo..=hi)
                            .map(Literal::u8_suffixed)
                            .collect();
                        quote! {
                            if bytes.len().saturating_sub(#zero) >= 128
                                && #rt::find_byte_set(bytes, #zero, &[#(#needles),*]).is_none()
                            {
                                return 0;
                            }
                        }
                    } else {
                        let mask = ranges
                            .iter()
                            .flat_map(|&(lo, hi)| lo..=hi.min(0x7F))
                            .fold(0u128, |mask, byte| mask | (1u128 << byte));
                        let mask = Literal::u128_suffixed(mask);
                        let range_lits = ranges.iter().map(|&(lo, hi)| {
                            let lo = Literal::u8_suffixed(lo);
                            let hi = Literal::u8_suffixed(hi);
                            quote! { (#lo, #hi) }
                        });
                        let first_check = if include_high {
                            quote! { first >= 0x80 || ((#mask >> first) & 1 != 0) }
                        } else {
                            quote! { first < 0x80 && ((#mask >> first) & 1 != 0) }
                        };
                        quote! {
                            if bytes.len().saturating_sub(#zero) >= 128 {
                                let first = bytes[#zero];
                                if !(#first_check) {
                                    static REQUIRED_DISJOINT_CLASS: #rt::OnceLock<
                                        #rt::RangeScanner,
                                    > = #rt::OnceLock::new();
                                    if REQUIRED_DISJOINT_CLASS
                                        .get_or_init(|| {
                                            #rt::RangeScanner::new(
                                                &[#(#range_lits),*],
                                                #include_high,
                                            )
                                        })
                                        .find(bytes, #zero)
                                        .is_none()
                                    {
                                        return 0;
                                    }
                                }
                            }
                        }
                    }
                })
        })
        .flatten();
        let byte_guard = |skip: Option<u8>| {
            let present = count_required_bytes
                .iter()
                .enumerate()
                .filter(|&(_, &byte)| Some(byte) != skip)
                .map(|(index, &byte)| {
                    let stops = start_anchored_required_byte_stops(root, opts, byte);
                    // Reject another absent required byte before retrying a
                    // pair whose first candidate failed.
                    let later_bytes = count_required_bytes[index + 1..]
                        .iter()
                        .filter(|&&other| Some(other) != skip)
                        .map(|&other| {
                            let stops = start_anchored_required_byte_stops(root, opts, other);
                            required_byte_present(rt, &zero, &Literal::u8_suffixed(other), &stops)
                        });
                    let retry_guard = quote! { true #(&& #later_bytes)* };
                    successors
                        .iter()
                        .find(|(seen, _)| *seen == byte)
                        .and_then(|(_, class)| {
                            required_pair_present(rt, &zero, byte, class, &stops, &retry_guard)
                        })
                        .unwrap_or_else(|| {
                            required_byte_present(rt, &zero, &Literal::u8_suffixed(byte), &stops)
                        })
                });
            quote! {
                #(
                    if !#present {
                        return 0;
                    }
                )*
                #folded_required_count_guard
                #disjoint_class_guard
            }
        };
        (byte_guard(None), byte_guard(count_start_byte))
    } else if !count_required_classes.is_empty() {
        let bounded_end = (!opts.bytes && !opts.right_to_left && !has_end_literal_count_guard)
            .then(|| end_anchored_max_match_bytes(root, opts.bytes))
            .flatten()
            .filter(|_| !requires_runtime_budget(root));
        if bounded_end.is_none() {
            required_guard_stops = start_anchored_stop_bytes(root, opts);
        }
        if required_guard_max_bytes.is_none() && anchored && !opts.right_to_left {
            let classes_max = count_required_classes
                .iter()
                .try_fold(0usize, |acc, class| {
                    let cmax = start_anchored_required_max_bytes(root, opts.bytes, &|node| {
                        RequiredFacts::analyze(node, opts.bytes, opts.heuristics)
                            .classes
                            .iter()
                            .any(|candidate| candidate == *class)
                    })?;
                    Some(acc.max(cmax))
                });
            let folded_max = if folded_required_count_guard.is_empty() {
                Some(0)
            } else {
                start_anchored_required_max_bytes(root, opts.bytes, &|node| {
                    best_mandatory_folded_literal_set(node).is_some()
                })
            };
            if let (Some(classes_max), Some(folded_max)) = (classes_max, folded_max) {
                required_guard_max_bytes = Some(classes_max.max(folded_max));
            }
        }
        let required_start = bounded_end.map_or_else(
            || quote! { 0 },
            |max| {
                let max = Literal::usize_unsuffixed(max);
                quote! { bytes.len().saturating_sub(#max) }
            },
        );
        let align_start = bounded_end.map(|_| {
            quote! {
                while required_at < bytes.len() && bytes[required_at] & 0xC0 == 0x80 {
                    required_at += 1;
                }
            }
        });
        // A literal every match holds in some case, whose search finds a
        // short haystack without it for the cost of one byte scan.
        let mandatory_literals = best_mandatory_folded_literal_set(root).unwrap_or_default();
        let mandatory_folded_prefix = extract_lit(root).and_then(|(prefix, folded)| {
            (folded && prefix.len() >= 2 && prefix.iter().all(char::is_ascii))
                .then(|| prefix.into_iter().collect::<String>())
        });
        let covered_by_folded_literal = |needles: &[u8]| {
            let covers = |literal: &str| {
                literal.bytes().any(|byte| {
                    needles
                        .iter()
                        .any(|needle| needle.eq_ignore_ascii_case(&byte))
                })
            };
            (!mandatory_literals.is_empty() && mandatory_literals.iter().all(|l| covers(l)))
                || mandatory_folded_prefix.as_deref().is_some_and(covers)
        };
        let count_start_class_mask =
            (opts.heuristics && !opts.bytes && !opts.right_to_left && count_start_byte.is_none())
                .then(|| bounded_required_ascii_class(root).map(|(mask, _)| mask))
                .flatten();
        let rarest_short_skip = (!folded_required_count_guard.is_empty()
            && bounded_end.is_none()
            && (!mandatory_literals.is_empty() || mandatory_folded_prefix.is_some()))
        .then(|| {
            count_required_classes
                .iter()
                .enumerate()
                .filter_map(|(index, required_class)| {
                    let needles = first_set_bytes(slice::from_ref(required_class))?;
                    let covered = covered_by_folded_literal(&needles);
                    let rank = needles
                        .iter()
                        .copied()
                        .map(byte_rank)
                        .max()
                        .unwrap_or(u16::MAX);
                    covered.then_some((rank, index))
                })
                .min()
                .map(|(_, index)| index)
        })
        .flatten();
        let class_guards = count_required_classes
            .iter()
            .copied()
            .enumerate()
            .map(|(class_index, required_class)| {
                if let Some(needles) = first_set_bytes(slice::from_ref(required_class)) {
                    // A scan for bytes that each mandatory literal holds only
                    // repeats, below 64 bytes, the search for the literal.
                    let short_skip =
                        bounded_end.is_none() && covered_by_folded_literal(&needles);
                    if short_skip
                        && let Some(keep) = rarest_short_skip
                        && class_index != keep
                    {
                        return (true, TokenStream::new());
                    }
                    if let [needle] = needles.as_slice()
                        && !short_skip
                    {
                        required_present.push(*needle);
                        required_scanned.push(*needle);
                    }
                    let proven = bounded_end.is_none()
                        && count_start_byte.is_some_and(|start| needles == [start]);
                    if bounded_end.is_none()
                        && let Some(guard) =
                            emit_sparse_prefix_count_guard(opts, &needles, &required_start)
                    {
                        return (proven, guard);
                    }
                    let needles = needles.iter().map(|byte| Literal::u8_suffixed(*byte));
                    let long = short_skip.then(|| quote! { bytes.len() >= 64 && });
                    return (
                        proven,
                        quote! {
                            if #long #rt::scan_to(bytes, #required_start, &[#(#needles),*]) == bytes.len() {
                                return 0;
                            }
                        },
                    );
                }
                // A wider ASCII class is scanned as *ranges* rather than as a
                // needle list. `scan_to` vectorizes one, two or three stop bytes
                // and nothing more: past three it degrades to
                // `iter().position(|b| stops.contains(b))`, which reads every
                // byte once per needle. `[0-9]` expanded to ten needles, so the
                // guard `prefilter/none-miss` runs before counting went from one
                // pass to ten and the case rose 7.7x -- a scan that exists to
                // save work costing more than the work it saves. `RangeScanner`
                // answers the same membership question in one vectorized pass,
                // and is the same scanner the matcher's own leading-run scan
                // uses, so the guard and the loop behind it agree by
                // construction.
                if let Some((ranges, include_high)) = class_run_ranges(required_class) {
                    let range_literals = ranges.iter().map(|(low, high)| {
                        let low = Literal::u8_suffixed(*low);
                        let high = Literal::u8_suffixed(*high);
                        quote! { (#low, #high) }
                    });
                    let minimum = required_class_run_minimum(root, required_class).min(32);
                    if !include_high && (3..=32).contains(&minimum) {
                        let minimum = Literal::usize_unsuffixed(minimum as usize);
                        let overlong_word_guard = emit_short_overlong_word_run_guard(root, opts);
                        return (
                            false,
                            quote! {
                                #overlong_word_guard
                                static REQUIRED_RUN: #rt::OnceLock<#rt::RangeScanner> =
                                    #rt::OnceLock::new();
                                let required_run = REQUIRED_RUN.get_or_init(|| {
                                    #rt::RangeScanner::new(&[#(#range_literals),*], false)
                                });
                                if required_run.find_run(bytes, #required_start, #minimum).is_none() {
                                    return 0;
                                }
                            },
                        );
                    }
                    // A wide class usually holds the first byte, which a mask
                    // test finds for less than the scanner's vector setup.
                    let mask = ranges
                        .iter()
                        .flat_map(|&(low, high)| low..=high.min(0x7F))
                        .fold(0u128, |mask, byte| mask | 1 << byte);
                    let proven_by_class_start = bounded_end.is_none()
                        && !include_high
                        && count_start_class_mask.is_some_and(|m| m & !mask == 0);
                    let mask = Literal::u128_suffixed(mask);
                    let high_mask =
                        Literal::u128_suffixed(if include_high { u128::MAX } else { 0 });
                    let high_member = if include_high {
                        quote! { byte >= 0x80 || }
                    } else {
                        quote! { byte < 0x80 && }
                    };
                    let predecessor = (opts.semantic_profile.dialect == Dialect::Rust
                        && opts.heuristics
                        && !opts.bytes
                        && !opts.right_to_left
                        && opts.forced_backend.is_none()
                        && opts.forced_operation.is_none()
                        && bounded_end.is_none()
                        && !requires_runtime_budget(root))
                    .then(|| short_ascii_class_predecessor(root, required_class))
                    .flatten();
                    let short_class_guard = if let Some((previous, minimum)) = predecessor {
                        let previous = Literal::u128_suffixed(previous);
                        let minimum = Literal::usize_unsuffixed(minimum);
                        quote! {
                            let ::core::option::Option::Some(mut required_at) =
                                SHORT_REQUIRED_CLASS.find(bytes, #required_start)
                            else {
                                return 0;
                            };
                            loop {
                                if required_at >= #minimum
                                    && bytes[required_at - #minimum..required_at]
                                        .iter().all(|&byte| {
                                            byte < 0x80 && (#previous >> byte) & 1 != 0
                                        })
                                {
                                    break;
                                }
                                let ::core::option::Option::Some(next) =
                                    SHORT_REQUIRED_CLASS.find(bytes, required_at + 1)
                                else {
                                    return 0;
                                };
                                required_at = next;
                            }
                        }
                    } else {
                        quote! {
                            if SHORT_REQUIRED_CLASS.find(bytes, #required_start).is_none() {
                                return 0;
                            }
                        }
                    };
                    let skip_short_secondary = (class_index > 0
                        || (bounded_end.is_none()
                            && emit_short_prefix_count_guard(root, opts).is_some()))
                        && predecessor.is_none()
                        && opts.dfa.is_some();
                    if skip_short_secondary {
                        return (
                            proven_by_class_start,
                            quote! {
                                if bytes.len() > 128
                                    && !bytes
                                        .get(#required_start)
                                        .is_some_and(|&byte| #high_member (#mask >> byte) & 1 != 0)
                                {
                                    static REQUIRED_CLASS: #rt::OnceLock<#rt::RangeScanner> =
                                        #rt::OnceLock::new();
                                    let required_class = REQUIRED_CLASS.get_or_init(|| {
                                        #rt::RangeScanner::new(&[#(#range_literals),*], #include_high)
                                    });
                                    if required_class.find(bytes, #required_start).is_none() {
                                        return 0;
                                    }
                                }
                            },
                        );
                    }
                    return (
                        proven_by_class_start,
                        quote! {
                            if !bytes
                                .get(#required_start)
                                .is_some_and(|&byte| #high_member (#mask >> byte) & 1 != 0)
                            {
                                if bytes.len() <= 128 {
                                    const SHORT_REQUIRED_CLASS: #rt::ByteClass =
                                        #rt::ByteClass::new(#mask, #high_mask);
                                    #short_class_guard
                                } else {
                                    static REQUIRED_CLASS: #rt::OnceLock<#rt::RangeScanner> =
                                        #rt::OnceLock::new();
                                    let required_class = REQUIRED_CLASS.get_or_init(|| {
                                        #rt::RangeScanner::new(&[#(#range_literals),*], #include_high)
                                    });
                                    if required_class.find(bytes, #required_start).is_none() {
                                        return 0;
                                    }
                                }
                            }
                        },
                    );
                }
                if let Some(guard) = emit_required_class_presence(
                    &em,
                    required_class,
                    root,
                    opts,
                    &required_start,
                    &quote! { return 0; },
                    true,
                ) {
                    return (false, guard);
                }
                let required_test = em.class_test(required_class, &quote! { ch });
                (
                    false,
                    quote! {
                        {
                            let mut required_at = #required_start;
                            #align_start
                            let mut required_found = false;
                            while required_at < bytes.len() {
                                let (ch, width) = #rt::decode_char(bytes, required_at);
                                if #required_test {
                                    required_found = true;
                                    break;
                                }
                                required_at += width;
                            }
                            if !required_found {
                                return 0;
                            }
                        }
                    },
                )
            })
            .collect::<Vec<_>>();
        let class_pair = (opts.heuristics
            && bounded_end.is_none()
            && !opts.bytes
            && !opts.right_to_left
            && !has_match_start_reset(root)
            && !requires_runtime_budget(root)
            && count_required_classes
                .iter()
                .all(|class| required_class_run_minimum(root, class) < 3))
        .then(|| required_ascii_class_pair(root))
        .flatten()
        .filter(|&(left, right)| {
            mandatory_literals.is_empty()
                || !mandatory_literals.iter().all(|literal| {
                    literal.as_bytes().windows(2).any(|pair| {
                        pair[0] < 128
                            && pair[1] < 128
                            && (left >> pair[0]) & 1 != 0
                            && (right >> pair[1]) & 1 != 0
                    })
                })
        });
        let fuse_at = class_guards
            .iter()
            .enumerate()
            .position(|(index, (proven, _))| {
                !proven
                    && first_set_bytes(slice::from_ref(count_required_classes[index]))
                        .is_none_or(|needles| needles.len() != 1)
            });
        let class_guards = class_guards
            .into_iter()
            .enumerate()
            .map(|(index, (proven, guard))| {
                let guard = if let Some((left, right)) = class_pair
                    && Some(index) == fuse_at
                {
                    let left = Literal::u128_suffixed(left);
                    let right = Literal::u128_suffixed(right);
                    quote! {
                        if bytes.len() >= 128 {
                            const REQUIRED_CLASS_PAIR_LEFT: #rt::ByteClass =
                                #rt::ByteClass::new(#left, 0);
                            const REQUIRED_CLASS_PAIR_RIGHT: #rt::ByteClass =
                                #rt::ByteClass::new(#right, 0);
                            if REQUIRED_CLASS_PAIR_LEFT.find_adjacent_where(
                                &REQUIRED_CLASS_PAIR_RIGHT, bytes, 0, |_| true,
                            ).is_none() {
                                return 0;
                            }
                        } else {
                            #guard
                        }
                    }
                } else {
                    guard
                };
                (proven, guard)
            })
            .collect::<Vec<_>>();
        let all_guards = class_guards.iter().map(|(_, guard)| guard);
        let unproven_guards = class_guards
            .iter()
            .filter(|(proven, _)| !proven)
            .map(|(_, guard)| guard);
        (
            quote! {
                #( #all_guards )*
                #folded_required_count_guard
            },
            quote! {
                #( #unproven_guards )*
                #folded_required_count_guard
            },
        )
    } else {
        required_guard_stops = start_anchored_stop_bytes(root, opts);
        if required_guard_max_bytes.is_none()
            && anchored
            && !opts.right_to_left
            && !folded_required_count_guard.is_empty()
        {
            required_guard_max_bytes =
                start_anchored_required_max_bytes(root, opts.bytes, &|node| {
                    best_mandatory_folded_literal_set(node).is_some()
                });
        }
        (
            folded_required_count_guard.clone(),
            folded_required_count_guard,
        )
    };
    let conditional_required_unit = anchored.then(|| leading_unbounded_unit(root)).flatten();
    // The bytes the conditional guards test, which only guards under the
    // same condition may skip.
    let conditional_present = conditional_required_unit
        .map(|_| {
            required_scanned.clear();
            (
                mem::take(&mut required_present),
                mem::take(&mut branch_candidate_present),
            )
        })
        .unwrap_or_default();
    let required_count_present = required_present.clone();
    required_present.extend(
        literal_needle(opts.bytes, &end_literal_proven)
            .into_iter()
            .filter(u8::is_ascii),
    );
    let (short_prefix_count_guard, early_prefix) = emit_short_prefix_count_guard(root, opts)
        .map_or((None, false), |(guard, early)| (Some(guard), early));
    let prefix_count_start = (short_prefix_count_guard.is_some()
        && required_guard_stops.is_empty()
        && conditional_required_unit.is_none()
        && !requires_runtime_budget(root))
    .then(|| quote! { _prefix_count_start });
    let prefix_first = count_start_byte.is_some() || early_prefix;
    let prefix_before_required = prefix_first.then_some(&short_prefix_count_guard);
    let prefix_after_required = (!prefix_first).then_some(&short_prefix_count_guard);
    let long_alternative_prefix_guard = emit_long_alternative_prefix_count_guard(root, opts);
    let independent_prefix_count_guard = emit_independent_prefix_count_guard(root, opts);
    let repeated_unicode_class_guard = emit_repeated_unicode_prefix_class_guard(&em, root, opts);
    let min_match_bytes = crate::reduce::min_length(root);
    let whole_start_bounded = (anchored && !opts.right_to_left)
        && start_anchored_max_match_bytes(root, opts.bytes).is_some();
    let extra_guards_empty = short_prefix_count_guard.is_none()
        && literal_run_alternation_count_guard.is_empty()
        && anchored_alternation_count_guard.is_empty()
        && independent_prefix_count_guard.is_none()
        && repeated_unicode_class_guard.is_none()
        && long_alternative_prefix_guard.is_empty();
    let effective_guard_max_bytes =
        required_guard_max_bytes.filter(|_| whole_start_bounded || extra_guards_empty);
    let effective_guard_max_bytes_ascii =
        required_guard_max_bytes_ascii.filter(|_| whole_start_bounded || extra_guards_empty);
    let wrap_required_count_guard = |base_required_count_guard: TokenStream| {
        let independent_prefix =
            (!base_required_count_guard.is_empty()).then_some(&independent_prefix_count_guard);
        let required_count_guard = quote! {
            #prefix_before_required
            #literal_run_alternation_count_guard
            #anchored_alternation_count_guard
            #independent_prefix
            #repeated_unicode_class_guard
            #base_required_count_guard
            #prefix_after_required
            #long_alternative_prefix_guard
        };
        let required_count_guard =
            if required_guard_stops.is_empty() || required_count_guard.is_empty() {
                required_count_guard
            } else {
                let stops = required_guard_stops
                    .iter()
                    .map(|&stop| Literal::u8_suffixed(stop));
                quote! {
                    {
                        let bytes = #rt::stop_prefix(bytes, &[#(#stops),*]);
                        #required_count_guard
                    }
                }
            };
        let required_count_guard = if let Some(max) = effective_guard_max_bytes
            && !required_count_guard.is_empty()
        {
            let max_lit = Literal::usize_unsuffixed(max);
            let align = (!opts.bytes).then(|| {
                quote! {
                    while end < bytes.len() && bytes[end] & 0xC0 == 0x80 {
                        end += 1;
                    }
                }
            });
            let ascii_clamp = effective_guard_max_bytes_ascii
                .filter(|&max_ascii| max_ascii < max)
                .map(|max_ascii| {
                    let max_ascii = Literal::usize_unsuffixed(max_ascii);
                    quote! {
                        let end = if #rt::is_ascii(&bytes[..end]) {
                            end.min(#max_ascii)
                        } else {
                            end
                        };
                    }
                });
            quote! {
                {
                    let mut end = bytes.len().min(#max_lit);
                    #align
                    #ascii_clamp
                    let bytes = &bytes[..end];
                    #required_count_guard
                }
            }
        } else {
            required_count_guard
        };
        let required_count_guard = if let Some(unit) = conditional_required_unit
            && !required_count_guard.is_empty()
        {
            let test = em.unit_test(unit, &quote! { ch });
            quote! {
                if !bytes.is_empty() {
                    let (ch, _) = #rt::decode_char(bytes, 0);
                    if #test {
                        #required_count_guard
                    }
                }
            }
        } else {
            required_count_guard
        };
        let whole_ascii_count_guard = emit_whole_ascii_count_guard(root, rt);
        let combined = quote! {
            #whole_ascii_count_guard
            #required_count_guard
        };
        if min_match_bytes > 0 && !combined.is_empty() {
            let min_len_lit = Literal::usize_unsuffixed(min_match_bytes as usize);
            quote! {
                if bytes.len() < #min_len_lit {
                    return 0;
                }
                #combined
            }
        } else {
            combined
        }
    };
    let required_count_guard = wrap_required_count_guard(base_required_count_guard);
    let gated_required_count_guard = gated_base_required_count_guard.map(wrap_required_count_guard);
    let span_required_count_guard = span_base_required_count_guard.map(wrap_required_count_guard);
    // A guard that reads only a prefix of the haystack can fail sooner than
    // the span search's test of the whole haystack.
    let spanned_required_count_guard = spanned_base_required_count_guard
        .filter(|_| required_guard_stops.is_empty())
        .map(wrap_required_count_guard);
    let count_guard_after_start = count_start_byte.map(|byte| {
        (
            byte,
            wrap_required_count_guard(base_count_guard_after_start.clone()),
        )
    });
    let count_guard_after_class_start = count_start_byte
        .is_none()
        .then(|| wrap_required_count_guard(base_count_guard_after_start));
    let branch_candidate_count_guard = branch_candidate_count_guard.map(wrap_required_count_guard);

    // Forward iteration helper for forward patterns; for RTL, `run_from(bytes, end)`
    // returns the rightmost match whose end is `<= end`.
    // The memo outlives the start-position loop on purpose. A memoized function's
    // answer depends only on its position, so a suffix that failed stays failed no
    // matter which start position led there; sharing one table across every
    // attempt is what keeps an unanchored search over an ambiguous pattern from
    // redoing the whole search at each start.
    let nmemo = Literal::usize_unsuffixed(em.memo_points);
    let memo_decl = if em.memo {
        quote! { let mut memo = #rt::Memo::new(#nmemo, bytes.len()); }
    } else {
        quote! {}
    };
    let search_state_decl = if em.budget {
        TokenStream::new()
    } else {
        memo_decl.clone()
    };
    let ctx_fields = [
        em.memo.then(|| quote! { memo: &mut memo, }),
        em.budget.then(|| quote! { budget: &budget, }),
    ];
    let entry_arg = if em.trampoline && (em.memo || em.budget) {
        quote! {
            |b: &[u8], c: &mut Caps, s: usize| {
                let mut ctx = Ctx { caps: &mut *c, #(#ctx_fields)* };
                run_cps(b, &mut ctx, #entry, s)
            }
        }
    } else if em.trampoline {
        quote! {
            |b: &[u8], c: &mut Caps, s: usize| run_cps(b, c, #entry, s)
        }
    } else if em.memo || em.budget {
        quote! {
            |b: &[u8], c: &mut Caps, s: usize| {
                let mut ctx = Ctx { caps: &mut *c, #(#ctx_fields)* };
                #entry(b, &mut ctx, s)
            }
        }
    } else {
        quote! { #entry }
    };
    let invocation_init = em.invocation_start.map(|slot| {
        quote! { c[#slot] = ::core::option::Option::Some((invocation_start, invocation_start)); }
    });
    let entry_arg = if invocation_init.is_some() {
        quote! {
            |b: &[u8], c: &mut Caps, s: usize| {
                #invocation_init
                (#entry_arg)(b, c, s)
            }
        }
    } else {
        entry_arg
    };
    // `run_forward` -- and only `run_forward` -- attempts a match exactly where
    // `next_start` said to, so it is the one caller that may enter the leading
    // loop past the characters the run scan already confirmed. The public
    // `entry` stays unfused for every other caller, which chooses its own
    // positions.
    let forward_entry_arg = match &fused_entry {
        Some(fused) if em.trampoline && (em.memo || em.budget) => quote! {
            |b: &[u8], c: &mut Caps, s: usize| {
                let mut ctx = Ctx { caps: &mut *c, #(#ctx_fields)* };
                run_cps(b, &mut ctx, #fused, s)
            }
        },
        Some(fused) if em.trampoline => quote! {
            |b: &[u8], c: &mut Caps, s: usize| run_cps(b, c, #fused, s)
        },
        Some(fused) if em.memo || em.budget => quote! {
            |b: &[u8], c: &mut Caps, s: usize| {
                let mut ctx = Ctx { caps: &mut *c, #(#ctx_fields)* };
                #fused(b, &mut ctx, s)
            }
        },
        Some(fused) => quote! { #fused },
        None => entry_arg.clone(),
    };
    let forward_entry_arg = if invocation_init.is_some() && fused_entry.is_some() {
        quote! {
            |b: &[u8], c: &mut Caps, s: usize| {
                #invocation_init
                (#forward_entry_arg)(b, c, s)
            }
        }
    } else {
        forward_entry_arg
    };
    let count_entry_arg = if em.budget {
        if em.trampoline {
            quote! {
                |b: &[u8], c: &mut Caps, s: usize| {
                    #rt::WorkBudget::run_to_completion(|budget| {
                        #memo_decl
                        let mut ctx = Ctx { caps: &mut *c, #(#ctx_fields)* };
                        run_cps(b, &mut ctx, #entry, s)
                    })
                }
            }
        } else {
            quote! {
                |b: &[u8], c: &mut Caps, s: usize| {
                    #rt::WorkBudget::run_to_completion(|budget| {
                        #memo_decl
                        let mut ctx = Ctx { caps: &mut *c, #(#ctx_fields)* };
                        #entry(b, &mut ctx, s)
                    })
                }
            }
        }
    } else {
        entry_arg.clone()
    };
    let count_entry_arg = if invocation_init.is_some() && em.budget {
        quote! {
            |b: &[u8], c: &mut Caps, s: usize| {
                #invocation_init
                (#count_entry_arg)(b, c, s)
            }
        }
    } else {
        count_entry_arg
    };
    let next_start_arg = if hoisted {
        quote! { next_start() }
    } else {
        quote! { next_start }
    };
    let failed_run_skip = if strategy != SearchStrategy::Disabled
        && root.memo_safe()
        && let Some(unit) = retryable_leading_unbounded_unit(root)
    {
        let mut skip_em = Emitter::new(rt.clone(), Dir::Forward, 0);
        skip_em.bytes = opts.bytes;
        let read = skip_em.read_char(&quote! { pos });
        let test = skip_em.unit_test(unit, &quote! { ch });
        Some(quote! {
            |bytes: &[u8], mut pos: usize| {
                while pos < bytes.len() {
                    #read
                    if !(#test) {
                        break;
                    }
                    pos += clen;
                }
                pos
            }
        })
    } else if strategy == SearchStrategy::Disabled
        && opts.bounded_cps_start_admission
        && !opts.bytes
        && !opts.right_to_left
        && opts.semantic_profile.dialect == Dialect::Rust
    {
        // Successful attempts pay no extra scan or admission check.
        super::prefilter::bounded_boundary_failed_start_skip(root, rt)
    } else {
        None
    };
    let (run_forward, run_forward_extra) = if em.fuse_run_end && fused_entry.is_some() {
        (
            quote! { #rt::run_forward_confirmed::<NCAPS, _, _> },
            quote! {},
        )
    } else if let Some(skip) = failed_run_skip {
        (
            quote! { #rt::run_forward_skip_run::<NCAPS, _, _, _> },
            quote! { #skip, },
        )
    } else {
        (quote! { #rt::run_forward::<NCAPS, _, _> }, quote! {})
    };
    // `\K` moves the *reported* start of a match, and every driver in the
    // runtime learns a match's span from `run_from`, so this is the one place
    // the adjustment has to happen. A pattern without a `\K` emits nothing here
    // and pays nothing for the feature.
    let k_map = if has_k_reset {
        quote! { .map(#rt::reset_match_start) }
    } else {
        TokenStream::new()
    };
    let hybrid_quits = hybrid_dfa.is_some_and(|dfa| dfa.quit_non_ascii);
    let hybrid_capture_span = hybrid_dfa.is_some() && opts.capture_count == 0 && !k_reset;
    let shared_memo_count = em.memo
        && !k_reset
        && opts.capture_count == 0
        && !opts.right_to_left
        && hybrid_dfa.is_none()
        && span_matcher.is_none();
    let guarded_count = !required_count_guard.is_empty()
        && !k_reset
        && (!em.memo || opts.capture_count == 0)
        && !opts.right_to_left
        && hybrid_dfa.is_none()
        && span_matcher.is_none();
    let end_suffix_guarded_count = !end_suffix_count_guard.is_empty()
        && !k_reset
        && (!em.memo || opts.capture_count == 0)
        && !opts.right_to_left
        && hybrid_dfa.is_none()
        && span_matcher.is_none();
    let nullable_guarded_count = !nullable_count_guard.is_empty()
        && !k_reset
        && (!em.memo || opts.capture_count == 0)
        && !opts.right_to_left
        && hybrid_dfa.is_none()
        && span_matcher.is_none();
    let cps_count_bound = opts.cps_bound(root);
    let bounded_cps_count_bytes = (!retain_general
        && opts.nfa().is_some()
        && matches!(cps_count_bound, CpsWorkBound::Polynomial { .. }))
    .then(|| bounded_match_bytes(root))
    .flatten();
    let cps_count_prefix = (bounded_cps_count_bytes.is_some()
        && opts.heuristics
        && !em.budget
        && !em.memo
        && !em.trampoline)
        .then(|| opts.required_facts.leading_literal())
        .flatten()
        .and_then(|literal| match literal.as_bytes() {
            [byte] if byte.is_ascii_punctuation() => Some(*byte),
            _ => None,
        });
    let hybrid_cps_count = hybrid_dfa.is_some()
        && bounded_cps_count_bytes.is_some()
        && !required_count_guard.is_empty()
        && !k_reset
        && (!em.memo || opts.capture_count == 0)
        && !opts.right_to_left
        && span_matcher.is_none();
    let custom_count = shared_memo_count
        || guarded_count
        || nullable_guarded_count
        || end_suffix_guarded_count
        || hybrid_cps_count;
    // Hybrid primaries are eligible too, but this family's metadata follows
    // its actual lowering: a literal chain, Count DFA, or shared run_from.
    let guard_only_count = !required_count_guard.is_empty()
        && !k_reset
        && !opts.right_to_left
        && span_matcher.is_none()
        && em.memo
        && opts.capture_count > 0;
    let single_class_count = (opts.heuristics && !opts.right_to_left && !k_reset)
        .then(|| single_count_class(root))
        .flatten()
        .map(Box::new)
        .map(RegexCountBody::SingleClass);
    let initial_class_count = (opts.heuristics && !opts.bytes && !opts.right_to_left && !k_reset)
        .then(|| initial_count_class(root))
        .flatten()
        .map(|(class, initial)| {
            let subset_ascii = class_matches_no_non_ascii(&initial)
                && (0u8..128).all(|byte| {
                    !initial.contains(char::from(byte)) || class.contains(char::from(byte))
                });
            if subset_ascii {
                RegexCountBody::SingleClass(Box::new(class))
            } else {
                RegexCountBody::InitialClass(Box::new(class), Box::new(initial))
            }
        });
    let endpoint_class_count = (opts.heuristics && !opts.bytes && !opts.right_to_left && !k_reset)
        .then(|| endpoint_count_classes(root))
        .flatten()
        .map(Box::new)
        .map(RegexCountBody::EndpointClasses);
    let (structural_continuation_count_spec, structural_continuation_count) =
        structural_continuation_count(root, opts)
            .map_or((CountPlanSpec::span(), None), |(spec, body)| {
                (spec, Some(body))
            });
    let line_start_class_count = (opts.heuristics && !opts.right_to_left && !k_reset)
        .then(|| line_start_single_class(root, opts.line_terminator))
        .flatten()
        .and_then(|class| first_set_bytes(slice::from_ref(&class)))
        .map(RegexCountBody::LineStartClass);
    let byte_run_count = (opts.heuristics && !opts.right_to_left && !k_reset)
        .then(|| unbounded_single_byte_run(root))
        .flatten()
        .map(|(byte, min)| RegexCountBody::ByteRun(byte, min));
    let small_ascii_run_count = (opts.heuristics && !opts.right_to_left && !k_reset)
        .then(|| unbounded_small_ascii_run(root))
        .flatten()
        .map(|(needles, min)| RegexCountBody::SmallAsciiRun(needles, min));
    let anchored_validator_count =
        (opts.heuristics && !opts.right_to_left && !k_reset && !opts.bytes)
            .then(|| anchored_run_tail_validator(root))
            .flatten()
            .and_then(|(leading, min, prefix, terminal)| {
                let (leading_ranges, include_high) = class_run_ranges(&leading)?;
                if include_high {
                    return None;
                }
                Some(AnchoredRunTailCount {
                    leading,
                    leading_ranges,
                    min,
                    prefix,
                    terminal,
                })
            });
    let boundary_literal_count_plan = (opts.heuristics
        && opts.capture_count == 0
        && !opts.right_to_left)
        .then(|| boundary_wrapped_literal_count(root))
        .flatten()
        .filter(|plan| {
            !matches!(plan, BoundaryLiteralCount::EndOnly { .. })
                || (!opts.bytes && opts.forced_backend.is_none() && opts.forced_operation.is_none())
        });
    let prefer_boundary_literal_count = matches!(
        boundary_literal_count_plan,
        Some(BoundaryLiteralCount::Exact { .. } | BoundaryLiteralCount::EndOnly { .. })
    );
    let mut boundary_literal_count = boundary_literal_count_plan
        .map(Box::new)
        .map(RegexCountBody::BoundaryLiteral);
    let boundary_fixed_class_count = boundary_fixed_class_count
        .map(Box::new)
        .map(RegexCountBody::BoundaryFixedClass);
    let boundary_class_suffix_count = boundary_class_suffix_count
        .map(Box::new)
        .map(RegexCountBody::BoundaryClassSuffix);
    let boundary_word_suffix_count = boundary_word_suffix_count
        .map(Box::new)
        .map(RegexCountBody::BoundaryWordSuffix);
    let repeated_delimited_core_count = repeated_delimited_core_count
        .map(Box::new)
        .map(RegexCountBody::RepeatedDelimitedCore);
    let boundary_prefixed_class_tail_count = boundary_prefixed_class_tail_count
        .map(Box::new)
        .map(RegexCountBody::BoundaryPrefixedClassTail);
    let command_context_count = command_context_count
        .map(Box::new)
        .map(RegexCountBody::CommandContext);
    let token_alternation_count = token_alternation_count
        .map(Box::new)
        .map(RegexCountBody::TokenAlternation);
    let placeholder_count = placeholder_count
        .map(Box::new)
        .map(RegexCountBody::Placeholder);
    let whitespace_separated_delimited_fields = whitespace_separated_delimited_fields
        .map(Box::new)
        .map(RegexCountBody::WhitespaceSeparatedDelimitedFields);
    let quoted_delimited_count = quoted_delimited_count
        .map(Box::new)
        .map(RegexCountBody::QuotedDelimited);
    let nested_delimited_count = nested_delimited_count
        .map(Box::new)
        .map(RegexCountBody::NestedDelimited);
    let delimited_word_list_count = delimited_word_list_count
        .map(Box::new)
        .map(RegexCountBody::DelimitedWordList);
    let delimited_field_count = delimited_field_count
        .map(Box::new)
        .map(RegexCountBody::DelimitedField);
    let delimited_span_count = delimited_span_count
        .map(Box::new)
        .map(RegexCountBody::DelimitedSpan);
    let deterministic_delimited_count = deterministic_delimited_count
        .map(Box::new)
        .map(RegexCountBody::DeterministicDelimited);
    let folded_prefixed_ascii_tail_count = folded_prefixed_ascii_tail_count
        .map(Box::new)
        .map(RegexCountBody::FoldedPrefixedAsciiTail);
    let folded_keyword_suffix_count = folded_keyword_suffix_count
        .map(Box::new)
        .map(RegexCountBody::FoldedKeywordSuffix);
    let folded_keyword_delimited_count = folded_keyword_delimited_count
        .map(Box::new)
        .map(RegexCountBody::FoldedKeywordDelimited);
    let finite_keyword_phrase_count = finite_keyword_phrase_count
        .map(Box::new)
        .map(RegexCountBody::FiniteKeywordPhrase);
    let branch_keyword_phrase_count = branch_keyword_phrase_count
        .map(Box::new)
        .map(RegexCountBody::BranchKeywordPhrase);
    let newline_candidate_count = newline_candidate_count
        .map(Box::new)
        .map(RegexCountBody::NewlineCandidate);
    let paired_block_delimiter_count = paired_block_delimiter_count
        .map(Box::new)
        .map(RegexCountBody::PairedBlockDelimiter);
    let paired_tag_count = paired_tag_count
        .map(Box::new)
        .map(RegexCountBody::PairedTag);
    let markup_lazy_block_count = markup_lazy_block_count
        .map(Box::new)
        .map(RegexCountBody::MarkupLazyBlock);
    let markup_excluded_fields_count = markup_excluded_fields_count
        .map(Box::new)
        .map(RegexCountBody::MarkupExcludedFields);
    let fixed_whitespace_literal_count = fixed_whitespace_literal_count
        .map(Box::new)
        .map(RegexCountBody::FixedWhitespaceLiteral);
    let fixed_label_field_count = fixed_label_field_count
        .map(Box::new)
        .map(RegexCountBody::FixedLabelField);
    let end_wrapped_numeric_count = end_wrapped_numeric_count
        .map(Box::new)
        .map(RegexCountBody::EndWrappedNumeric);
    let folded_fixed_numeric_record_count = folded_fixed_numeric_record_count
        .map(Box::new)
        .map(RegexCountBody::FoldedFixedNumericRecord);
    let suffix_class_field_count = suffix_class_field_count
        .map(Box::new)
        .map(RegexCountBody::SuffixClassField);
    let folded_boundary_class_token_count = folded_boundary_class_token_count
        .map(Box::new)
        .map(RegexCountBody::FoldedBoundaryClassToken);
    let boundary_class_run_count = boundary_class_run_count
        .map(Box::new)
        .map(RegexCountBody::BoundaryClassRun);
    let class_run_count = class_run_count.map(Box::new).map(RegexCountBody::ClassRun);
    let class_segments_count = class_segments_count
        .map(Box::new)
        .map(RegexCountBody::ClassSegments);
    let alternate_prefix_class_run_count = alternate_prefix_class_run_count
        .map(Box::new)
        .map(RegexCountBody::AlternatePrefixClassRun);
    let ascii_prefix_runs_count = ascii_prefix_runs_count
        .map(Box::new)
        .map(RegexCountBody::AsciiPrefixRuns);
    let whitespace_numeric_trailer_count = whitespace_numeric_trailer_count
        .map(Box::new)
        .map(RegexCountBody::WhitespaceNumericTrailer);
    let folded_labeled_numeric_token_count = folded_labeled_numeric_token_count
        .map(Box::new)
        .map(RegexCountBody::FoldedLabeledNumericToken);
    let anchored_folded_marker_count = anchored_folded_marker_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredFoldedMarker);
    let two_excluded_field_count = two_excluded_field_count
        .map(Box::new)
        .map(RegexCountBody::TwoExcludedField);
    let fixed_word_record_count = fixed_word_record_count
        .map(Box::new)
        .map(RegexCountBody::FixedWordRecord);
    let fixed_opener_preferred_over_numeric =
        fixed_opener_field_count.as_ref().is_some_and(|plan| {
            let one_run = plan
                .branches
                .iter()
                .flat_map(|branch| &branch.pieces)
                .filter(|piece| matches!(piece, FixedFieldPiecePlan::Run { .. }))
                .count()
                == 1;
            let unicode_opener = plan.branches.iter().any(|branch| {
                matches!(
                    branch.pieces.first(),
                    Some(FixedFieldPiecePlan::Literal(opener)) if !opener.is_ascii()
                )
            });
            let terminal_single_run = matches!(
                plan.branches.as_slice(),
                [FixedFieldBranchPlan {
                    pieces,
                    anchor_piece: 0,
                }] if matches!(
                    pieces.as_slice(),
                    [
                        FixedFieldPiecePlan::Literal(_),
                        FixedFieldPiecePlan::Run {
                            ascii_only: false,
                            min: 1..,
                            ..
                        }
                    ]
                )
            );
            let stable_multi_opener = plan.branches.len() > 1
                && plan.branches.iter().all(|branch| branch.anchor_piece == 0)
                && plan
                    .branches
                    .first()
                    .and_then(|branch| branch.pieces.first())
                    .is_some_and(|first| {
                        let FixedFieldPiecePlan::Literal(opener) = first else {
                            return false;
                        };
                        opener.len() >= 8
                            && plan.branches.iter().all(|branch| {
                                matches!(
                                    branch.pieces.first(),
                                    Some(FixedFieldPiecePlan::Literal(other)) if other == opener
                                )
                            })
                    });
            let separator_numeric_field = matches!(
                plan.branches.as_slice(),
                [FixedFieldBranchPlan {
                    pieces,
                    anchor_piece: 0,
                }] if matches!(
                    pieces.as_slice(),
                    [
                        FixedFieldPiecePlan::Literal(_),
                        FixedFieldPiecePlan::Run {
                            ascii_only: true,
                            min: 1,
                            max: 1,
                            ..
                        },
                        FixedFieldPiecePlan::Run {
                            min: 1..,
                            ..
                        }
                    ]
                )
            );
            (one_run && (unicode_opener || terminal_single_run))
                || stable_multi_opener
                || separator_numeric_field
                || fixed_terminal_alternatives(&plan.branches)
        });
    let folded_tag_attribute_count = folded_tag_attribute_count
        .map(Box::new)
        .map(RegexCountBody::FoldedTagAttribute);
    let prefer_suffix_fixed_opener = fixed_opener_field_count
        .as_ref()
        .is_some_and(|plan| plan.branches.iter().all(|branch| branch.anchor_piece > 0));
    // One plan, offered at up to two of three different ranks: the same
    // recognizer answers `preferred_fixed_opener_field_count` (ahead of the
    // numeric families), `preferred_suffix_fixed_opener_count` (ahead of the
    // literal ones) and the ordinary rank, and which of them the portfolio
    // sees is what the two `prefer_*` facts decide. Sharing the analysis
    // rather than copying it is what keeps that a rank choice instead of a
    // second recognition.
    let fixed_opener_count_spec = fixed_opener_field_count.as_ref().map_or_else(
        || CountPlanSpec::linear_literal_validated(CountKernel::Record, false),
        FixedOpenerFieldCount::count_plan,
    );
    let mut fixed_opener_field_plan = fixed_opener_field_count.map(Rc::new);
    let preferred_fixed_opener_field_count = fixed_opener_preferred_over_numeric
        .then(|| fixed_opener_field_plan.clone())
        .flatten()
        .map(RegexCountBody::FixedOpenerField);
    let fixed_route_count = fixed_route_count
        .map(Box::new)
        .map(RegexCountBody::FixedRoute);
    let fixed_prefix_tail_count = fixed_prefix_tail_count
        .map(Box::new)
        .map(RegexCountBody::FixedPrefixTail);
    let fixed_prefix_two_field_count = fixed_prefix_two_field_count
        .map(Box::new)
        .map(RegexCountBody::FixedPrefixTwoField);
    let prefixed_class_tail_count = prefixed_class_tail_count
        .map(Box::new)
        .map(RegexCountBody::PrefixedClassTail);
    let labeled_numeric_identifier_count = labeled_numeric_identifier_count
        .map(Box::new)
        .map(RegexCountBody::LabeledNumericIdentifier);
    let boundary_numeric_fields_count = boundary_numeric_fields_count
        .map(Box::new)
        .map(RegexCountBody::BoundaryNumericFields);
    let bounded_numeric_suffix_count = bounded_numeric_suffix_count
        .map(Box::new)
        .map(RegexCountBody::BoundedNumericSuffix);
    let multi_delimited_count = (opts.heuristics && !opts.right_to_left && !k_reset)
        .then(|| multi_delimited_openers(root))
        .flatten()
        .map(|(openers, case_insensitive, closing_bytes)| {
            RegexCountBody::MultiDelimited(openers, case_insensitive, closing_bytes)
        });
    let alternation_prefix_count = alternation_prefix_count.map(|(prefixes, case_insensitive)| {
        RegexCountBody::AlternationPrefix(prefixes, case_insensitive)
    });
    let unicode_folded_alternation = unicode_folded_alternation
        .map(Box::new)
        .map(RegexCountBody::UnicodeFoldedAlternation);
    let delimited_count = (opts.heuristics && !opts.right_to_left && !k_reset)
        .then(|| simple_delimited_bytes(root))
        .flatten()
        .map(|(openings, closings)| RegexCountBody::Delimited(openings, closings));
    let independent_end_literal_count = independent_end_literal_count
        .map(Box::new)
        .map(RegexCountBody::IndependentEndLiteral);
    let reverse_end_finite_count = reverse_end_finite_count
        .map(Box::new)
        .map(RegexCountBody::ReverseEndFinite);
    let suffix_decimal_field_count = suffix_decimal_field_count
        .map(Box::new)
        .map(RegexCountBody::SuffixDecimalField);
    let reverse_numeric_field_count = reverse_numeric_field_count
        .map(Box::new)
        .map(RegexCountBody::ReverseNumericField);
    let reverse_end_word_count = reverse_end_word_count
        .map(Box::new)
        .map(RegexCountBody::ReverseEndWord);
    let boundary_digit_marker_suffix_count = boundary_digit_marker_suffix_count
        .map(Box::new)
        .map(RegexCountBody::BoundaryDigitMarkerSuffix);
    let reverse_alternative_run_count = reverse_alternative_run_count
        .map(Box::new)
        .map(RegexCountBody::ReverseAlternativeRun);
    let reverse_end_class_field_count = reverse_end_class_field_count
        .map(Box::new)
        .map(RegexCountBody::ReverseEndClassField);
    let reverse_identifier_param_count = reverse_identifier_param_count
        .map(Box::new)
        .map(RegexCountBody::ReverseIdentifierParam);
    let edge_pair_alternation_count = edge_pair_alternation_count
        .map(Box::new)
        .map(RegexCountBody::EdgePairAlternation);
    let shared_anchored_prefix_count = shared_anchored_prefix_count
        .map(Box::new)
        .map(RegexCountBody::SharedAnchoredPrefix);
    let prefix_any_end_count = prefix_any_end_count
        .map(Box::new)
        .map(RegexCountBody::PrefixAnyEnd);
    let greedy_any_literal_count = greedy_any_literal_count
        .map(Box::new)
        .map(RegexCountBody::GreedyAnyLiteral);
    let nullable_greedy_suffix_count =
        nullable_greedy_suffix_count.map(RegexCountBody::NullableGreedySuffix);
    let unicode_nullable_greedy_suffix_count =
        unicode_nullable_greedy_suffix_count.map(RegexCountBody::UnicodeNullableGreedySuffix);
    let guarded_nullable_greedy_suffix_count =
        guarded_nullable_greedy_suffix_count.map(RegexCountBody::GuardedNullableGreedySuffix);
    let class_nullable_greedy_suffix_count = class_nullable_greedy_suffix_count
        .map(Box::new)
        .map(RegexCountBody::ClassNullableGreedySuffix);
    let greedy_class_segment_count = greedy_class_segment_count
        .map(Box::new)
        .map(RegexCountBody::GreedyClassSegment);
    let unit_fallback_greedy_suffix_count = unit_fallback_greedy_suffix_count
        .map(Box::new)
        .map(RegexCountBody::UnitFallbackGreedySuffix);
    let greedy_negated_range_alternation_count = greedy_negated_range_alternation_count
        .map(Box::new)
        .map(RegexCountBody::GreedyNegatedRangeAlternation);
    let bounded_ascii_letter_context_count = bounded_ascii_letter_context_count
        .map(Box::new)
        .map(RegexCountBody::BoundedAsciiLetterContext);
    let end_class_literal_count = end_class_literal_count
        .map(Box::new)
        .map(RegexCountBody::EndClassLiteral);
    let heterogeneous_literal_alternation_count = heterogeneous_literal_alternation_count
        .map(Box::new)
        .map(RegexCountBody::HeterogeneousLiteralAlternation);
    let prefix_suffix_class_alternation_count = prefix_suffix_class_alternation_count
        .map(Box::new)
        .map(RegexCountBody::PrefixSuffixClassAlternation);
    let mixed_opener_atom_count = mixed_opener_atom_count
        .map(Box::new)
        .map(RegexCountBody::MixedOpenerAtom);
    let escaped_delimited_class_count = escaped_delimited_class_count
        .map(Box::new)
        .map(RegexCountBody::EscapedDelimitedClass);
    let compact_literal_alternation_count = compact_literal_alternation_count
        .map(Box::new)
        .map(RegexCountBody::CompactLiteralAlternation);
    let fixed_command_record_count = fixed_command_record_count
        .map(Box::new)
        .map(RegexCountBody::FixedCommandRecord);
    let fixed_marker_record_count = fixed_marker_record_count
        .map(Box::new)
        .map(RegexCountBody::FixedMarkerRecord);
    let line_record_count = line_record_count
        .map(Box::new)
        .map(RegexCountBody::LineRecord);
    let deterministic_identifier_field_count = deterministic_identifier_field_count
        .map(Box::new)
        .map(RegexCountBody::DeterministicIdentifierField);
    let whitespace_delimited_suffix_count = whitespace_delimited_suffix_count
        .map(Box::new)
        .map(RegexCountBody::WhitespaceDelimitedSuffix);
    let keyword_token_tail_count = keyword_token_tail_count
        .map(Box::new)
        .map(RegexCountBody::KeywordTokenTail);
    let capitalized_token_sequence_count = capitalized_token_sequence_count
        .map(Box::new)
        .map(RegexCountBody::CapitalizedTokenSequence);
    let maximal_class_run_count = maximal_class_run_count
        .map(Box::new)
        .map(RegexCountBody::MaximalClassRun);
    let edge_path_literal_count = edge_path_literal_count
        .map(Box::new)
        .map(RegexCountBody::EdgePathLiteral);
    let candidate_path_field_count = candidate_path_field_count
        .map(Box::new)
        .map(RegexCountBody::CandidatePathField);
    let path_opener_count = path_opener_count
        .map(Box::new)
        .map(RegexCountBody::PathOpener);
    let reverse_count_root = erased_for_count.as_ref().map_or(root, |erased| erased);
    let reverse_end_count = (opts.heuristics
        && !opts.right_to_left
        && !k_reset
        && opts.required_facts.trailing_literal.is_none()
        && !class_guarded_forward_end
        && !anchored_to_start(reverse_count_root)
        && end_anchor_kind(reverse_count_root).is_some()
        && (end_anchor_kind(reverse_count_root) == Some(AnchorKind::End)
            || compile_end_z_rewritten_dfa(reverse_count_root, opts, false).is_none())
        && !has_boundary_assertion(reverse_count_root)
        && end_anchored_max_match_bytes(reverse_count_root, opts.bytes).is_none()
        && unbounded_repetitions(reverse_count_root) < 2
        && unbounded_wildcards(reverse_count_root) < 2
        && !(unbounded_wildcards(reverse_count_root) > 0
            && opts
                .reverse()
                .is_some_and(|plan| matches!(plan.engine, crate::dfa::ReverseEngine::Dfa(_))))
        && !has_unbounded_wildcard_with_continuation(reverse_count_root)
        && unbounded_ambiguity_exponent(reverse_count_root) < 2
        && backward_safe(reverse_count_root))
    .then(|| RegexCountBody::ReverseEnd);
    let inner_assignment_count = inner_assignment_count
        .map(Box::new)
        .map(RegexCountBody::InnerAssignment);
    let required_inner_field_count = required_inner_field_count
        .map(Box::new)
        .map(RegexCountBody::RequiredInnerField);
    let deterministic_numeric_sequence_count = deterministic_numeric_sequence_count
        .map(Box::new)
        .map(RegexCountBody::DeterministicNumericSequence);
    let delimiter_line_count = delimiter_line_count
        .map(Box::new)
        .map(RegexCountBody::DelimiterLine);
    let required_class_delimited_count = required_class_delimited_count
        .map(Box::new)
        .map(RegexCountBody::RequiredClassDelimited);
    let mixed_gap_alternation_count = mixed_gap_alternation_count
        .map(Box::new)
        .map(RegexCountBody::MixedGapAlternation);
    let modified_keyword_count = modified_keyword_count.map(|plan| {
        RegexCountBody::ModifiedKeyword(
            Box::new(plan),
            span_matcher.as_ref().map(|(_, module)| module.clone()),
        )
    });
    let direct_anchored_start_count = direct_anchored_start_count
        .map(Box::new)
        .map(RegexCountBody::DirectAnchoredStart);
    let anchored_bounded_run_count = anchored_bounded_run_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredBoundedRun);
    let anchored_bounded_class_count = anchored_bounded_class_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredBoundedClass);
    let anchored_class_envelope_count = anchored_class_envelope_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredClassEnvelope);
    let fixed_byte_run_class_count = fixed_byte_run_class_count
        .map(Box::new)
        .map(RegexCountBody::FixedByteRunClass);
    let anchored_identifier_assignment_count = anchored_identifier_assignment_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredIdentifierAssignment);
    let anchored_numeric_product_count = anchored_numeric_product_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredNumericProduct);
    let anchored_prefix_validation_count = anchored_prefix_validation_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredPrefixValidation);
    let anchored_count =
        (anchored || strategy == SearchStrategy::AnchoredStart).then(|| AnchoredCount {
            max_haystack_bytes: anchored_max_haystack_bytes(root, opts.bytes),
        });
    let literal_span_count = literal_span_matcher.then(|| {
        let (_, span_module) = span_matcher
            .as_ref()
            .expect("literal span matching emits a span-only matcher");
        RegexCountBody::LiteralSpan(span_module.clone())
    });
    let preferred_boundary_literal_count = prefer_boundary_literal_count
        .then(|| boundary_literal_count.take())
        .flatten();
    let preferred_suffix_fixed_opener_count = prefer_suffix_fixed_opener
        .then(|| fixed_opener_field_plan.take())
        .flatten()
        .map(RegexCountBody::FixedOpenerField);
    let fixed_opener_field_count = fixed_opener_field_plan.map(RegexCountBody::FixedOpenerField);
    let count_requirements = opts.pattern_facts.requirements(opts.semantic_profile);
    let end_count_anchor = match end_anchor_kind(root) {
        Some(AnchorKind::EndZ | AnchorKind::EndZAny(_)) => AnchorPlan::EndZ,
        _ => AnchorPlan::End,
    };
    let anchored_validator_count = anchored_validator_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredRunTail);
    let anchored_segmented_path_count = anchored_segmented_path_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredSegmentedPath);
    let anchored_class_segments_count = anchored_class_segments_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredClassSegments);
    let anchored_greedy_path_count = anchored_greedy_path_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredGreedyPath);
    let anchored_field_validator_count = anchored_field_validator_count
        .map(Box::new)
        .map(RegexCountBody::AnchoredFieldValidator);
    let anchored_count = anchored_count.map(RegexCountBody::Anchored);
    attach_count_plans!(
        CountPlanSpec::anchored(CountKernel::Anchored) => [
            direct_anchored_start_count,
            anchored_folded_marker_count,
            anchored_bounded_run_count,
            anchored_bounded_class_count,
            anchored_class_envelope_count,
            anchored_identifier_assignment_count,
            anchored_numeric_product_count,
            anchored_prefix_validation_count,
            shared_anchored_prefix_count,
            anchored_validator_count,
            anchored_segmented_path_count,
            anchored_class_segments_count,
            anchored_greedy_path_count,
            anchored_field_validator_count,
            anchored_count,
        ],
        CountPlanSpec::linear_end_anchored(CountKernel::EndAnchored, end_count_anchor) => [
            end_class_literal_count,
            end_wrapped_numeric_count,
            independent_end_literal_count,
        ],
        CountPlanSpec::reverse(CountKernel::Reverse) => [
            reverse_end_finite_count,
            reverse_numeric_field_count,
            reverse_end_word_count,
            reverse_alternative_run_count,
            reverse_identifier_param_count,
            reverse_end_class_field_count,
        ],
        // The recognizer bounds ambiguity and admits only one unbounded repeat.
        (if end_anchor_kind(reverse_count_root) == Some(AnchorKind::End) {
            CountPlanSpec::end_reverse(CountKernel::Reverse, end_count_anchor)
        } else {
            CountPlanSpec::reverse(CountKernel::Reverse)
        }) => [reverse_end_count],
        CountPlanSpec::linear_literal_validated(CountKernel::Literal, true) => [
            token_alternation_count,
            heterogeneous_literal_alternation_count,
            compact_literal_alternation_count,
            boundary_literal_count,
            preferred_boundary_literal_count,
            finite_keyword_phrase_count,
            branch_keyword_phrase_count,
            edge_path_literal_count,
            fixed_whitespace_literal_count,
            byte_run_count,
        ],
        CountPlanSpec::line_starts(CountKernel::Record) => [
            line_start_class_count,
            newline_candidate_count,
        ],
        CountPlanSpec::linear_class(CountKernel::ClassRun) => [
            capitalized_token_sequence_count,
        ],
        CountPlanSpec::linear_class(CountKernel::ClassRun) => [
            deterministic_numeric_sequence_count,
            ascii_prefix_runs_count,
            maximal_class_run_count,
            fixed_class_run_count,
            class_run_suffix_count,
            class_run_count,
            class_segments_count,
            boundary_fixed_class_count,
            boundary_class_suffix_count,
            boundary_word_suffix_count,
            repeated_delimited_core_count,
            boundary_prefixed_class_tail_count,
            boundary_class_run_count,
            fixed_byte_run_class_count,
            small_ascii_run_count,
            single_class_count,
            initial_class_count,
            endpoint_class_count,
            boundary_numeric_fields_count,
            edge_pair_alternation_count,
        ],
        structural_continuation_count_spec => [structural_continuation_count],
        CountPlanSpec::span() => [literal_span_count],
        CountPlanSpec::linear_forward(CountKernel::Record) => [
            nullable_greedy_suffix_count,
            unicode_nullable_greedy_suffix_count,
            guarded_nullable_greedy_suffix_count,
            unit_fallback_greedy_suffix_count,
            class_nullable_greedy_suffix_count,
            greedy_class_segment_count,
        ],
        fixed_opener_count_spec => [
            preferred_fixed_opener_field_count,
            preferred_suffix_fixed_opener_count,
            fixed_opener_field_count,
        ],
        CountPlanSpec::linear_literal_validated(CountKernel::Record, false) => [delimited_count],
        CountPlanSpec::linear_literal_validated(CountKernel::Record, false) => [
            unicode_folded_alternation,
            greedy_any_literal_count,
            greedy_negated_range_alternation_count,
            bounded_ascii_letter_context_count,
            folded_prefixed_ascii_tail_count,
            folded_keyword_suffix_count,
            folded_fixed_numeric_record_count,
            folded_labeled_numeric_token_count,
            folded_boundary_class_token_count,
            whitespace_numeric_trailer_count,
            alternate_prefix_class_run_count,
            suffix_class_field_count,
            fixed_label_field_count,
            two_excluded_field_count,
            fixed_word_record_count,
            whitespace_separated_delimited_fields,
            quoted_delimited_count,
            fixed_route_count,
            nested_delimited_count,
            delimited_word_list_count,
            delimited_field_count,
            paired_tag_count,
            markup_lazy_block_count,
            markup_excluded_fields_count,
            folded_tag_attribute_count,
            required_inner_field_count,
            inner_assignment_count,
            delimiter_line_count,
            required_class_delimited_count,
            mixed_gap_alternation_count,
            modified_keyword_count,
            prefix_any_end_count,
            prefix_suffix_class_alternation_count,
            mixed_opener_atom_count,
            escaped_delimited_class_count,
            command_context_count,
            placeholder_count,
            delimited_span_count,
            deterministic_delimited_count,
            candidate_path_field_count,
            fixed_prefix_tail_count,
            fixed_prefix_two_field_count,
            prefixed_class_tail_count,
            multi_delimited_count,
            path_opener_count,
            fixed_command_record_count,
            fixed_marker_record_count,
            line_record_count,
            deterministic_identifier_field_count,
            whitespace_delimited_suffix_count,
            paired_block_delimiter_count,
            keyword_token_tail_count,
            folded_keyword_delimited_count,
            labeled_numeric_identifier_count,
            bounded_numeric_suffix_count,
            alternation_prefix_count,
            boundary_digit_marker_suffix_count,
            suffix_decimal_field_count,
        ],
    );
    // Count selects independently of Find's start-position analysis and publishes no
    // groups. Compare every applicable `RegexCountBody` descriptor, build tokens only
    // for the winner, and report every decline through `CodegenFacts::operations`.
    let mut count_portfolio: CountPortfolio<RegexCountBody> = CountPortfolio::new(
        count_requirements,
        opts.required_facts.selected.fact(),
        opts.required_facts.selection,
        opts.forced_for(RegexOperation::Count)
            .or(opts.forced_backend),
        bounded_match_bytes(root),
    );
    if let Some(plan) = anchored_alternative_count {
        let spec = if matches!(plan, AnchoredAlternativeCount::Literals { .. }) {
            CountPlanSpec::literal_validated(CountKernel::Literal, true)
        } else {
            CountPlanSpec::linear_literal_validated(CountKernel::Record, true)
        };
        count_portfolio.offer_optional_deferred(
            spec,
            Some(RegexCountBody::AnchoredAlternative(Box::new(plan))),
        );
    }
    // This count family is capture-agnostic and must compete independently of
    // Primary. Offer singleton and alternative literal sets, including folded
    // sets, whether or not the pattern captures.
    let captured_literals = (opts.heuristics && !opts.right_to_left)
        .then_some(opts.required_facts.pure_literals.as_ref())
        .flatten();
    let captured_literals = captured_literals.filter(|literals| {
        (1..=16).contains(&literals.sequence.original.len())
            && literals
                .sequence
                .original
                .iter()
                .all(|literal| !literal.is_empty())
    });
    let count_only_literals = (opts.heuristics
        && !opts.right_to_left
        && opts.required_facts.pure_literals.is_none()
        && opts
            .forced_for(RegexOperation::Count)
            .or(opts.forced_backend)
            .is_none_or(|backend| backend == PlanBackend::CountKernel(CountKernel::LiteralSet)))
    .then(|| {
        count_neutral_literal_set(root, opts.bytes)
            .or_else(|| literal_set_expansion(root, 16, true))
    })
    .flatten()
    .filter(|literals| {
        (1..=16).contains(&literals.sequence.original.len())
            && literals
                .sequence
                .original
                .iter()
                .all(|literal| !literal.is_empty())
    });
    // `DisjointSuffixLiterals`'s overlap/border checks below compare raw,
    // un-folded bytes, which only proves disjointness for exact (case
    // sensitive) matching -- a case-insensitive pair that looks disjoint
    // byte-for-byte (e.g. `"AB"`/`"ab"`) can still collide once folded, so
    // that family stays restricted to case-sensitive literals even though
    // `CapturedExactLiteralSet` below (backed by `LiteralSet`, which folds
    // internally and has its own dedicated case-insensitive matcher path)
    // does not need the same restriction.
    let captured_disjoint_pair = captured_literals
        .filter(|literals| !literals.case_insensitive)
        .and_then(|literals| {
            let [first, second] = literals.sequence.original.as_slice() else {
                return None;
            };
            (!literal_pair_can_overlap(first.as_bytes(), second.as_bytes())
                && !literal_has_border(first.as_bytes())
                && !literal_has_border(second.as_bytes()))
            .then(|| (first.as_bytes().to_vec(), second.as_bytes().to_vec()))
        });
    count_portfolio.offer_optional_deferred(
        CountPlanSpec::literal_validated(CountKernel::DisjointSuffixLiterals, true),
        captured_disjoint_pair
            .map(|(first, second)| RegexCountBody::CapturedDisjointSuffixLiterals(first, second)),
    );
    count_portfolio.offer_optional_deferred(
        CountPlanSpec::literal_validated(CountKernel::LiteralSet, true),
        captured_literals.map(|literals| {
            RegexCountBody::CapturedExactLiteralSet(
                literals.sequence.original.clone(),
                literals.case_insensitive,
            )
        }),
    );
    // The exact alternatives bound validation independently of the original loops.
    count_portfolio.offer_optional_deferred(
        CountPlanSpec::linear_literal_validated(CountKernel::LiteralSet, true),
        count_only_literals.map(|literals| {
            let (literals, case_insensitive) = literals.into_parts();
            RegexCountBody::CapturedExactLiteralSet(literals, case_insensitive)
        }),
    );
    count_portfolio.offer_optional_deferred(delimited_count.0, delimited_count.1);
    count_portfolio.offer_optional_deferred(
        nullable_greedy_suffix_count.0,
        nullable_greedy_suffix_count.1,
    );
    count_portfolio.offer_optional_deferred(
        unicode_nullable_greedy_suffix_count.0,
        unicode_nullable_greedy_suffix_count.1,
    );
    count_portfolio.offer_optional_deferred(
        guarded_nullable_greedy_suffix_count.0,
        guarded_nullable_greedy_suffix_count.1,
    );
    count_portfolio.offer_optional_deferred(
        unit_fallback_greedy_suffix_count.0,
        unit_fallback_greedy_suffix_count.1,
    );
    count_portfolio.offer_optional_deferred(
        class_nullable_greedy_suffix_count.0,
        class_nullable_greedy_suffix_count.1,
    );
    count_portfolio
        .offer_optional_deferred(greedy_class_segment_count.0, greedy_class_segment_count.1);
    offer_count_plans!(
        count_portfolio;
        unicode_folded_alternation,
        ascii_prefix_runs_count,
        direct_anchored_start_count,
        anchored_folded_marker_count,
        folded_fixed_numeric_record_count,
        folded_labeled_numeric_token_count,
        folded_boundary_class_token_count,
        boundary_class_run_count,
        whitespace_numeric_trailer_count,
        alternate_prefix_class_run_count,
        suffix_class_field_count,
        end_wrapped_numeric_count,
        fixed_label_field_count,
        fixed_whitespace_literal_count,
        two_excluded_field_count,
        fixed_word_record_count,
        whitespace_separated_delimited_fields,
        quoted_delimited_count,
        fixed_route_count,
        nested_delimited_count,
        delimited_word_list_count,
        delimited_field_count,
        anchored_validator_count,
        fixed_byte_run_class_count,
        preferred_fixed_opener_field_count,
        deterministic_numeric_sequence_count,
        paired_tag_count,
        markup_lazy_block_count,
        markup_excluded_fields_count,
        folded_tag_attribute_count,
        required_inner_field_count,
        inner_assignment_count,
        delimiter_line_count,
        required_class_delimited_count,
        mixed_gap_alternation_count,
        modified_keyword_count,
        shared_anchored_prefix_count,
        prefix_any_end_count,
        greedy_any_literal_count,
        greedy_negated_range_alternation_count,
        bounded_ascii_letter_context_count,
        heterogeneous_literal_alternation_count,
        prefix_suffix_class_alternation_count,
        mixed_opener_atom_count,
        escaped_delimited_class_count,
        anchored_class_envelope_count,
        anchored_bounded_class_count,
        anchored_bounded_run_count,
        anchored_identifier_assignment_count,
        anchored_numeric_product_count,
        anchored_prefix_validation_count,
        boundary_fixed_class_count,
        boundary_class_suffix_count,
        boundary_word_suffix_count,
        repeated_delimited_core_count,
        boundary_prefixed_class_tail_count,
        command_context_count,
        token_alternation_count,
        placeholder_count,
        delimited_span_count,
        deterministic_delimited_count,
        edge_path_literal_count,
        candidate_path_field_count,
        fixed_prefix_tail_count,
        fixed_prefix_two_field_count,
        prefixed_class_tail_count,
        multi_delimited_count,
        path_opener_count,
        capitalized_token_sequence_count,
        maximal_class_run_count,
        fixed_class_run_count,
        class_run_suffix_count,
        class_run_count,
        class_segments_count,
        fixed_command_record_count,
        fixed_marker_record_count,
        line_record_count,
        deterministic_identifier_field_count,
        whitespace_delimited_suffix_count,
        paired_block_delimiter_count,
        keyword_token_tail_count,
        folded_prefixed_ascii_tail_count,
        folded_keyword_delimited_count,
        folded_keyword_suffix_count,
        preferred_boundary_literal_count,
        preferred_suffix_fixed_opener_count,
        suffix_decimal_field_count,
        branch_keyword_phrase_count,
        boundary_literal_count,
        finite_keyword_phrase_count,
        newline_candidate_count,
        anchored_segmented_path_count,
        anchored_class_segments_count,
        anchored_greedy_path_count,
        anchored_field_validator_count,
        labeled_numeric_identifier_count,
        boundary_numeric_fields_count,
        bounded_numeric_suffix_count,
        alternation_prefix_count,
        byte_run_count,
        small_ascii_run_count,
        line_start_class_count,
        fixed_opener_field_count,
        single_class_count,
        initial_class_count,
        endpoint_class_count,
        structural_continuation_count,
        anchored_count,
        end_class_literal_count,
        independent_end_literal_count,
        reverse_end_finite_count,
        reverse_numeric_field_count,
        reverse_end_word_count,
        boundary_digit_marker_suffix_count,
        reverse_alternative_run_count,
        reverse_identifier_param_count,
        edge_pair_alternation_count,
        compact_literal_alternation_count,
        reverse_end_class_field_count,
        reverse_end_count,
        literal_span_count,
    );
    if let Some((_, count_module)) = &count_suffix_matcher {
        count_portfolio.offer_deferred(
            CountPlanSpec::span(),
            RegexCountBody::CountSuffix(count_module.clone()),
        );
    }
    // Retain a specialized reverse parser when available. Otherwise offer the
    // bounded reverse automaton as a separately priced candidate. Absolute-end
    // content and class guards remain valid before that walk.
    if !count_portfolio.has_backend(PlanBackend::CountKernel(CountKernel::Reverse))
        && !anchored_to_start(root)
        && opts.required_facts.trailing_literal.is_none()
        && (!class_guarded_forward_end || end_anchor_kind(root) == Some(AnchorKind::End))
        && !has_boundary_assertion(root)
        && (matches!(
            opts.required_facts.selected.fact().content,
            RequiredContent::None
        ) || end_anchor_kind(root) == Some(AnchorKind::End))
        && let Some(plan) = opts.reverse()
    {
        let module = Ident::new(
            &format!("__regexity_{}_end_count", opts.type_name.to_lowercase()),
            Span::call_site(),
        );
        let candidate = reverse_count_plan_candidate(
            plan,
            opts.required_facts.selected.fact().estimated_density,
        );
        count_portfolio.offer_candidate_deferred(
            CountPlanSpec::end_reverse(CountKernel::ReverseAutomaton, end_count_anchor),
            candidate.complexity,
            candidate.cost,
            RegexCountBody::EndAnchoredReverse(module),
        );
    }
    // Reuse the memoized reverse plan even when primary selection declined it. Count
    // needs no forward capture confirmation because reversal establishes both span ends.
    // Soft end anchors may accept on both sides of the final terminator.
    if end_anchor_kind(root) == Some(AnchorKind::End)
        && !count_portfolio.has_backend(PlanBackend::CountKernel(CountKernel::Reverse))
        && !count_portfolio.has_backend(PlanBackend::CountKernel(CountKernel::ReverseAutomaton))
    {
        let (complexity, cps_bound) = if hybrid_dfa.is_some()
            && !hybrid_quits
            && !has_unproven_general_loop(root)
            && unbounded_ambiguity_exponent(root) < 2
        {
            (ComplexityBound::LinearBytes, None)
        } else {
            let bound = opts.cps_bound(root);
            (bound.complexity_for(root), Some(bound))
        };
        count_portfolio.offer_bounded_deferred(
            CountPlanSpec::end_anchored(CountKernel::EndAnchored, end_count_anchor),
            complexity,
            cps_bound,
            RegexCountBody::EndAnchored,
        );
    }
    if !anchored_to_start(root)
        && bounded_cps_count_bytes.is_none()
        && matches!(
            end_anchor_kind(root),
            Some(AnchorKind::EndZ | AnchorKind::EndZAny(_))
        )
        && end_z_flavor(&end_anchor_to_end(root)).is_none()
        && !count_portfolio.has_backend(PlanBackend::CountKernel(CountKernel::Reverse))
        && !count_portfolio.has_backend(PlanBackend::CountKernel(CountKernel::ReverseAutomaton))
        && compile_end_z_rewritten_dfa(reverse_count_root, opts, false).is_some()
    {
        let min_len = crate::reduce::min_length(reverse_count_root) as usize;
        let max_terminator = match end_anchor_kind(root) {
            Some(AnchorKind::EndZAny(_)) => 3,
            _ => 1,
        };
        let spec = if min_len > max_terminator {
            CountPlanSpec::end_reverse(CountKernel::ReverseAutomaton, end_count_anchor)
        } else {
            CountPlanSpec::reverse(CountKernel::ReverseAutomaton)
        };
        count_portfolio.offer_bounded_deferred(
            spec,
            ComplexityBound::LinearBytes,
            None,
            RegexCountBody::EndZAnchored,
        );
    }
    if is_line_spanning_lazy_match(root) {
        count_portfolio.offer_deferred(
            CountPlanSpec::forward(CountKernel::Record),
            RegexCountBody::LineSpanning,
        );
    }
    if (shared_span_count || count_portfolio.is_empty())
        && hybrid_dfa.is_none()
        && let Some((_, span_module)) = &span_matcher
    {
        // A successful short span can restart the NFA after it inspected a
        // much longer failed tail. Price the complete iterator, not one search.
        let span_complexity = match span_backend {
            Some(PlanBackend::Nfa) if capture_erased_fallback => bounded_match_bytes(root).map_or(
                ComplexityBound::PolynomialBytes { degree: 2 },
                |max| ComplexityBound::LinearWithRestart {
                    max_validation_bytes: Some(max),
                    max_candidates: None,
                },
            ),
            Some(PlanBackend::Nfa) => opts.nfa().map_or(ComplexityBound::LinearBytes, |program| {
                ComplexityBound::LinearBytesTimesStates {
                    states: u32::try_from(program.insts.len()).unwrap_or(u32::MAX),
                }
            }),
            _ => ComplexityBound::LinearBytes,
        };
        count_portfolio.offer_bounded_deferred(
            CountPlanSpec::span(),
            span_complexity,
            None,
            RegexCountBody::SharedSpan(span_module.clone(), span_count_body),
        );
    }
    if count_portfolio.is_empty()
        && hybrid_quits
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_for(RegexOperation::Count).is_none()
        && crate::reduce::min_length(root) > 0
        && bounded_match_bytes(root).is_none()
        && !CpsWorkBound::memoization_bounds_restarts(root)
        && opts.nfa().is_some()
    {
        count_portfolio.offer_bounded_deferred(
            CountPlanSpec::dfa(),
            ComplexityBound::PolynomialBytes { degree: 2 },
            None,
            RegexCountBody::BoundedDfa,
        );
    }
    let can_project_unicode = (opts.right_to_left || strategy != SearchStrategy::ClassRun)
        && count_gate.is_none()
        && prefix_count_start.is_none();
    if hybrid_dfa.is_some()
        && let Some(&required) = count_required_bytes.first()
        && required.is_ascii_punctuation()
    {
        let (plan, complexity, bound) = guarded_dfa_count_plan(
            reverse_count_root,
            opts,
            hybrid_quits,
            can_project_unicode,
            Some(required),
            cps_count_bound,
        );
        count_portfolio.offer_bounded_deferred(
            plan,
            complexity,
            bound,
            RegexCountBody::GuardedDfa(Some(required)),
        );
    }
    if count_portfolio.is_empty() && hybrid_dfa.is_some() {
        let (plan, complexity, bound) = guarded_dfa_count_plan(
            reverse_count_root,
            opts,
            hybrid_quits,
            can_project_unicode,
            None,
            cps_count_bound,
        );
        count_portfolio.offer_bounded_deferred(
            plan,
            complexity,
            bound,
            RegexCountBody::GuardedDfa(None),
        );
    }
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && !k_reset
        && let Some(plan) = greedy_any_literal_chain_count(reverse_count_root, opts.line_terminator)
    {
        count_portfolio.offer_deferred(
            CountPlanSpec::linear_literal_validated(CountKernel::Deterministic, false),
            RegexCountBody::GreedyAnyLiteralChain(Box::new(plan)),
        );
    }
    if guard_only_count {
        let (plan, complexity, bound) =
            guarded_deterministic_count_plan(reverse_count_root, opts, cps_count_bound);
        count_portfolio.offer_bounded_deferred(
            plan,
            complexity,
            bound,
            RegexCountBody::GuardedDeterministic,
        );
    }
    if custom_count {
        // Derive the CPS work bound from the pattern's ambiguity, not the descriptor's
        // backtracking label. A finite bound can admit a bounded size band even when the
        // unbounded comparison refuses this family.
        let bound = cps_count_bound;
        let complexity = bounded_cps_count_bytes.map_or_else(
            || bound.complexity_for(root),
            |max| ComplexityBound::LinearWithRestart {
                max_validation_bytes: Some(max),
                max_candidates: None,
            },
        );
        let plan = if cps_count_prefix.is_some() {
            CountPlanSpec::cps_literal(RequiredFact {
                content: RequiredContent::Literal { bytes: 1 },
                folding: RequiredFolding::Exact,
                ..opts.required_facts.forward.fact()
            })
        } else {
            CountPlanSpec::cps(opts.right_to_left)
        };
        count_portfolio.offer_bounded_deferred(
            plan,
            complexity,
            (!matches!(bound, CpsWorkBound::Unbounded)).then_some(bound),
            RegexCountBody::CustomCps,
        );
    }
    if !em.budget
        && let (Some(plan), Some(candidate)) =
            (branch_candidates.as_ref(), branch_candidate.as_ref())
        && plan.direct_count_eligible()
    {
        count_portfolio.offer_work_deferred(
            CountPlanSpec::branch_candidates(),
            candidate.complexity,
            plan.work_equation(candidate),
            None,
            RegexCountBody::CustomCps,
        );
    }
    // Non-empty unanchored patterns that no specialized count family claimed
    // can still accelerate count with an ASCII/lazy forward DFA before falling
    // back to generic CPS `run_from`.
    if count_portfolio.is_empty()
        && opts.heuristics
        && opts.specialized_count
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_for(RegexOperation::Count).is_none()
        && !em.budget
        && !requires_runtime_budget(root)
        && k_map.is_empty()
        && em.invocation_start.is_none()
        && crate::reduce::min_length(root) > 0
        && !anchored_to_start(root)
        && (opts.programs.ascii_dfa().is_some()
            || opts.programs.ascii_lazy_forward().is_some()
            || opts.programs.lazy_forward().is_some())
    {
        let complexity = if opts.programs.lazy_forward().is_some() {
            ComplexityBound::LinearBytes
        } else {
            ComplexityBound::PolynomialBytes { degree: 2 }
        };
        count_portfolio.offer_bounded_deferred(
            CountPlanSpec::dfa(),
            complexity,
            None,
            RegexCountBody::DfaFallback,
        );
    }
    // The floor of the portfolio rather than a fallthrough: a pattern for
    // which no family applies still selects, and still reports that it
    // generates no `count`, instead of leaving the portfolio empty.
    if count_portfolio.is_empty() {
        let generic_width = (!opts.right_to_left
            && !requires_runtime_budget(root)
            && matches!(cps_count_bound, CpsWorkBound::Polynomial { .. }))
        .then(|| bounded_match_bytes(root))
        .flatten();
        let spec =
            generic_width.map_or_else(CountPlanSpec::not_generated, CountPlanSpec::bounded_generic);
        count_portfolio.offer_deferred(spec, RegexCountBody::Empty);
    }
    count_portfolio.retain_uncalibrated_winner();
    let budgeted = em.budget;
    // When an attempt with an empty leading run reads only a short way before
    // the required byte, the absent-alternative scans join the required
    // guard under its leading-unit condition, where they cost nothing on
    // haystacks whose anchored attempt fails at once.
    let conditional_absent_unit = conditional_required_unit.filter(|_| {
        required_ascii_bytes(root)
            .into_iter()
            .min_by_key(|&byte| (byte_rank(byte), byte))
            .is_some_and(|byte| !reads_alphanumeric_run_before(root, byte, true))
    });
    let conditional_absent_guard = |present: &[u8], conditional_present: &[u8]| {
        let Some(unit) = conditional_absent_unit else {
            return nfa_absent_alternative_count_guard_after(root, opts, present);
        };
        let guard = nfa_absent_alternative_count_guard_after(root, opts, conditional_present);
        if guard.is_empty() {
            return guard;
        }
        let test = em.unit_test(unit, &quote! { ch });
        quote! {
            if !bytes.is_empty() {
                let (ch, _) = #rt::decode_char(bytes, 0);
                if #test {
                    #guard
                }
            }
        }
    };
    let absent_alternative_guard =
        conditional_absent_guard(&required_present, &conditional_present.0);
    let selected_count_guard = quote! {
        #absent_alternative_guard
        #required_count_guard
    };
    let selected_gated_count_guard = gated_required_count_guard.map(|guard| {
        quote! {
            #absent_alternative_guard
            #guard
        }
    });
    let selected_span_count_guard = span_required_count_guard.as_ref().map(|guard| {
        quote! {
            #absent_alternative_guard
            #guard
        }
    });
    let selected_spanned_count_guard = spanned_required_count_guard.map(|guard| {
        quote! {
            #absent_alternative_guard
            #guard
        }
    });
    let selected_count_guard_after_start = count_guard_after_start.map(|(byte, guard)| {
        let mut present = required_present.clone();
        present.push(byte);
        let absent_alternative_guard = conditional_absent_guard(&present, &conditional_present.0);
        (
            byte,
            quote! {
                #absent_alternative_guard
                #guard
            },
        )
    });
    let selected_count_guard_after_class_start = count_guard_after_class_start.map(|guard| {
        quote! {
            #absent_alternative_guard
            #guard
        }
    });
    let branch_candidate_count_guard = branch_candidate_count_guard.map(|guard| {
        let absent_alternative_guard =
            conditional_absent_guard(&branch_candidate_present, &conditional_present.1);
        quote! {
            #absent_alternative_guard
            #guard
        }
    });
    let mut count_context = RegexCountContext {
        emitter: &mut em,
        opts,
        budgeted,
        has_count_dfa: opts.dfa.is_some() || opts.operation_dfa().is_some(),
        hybrid_quits,
        cps_count_prefix,
        guarded_forward_end: guarded_forward_end || class_guarded_forward_end,
        reverse_count_root,
        end_class_count_guard: &end_class_count_guard,
        required_count_guard: &selected_count_guard,
        span_required_count_guard: selected_span_count_guard.as_ref(),
        prefix_count_start: prefix_count_start.as_ref(),
        required_count_guard_bounded: required_guard_bounded_bytes
            && absent_alternative_guard.is_empty(),
        required_count_present: &required_count_present,
        required_count_scanned: &required_scanned,
        count_guard_after_start: selected_count_guard_after_start
            .as_ref()
            .map(|(byte, guard)| (*byte, guard)),
        count_guard_after_class_start: selected_count_guard_after_class_start.as_ref(),
        start_scan_byte,
        branch_candidate_count_guard: branch_candidate_count_guard.as_ref(),
        required_search_guard: &required_guard,
        required_search_byte,
        anchored_prefix_count_guard: &anchored_prefix_count_guard,
        end_suffix_count_guard: &end_suffix_count_guard,
        nullable_count_guard: &nullable_count_guard,
        memo_decl: &search_state_decl,
        custom_memo_decl: &memo_decl,
        length_gate: &length_gate,
        run_forward: &run_forward,
        next_start_arg: &next_start_arg,
        next_start_hoisted: hoisted,
        count_start_gate: if strategy == SearchStrategy::ClassRun && !opts.right_to_left {
            Some(&next_start_arg)
        } else {
            count_gate.as_ref()
        },
        gated_required_count_guard: selected_gated_count_guard.as_ref(),
        spanned_required_count_guard: selected_spanned_count_guard.as_ref(),
        run_forward_extra: &run_forward_extra,
        custom_forward_entry_arg: &forward_entry_arg,
        k_map: &k_map,
        entry_arg: &count_entry_arg,
        nfa_anchored_count: None,
        uses_dfa_count_tables: false,
        uses_guarded_generic_count: false,
    };
    let selected_count = count_portfolio
        .lower(&mut count_context)
        .expect("the not-generated family is offered unconditionally");
    let uses_dfa_count_tables = count_context.uses_dfa_count_tables;
    let uses_guarded_generic_count = count_context.uses_guarded_generic_count;
    let nfa_anchored_count = if matches!(
        selected_count.plan.backend,
        PlanBackend::CountKernel(CountKernel::Anchored | CountKernel::ReverseAutomaton)
    ) && !selected_count.dispatch.banded
    {
        count_context.nfa_anchored_count.take()
    } else {
        None
    };
    let mut count_backends = selected_count.backends;
    let mut count_plan = selected_count.plan;
    count_plan.backend = count_backends.chosen;
    count_plan.lowering = count_backends.chosen.lowering();
    let mut count_dispatch = if matches!(
        count_plan.backend,
        PlanBackend::CountKernel(CountKernel::ReverseAutomaton)
    ) && !unconditional_end_match(reverse_count_root)
        && opts.reverse().is_some_and(ReversePlan::positional_pike)
        && let Some(plan) = opts.reverse()
    {
        RegimeDispatch::measured_density_crossover(
            PlanBackend::Cps,
            opts.cps_complexity(root),
            PlanBackend::Reverse,
            reverse_count_plan_candidate(
                plan,
                opts.required_facts.selected.fact().estimated_density,
            )
            .complexity,
            ASSERTION_REVERSE_MIN_LEN,
            opts.line_terminator,
        )
    } else {
        selected_count.dispatch
    };
    let selected_count_fn = selected_count.tokens;
    // `references_route_local`'s own doc comment says it is "asked by
    // `bounded_floor` alone" -- this is the one other call site, and without
    // `opts.nfa().is_some()` it disagreed with that doc: `bounded_floor`
    // itself can only ever re-lower a route-local count body onto a Pike
    // program (`let program = opts.nfa()?;`), so a pattern with no NFA at
    // all (a backreference or subroutine call, the only way `root.memo_safe()`
    // is false) can never be rerouted, and pre-emptively discarding a
    // correctly forced `Cps` family for a portability concern that cannot
    // arise mislabelled the metadata exactly as the `LiteralRun` bug above
    // did, while additionally throwing the specialized body away for no
    // reason. Requiring an NFA program keeps every case `bounded_floor`
    // could actually reroute unchanged.
    let portable_guarded_span = matches!(count_plan.backend, PlanBackend::Cps | PlanBackend::Span)
        // Reporting the existing captured iterator as Span must not replace it.
        && !uses_guarded_generic_count
        && opts.forced_for(RegexOperation::Count) != Some(PlanBackend::Cps)
        && (!required_count_guard.is_empty() || !nullable_count_guard.is_empty())
        && !opts.right_to_left
        && span_matcher.is_none()
        // The primary floor retains polynomial CPS with finite match width.
        && bounded_cps_count_bytes.is_none()
        && opts.nfa().is_some()
        && count::portfolio::references_route_local(&selected_count_fn);
    if portable_guarded_span {
        // A passing guard does not prevent short matches from replaying
        // a longer failed tail through the route-local NFA.
        let complexity = bounded_match_bytes(root).map_or(
            ComplexityBound::PolynomialBytes { degree: 2 },
            |max| ComplexityBound::LinearWithRestart {
                max_validation_bytes: Some(max),
                max_candidates: None,
            },
        );
        count_plan = early_count_plan(opts, CountPlanSpec::span());
        count_backends =
            BackendPortfolio::unconditional(PlanBackend::Span, opts.required_facts.selection);
        count_backends.set_chosen_complexity(complexity);
        count_dispatch = RegimeDispatch::single(PlanBackend::Span, complexity);
    }
    let count_fn = if portable_guarded_span {
        let utf8 = !opts.bytes;
        let leading_alt_literals = if nullable_count_guard.is_empty()
            && absent_alternative_guard.is_empty()
            && opts.heuristics
            && !opts.bytes
            && !opts.right_to_left
        {
            fn collect_leading_alt(node: &Node, out: &mut Vec<String>) -> bool {
                match node {
                    Node::Capture { child, .. } | Node::Atomic(child) => {
                        collect_leading_alt(child, out)
                    }
                    Node::Alternate(branches) => {
                        !branches.is_empty() && branches.iter().all(|b| collect_leading_alt(b, out))
                    }
                    Node::Concatenate(children) => {
                        let first = children.iter().find(|child| {
                            !matches!(child, Node::Boundary(_) | Node::Anchor(_) | Node::Empty)
                        });
                        if let Some(first) = first {
                            let mut inner = first;
                            while let Node::Capture { child, .. } | Node::Atomic(child) = inner {
                                inner = child;
                            }
                            if matches!(inner, Node::Alternate(_)) {
                                return collect_leading_alt(inner, out);
                            }
                        }
                        let Some((prefix, false)) = extract_lit(node) else {
                            return false;
                        };
                        if prefix.len() < 2 {
                            return false;
                        }
                        let s: String = prefix.into_iter().collect();
                        if !s.is_ascii() {
                            return false;
                        }
                        out.push(s);
                        true
                    }
                    _ => {
                        let Some((prefix, false)) = extract_lit(node) else {
                            return false;
                        };
                        if prefix.len() < 2 {
                            return false;
                        }
                        let s: String = prefix.into_iter().collect();
                        if !s.is_ascii() {
                            return false;
                        }
                        out.push(s);
                        true
                    }
                }
            }
            let mut lits = Vec::new();
            if collect_leading_alt(root, &mut lits) && lits.len() >= 2 && lits.len() <= 32 {
                let mut unique = Vec::with_capacity(lits.len());
                for lit in lits {
                    if !unique.contains(&lit) {
                        unique.push(lit);
                    }
                }
                let mut firsts = unique.iter().map(|l| l.as_bytes()[0]).collect::<Vec<_>>();
                firsts.sort_unstable();
                firsts.dedup();
                (unique.len() >= 2 && (firsts.len() < unique.len() || unique.len() > 4))
                    .then_some(unique)
            } else {
                None
            }
        } else {
            None
        };
        let boundary_leading_literal = if leading_alt_literals.is_none()
            && nullable_count_guard.is_empty()
            && absent_alternative_guard.is_empty()
            && opts.heuristics
            && !opts.bytes
            && !opts.right_to_left
        {
            fn starts_with_boundary(node: &Node) -> bool {
                match node {
                    Node::Capture { child, .. } | Node::Atomic(child) => {
                        starts_with_boundary(child)
                    }
                    Node::Concatenate(children) => {
                        matches!(children.first(), Some(Node::Boundary(_)))
                    }
                    _ => false,
                }
            }
            if starts_with_boundary(root)
                && let Some((prefix, false)) = extract_lit(root)
                && prefix.len() >= 3
            {
                let s: String = prefix.into_iter().collect();
                s.is_ascii().then_some(s)
            } else {
                None
            }
        } else {
            None
        };
        if let Some(literals) = leading_alt_literals {
            let shared = literals.split_first().and_then(|(head, rest)| {
                head.bytes()
                    .filter(|byte| rest.iter().all(|lit| lit.as_bytes().contains(byte)))
                    .min_by_key(|&byte| (byte_rank(byte), byte))
            });
            let shared = shared.map(|byte| {
                let byte = Literal::u8_suffixed(byte);
                quote! {
                    if !#rt::contains_byte(bytes, 0, #byte) {
                        return 0;
                    }
                }
            });
            let literals = literals.iter().map(|lit| Literal::string(lit));
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #shared
                    let start_from = if bytes.len() >= 128 {
                        static REQUIRED_LITERAL_ALTERNATION: #rt::OnceLock<#rt::LiteralSet> =
                            #rt::OnceLock::new();
                        let ::core::option::Option::Some((first_hit, _)) =
                            REQUIRED_LITERAL_ALTERNATION
                                .get_or_init(|| #rt::LiteralSet::new(&[#(#literals),*], false))
                                .find(bytes, 0)
                        else {
                            return 0;
                        };
                        first_hit
                    } else {
                        0
                    };
                    #rt::count_spans_from(bytes, start_from, #utf8, MIN_LEN, |bytes, from| {
                        run_from(bytes, from).map(|(start, end, _)| (start, end))
                    })
                }
            }
        } else if let Some(literal) = boundary_leading_literal {
            let lit = Literal::byte_string(literal.as_bytes());
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    let start_from = if bytes.len() > 256 {
                        static REQUIRED_LITERAL: #rt::OnceLock<#rt::Substring> =
                            #rt::OnceLock::new();
                        let ::core::option::Option::Some(first_hit) = REQUIRED_LITERAL
                            .get_or_init(|| #rt::Substring::new_count_prefix(#lit))
                            .find_with_probe(bytes, 0)
                        else {
                            return 0;
                        };
                        first_hit
                    } else {
                        #required_count_guard
                        0
                    };
                    #rt::count_spans_from(bytes, start_from, #utf8, MIN_LEN, |bytes, from| {
                        run_from(bytes, from).map(|(start, end, _)| (start, end))
                    })
                }
            }
        } else {
            quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #nullable_count_guard
                    #required_count_guard
                    #absent_alternative_guard
                    #rt::count_spans(bytes, #utf8, MIN_LEN, |bytes, from| {
                        run_from(bytes, from).map(|(start, end, _)| (start, end))
                    })
                }
            }
        }
    } else {
        selected_count_fn
    };
    let count_fn = if !count_fn.is_empty()
        && !opts.right_to_left
        && let Some((max_tail, non_end_bytes)) = optional_end_tail_bytes(root, opts.bytes)
    {
        let max_tail = Literal::usize_unsuffixed(max_tail);
        let non_end_bytes = non_end_bytes.iter().map(|&byte| Literal::u8_suffixed(byte));
        let adjust_boundary = if opts.bytes {
            quote! { tail = tail.saturating_sub(1); }
        } else {
            quote! {
                if tail > 0 {
                    tail = #rt::prev_char_boundary(bytes, tail);
                }
            }
        };
        let window_guard = quote! {
            let bytes = if bytes.len() >= 256
                && #rt::find_byte_set(bytes, 0, &[#(#non_end_bytes),*]).is_none()
            {
                let mut tail = bytes.len() - #max_tail;
                #adjust_boundary
                &bytes[tail..]
            } else {
                bytes
            };
        };
        count_lower_anchored::open_count_with(count_fn, &window_guard)
    } else {
        count_fn
    };
    let count_support = {
        let span_defs = span_matcher
            .as_ref()
            .map(|(tokens, _)| tokens)
            .cloned()
            .unwrap_or_default();
        let suffix_defs = count_suffix_matcher
            .as_ref()
            .map(|(tokens, _)| tokens)
            .cloned()
            .unwrap_or_default();
        quote! {
            #span_defs
            #suffix_defs
        }
    };
    let support_backed_span = count_plan.backend == PlanBackend::Span && !count_support.is_empty();
    let count_portable = portable_guarded_span
        || (!count::portfolio::references_route_local(&count_fn)
            && (selected_count.portable_across_primary_reroute
                || support_backed_span
                || (captured_literals.is_some()
                    && matches!(
                        count_plan.backend,
                        PlanBackend::CountKernel(
                            CountKernel::DisjointSuffixLiterals | CountKernel::LiteralSet
                        )
                    ))));
    let dfa_count_support = uses_dfa_count_tables.then(|| {
        CountDfaSupport::new(
            opts.dfa
                .as_deref()
                .or_else(|| opts.operation_dfa())
                .expect("the selected DFA count retains its compiled tables"),
            root,
            opts,
            tables,
            &length_gate,
            &end_suffix_guard,
            &anchored_prefix_guard,
        )
    });
    let dedicated_dfa_support = dfa_count_support.as_ref().map(|support| &support.dedicated);
    let shared_dfa_tokens = dfa_count_support.as_ref().map(|support| {
        let shared = &support.shared;
        quote! {
            #shared
            #count_support
            #count_fn
        }
    });
    let reroutable_count = quote! {
        #dedicated_dfa_support
        #count_support
        #count_fn
    };
    *count_fn_out = Some(ReroutableCount {
        tokens: reroutable_count,
        shared_dfa_tokens,
        plan: count_plan,
        backends: count_backends,
        dispatch: count_dispatch,
        work: selected_count.work,
        portable: count_portable,
        span_entry_count: nfa_anchored_count.map(|count| {
            quote! {
                #count_support
                #count
            }
        }),
        span_guard: portable_guarded_span.then(|| {
            quote! {
                #nullable_count_guard
                #required_count_guard
                #absent_alternative_guard
            }
        }),
        span_guard_without_entry_literal: portable_guarded_span
            .then_some(span_required_count_guard.as_ref())
            .flatten()
            .map(|required| {
                quote! {
                    #nullable_count_guard
                    #required
                    #absent_alternative_guard
                }
            }),
    });
    // A StaticCps primary keeps its lean matcher, but its independently selected
    // portable Count body must survive that primary-only re-lowering.
    let (count_fn, count_plan, count_backends, count_dispatch, count_work) =
        if let Some(count) = retained_count {
            *count_fn_out = Some(count.clone());
            (
                count.tokens.clone(),
                count.plan,
                count.backends,
                count.dispatch,
                count.work,
            )
        } else {
            (
                count_fn,
                count_plan,
                count_backends,
                count_dispatch,
                selected_count.work,
            )
        };
    let selected_strategy = if hybrid_dfa.is_some() {
        SearchStrategy::Dfa
    } else {
        strategy
    };
    let required = if hybrid_dfa.is_some() {
        RequiredFact {
            content: RequiredContent::Automaton,
            exactness: RequiredExactness::Exact,
            estimated_density: 1,
            ..RequiredFact::UNFILTERED
        }
    } else if let Some(candidate) = primary_candidate {
        candidate.plan.required
    } else {
        selected_required
    };
    let mut plans = reported_plans(opts, required);
    if let Some(candidate) = primary_candidate {
        plans.find = candidate.plan;
    }
    if hybrid_capture_span {
        let published = OperationPlan {
            captures: CapturePlan::Inline,
            validator: ValidatorPlan::Exact,
            fallback: if hybrid_quits {
                FallbackPlan::CpsValidator
            } else {
                FallbackPlan::None
            },
            ..plans.captures
        };
        plans.captures = published;
        plans.replacement = published;
    }
    plans.count = count_plan;
    // Report the calibrated score of the selected candidate, consistent with the
    // early-route facts. A hybrid DFA overrides the candidate with an automaton,
    // so score that fact directly instead.
    let score = if hybrid_dfa.is_some() {
        score_default(&required)
    } else if let Some(candidate) = primary_candidate {
        candidate.cost
    } else if let Some(candidate) = branch_candidate.as_ref() {
        candidate.cost
    } else {
        opts.required_facts.selection
    };
    // The comparison must agree with the reported score. A hybrid DFA overrides
    // the candidate with an automaton it scored directly, so report that as a
    // single-candidate decision; otherwise surface the enumerated alternatives.
    let candidates = if hybrid_dfa.is_some() {
        super::plan::CandidateComparison::single(score, RequiredContent::Automaton)
    } else if let Some(candidate) = primary_candidate {
        super::plan::CandidateComparison::single(score, candidate.plan.required.content)
    } else {
        opts.required_facts.comparison
    };
    let mut primary_backends = primary_backend_portfolio(opts, root, plans.find.backend, score);
    if let Some(candidate) = branch_candidate.as_ref() {
        primary_backends.set_chosen_complexity(candidate.complexity);
    } else if let Some(candidate) = primary_candidate {
        primary_backends.set_chosen_complexity(candidate.complexity);
    }
    primary_declines.record_into(&mut primary_backends);
    let primary_backends = primary_backends;
    let work = if plans.find.backend == PlanBackend::BranchCandidates {
        branch_candidates
            .as_ref()
            .zip(branch_candidate.as_ref())
            .map(|(plan, candidate)| plan.work_equation(candidate))
    } else {
        primary_candidate.map(|candidate| candidate.work_equation())
    }
    .unwrap_or(primary_work);
    // Count lowering can emit additional verifier functions with scratch slots,
    // so the concrete layout is final only after every operation is lowered.
    let ncaps = Literal::usize_unsuffixed(em.capture_layout.len());
    let mut facts = CodegenFacts {
        strategy: selected_strategy,
        plans,
        memoized: em.memo,
        fused_leading_run: fused_entry.is_some(),
        emitted_funcs: em.funcs.len(),
        alternation_switches: em.alternation_switches,
        score,
        work,
        candidates,
        // Report each backend's own candidate price and each outranked family's structured
        // decline. Count reports its independently compared portfolio through `operations`.
        backends: primary_backends,
        operations: super::facts::operation_portfolios(
            plans,
            primary_backends,
            score,
            Some((count_backends, count_dispatch, count_work)),
            None,
        ),
    };
    facts.backends.set_chosen_complexity(primary_complexity);
    facts
        .operations
        .set_primary_model(primary_complexity, primary_work);
    if !emit_module {
        return (TokenStream::new(), facts);
    }
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let ngroups = Literal::usize_unsuffixed(opts.capture_count as usize + 1);
    // `+ 1` for the whole-match group, which always participates.
    let static_ngroups = if let Some(n) = opts.pattern_facts.parsed.static_capture_count {
        let n = Literal::usize_unsuffixed(n as usize + 1);
        quote! { ::core::option::Option::Some(#n) }
    } else {
        quote! { ::core::option::Option::None }
    };
    let mut names: Vec<(&String, &u32)> = opts.capture_names.iter().collect();
    names.sort_by_key(|(_, n)| **n);
    // Resolving a name is a compile-time problem; see `emit_name_index`.
    let name_index_fn = emit_name_index(&opts.capture_names);
    let ctx_def = em.ctx_def(rt);
    let memo_param = em.memo.then(|| quote! { memo: &mut #rt::Memo, });
    let budget_param = em.budget.then(|| quote! { budget: &#rt::WorkBudget, });
    let direct_ctx_fields = [
        em.memo.then(|| quote! { memo, }),
        em.budget.then(|| quote! { budget, }),
    ];
    let entry_body = if em.trampoline && (em.memo || em.budget) {
        quote! {
            let mut ctx = Ctx { caps, #(#direct_ctx_fields)* };
            run_cps(bytes, &mut ctx, #entry, start)
        }
    } else if em.trampoline {
        quote! { run_cps(bytes, caps, #entry, start) }
    } else if em.memo || em.budget {
        quote! {
            let mut ctx = Ctx { caps, #(#direct_ctx_fields)* };
            #entry(bytes, &mut ctx, start)
        }
    } else {
        quote! { #entry(bytes, caps, start) }
    };
    let entry_body = if let Some(slot) = em.invocation_start {
        quote! {
            caps[#slot] = ::core::option::Option::Some((start, start));
            #entry_body
        }
    } else {
        entry_body
    };
    let run_forward_once = quote! {
        #run_forward(
            bytes,
            #utf8_lit,
            from,
            #next_start_arg,
            #run_forward_extra
            #forward_entry_arg,
        )
    };
    let run_forward_call = if em.budget {
        quote! {
            #rt::WorkBudget::run_to_completion(|budget| {
                #memo_decl
                #run_forward_once
            })
        }
    } else {
        run_forward_once
    };
    let dfa_span_search = emit_span_search(
        root,
        opts,
        quote!(f_find_end),
        quote!(r_tables()),
        quote!(TERMINATOR),
    );
    let dfa_public_span_search = emit_start_search(
        root,
        opts,
        quote!(run_span_from_unfiltered(bytes, from)),
        quote!(::core::option::Option::None),
    );
    let dfa_public_span = quote! {
        #[inline]
        pub fn run_span_from(
            bytes: &[u8],
            from: usize,
        ) -> ::core::option::Option<(usize, usize)> {
            #dfa_public_span_search
        }
    };
    let verification_bytes = if capture_verification_can_truncate(root) {
        // Without contextual assertions, paths beyond the confirmed end cannot win.
        quote! { &bytes[..expected_end] }
    } else {
        quote! { bytes }
    };
    let invocation_start_decl = em.invocation_start.map(|_| {
        if opts.right_to_left {
            quote! { let invocation_start = end; }
        } else {
            quote! { let invocation_start = from; }
        }
    });
    let (hybrid_span_impl, hybrid_span_unfiltered_impl) = if opts.forced_backend.is_none()
        && !opts.dfa_floor_rescue
        && let Some(validator) = &anchored_ascii_validator_tokens
    {
        (
            validator.clone(),
            quote! {
                #[inline]
                pub fn run_span_from_unfiltered(
                    bytes: &[u8],
                    from: usize,
                ) -> ::core::option::Option<(usize, usize)> {
                    run_span_from(bytes, from)
                }
            },
        )
    } else {
        (
            dfa_public_span,
            quote! {
                #[inline]
                pub fn run_span_from_unfiltered(
                    bytes: &[u8],
                    from: usize,
                ) -> ::core::option::Option<(usize, usize)> {
                    #length_gate
                    #end_suffix_guard
                    #anchored_prefix_guard
                    #required_guard
                    match #dfa_span_search {
                        #rt::DfaSpanOutcome::Found(start, end) => {
                            ::core::option::Option::Some((start, end))
                        }
                        #rt::DfaSpanOutcome::NoMatch => ::core::option::Option::None,
                        #rt::DfaSpanOutcome::Quit => {
                            run_from(bytes, from).map(|(start, end, _)| (start, end))
                        }
                    }
                }
            },
        )
    };
    let run_from = if opts.right_to_left {
        let run_backward = quote! {
            #rt::run_backward_from::<NCAPS, _>(
                bytes,
                #utf8_lit,
                end,
                #entry_arg,
            )
        };
        let run_backward = if em.budget {
            quote! {
                #rt::WorkBudget::run_to_completion(|budget| {
                    #memo_decl
                    #run_backward
                })
            }
        } else {
            run_backward
        };
        quote! {
            #[inline]
            pub fn run_from(bytes: &[u8], end: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #invocation_start_decl
                #search_state_decl
                #run_backward
            }
        }
    } else if hybrid_quits {
        quote! {
            #hybrid_span_impl

            #hybrid_span_unfiltered_impl

            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #invocation_start_decl
                #length_gate
                #end_suffix_guard
                #anchored_prefix_guard
                #required_guard
                #search_state_decl
                #run_forward_call
                #k_map
            }
        }
    } else if hybrid_dfa.is_some() {
        let hybrid_direct_captures = !opts.dfa_floor_rescue
            && opts.capture_count > 0
            && anchored_to_start(root)
            && !has_ambiguous_general_loop(root)
            && !has_unproven_general_loop(root)
            && unbounded_ambiguity_exponent(root) == 0;
        let hybrid_short_direct_captures = !hybrid_direct_captures
            && !opts.dfa_floor_rescue
            && opts.capture_count > 0
            && anchored_to_start(root)
            && !has_nondeterministic_general_loop(root)
            && unbounded_ambiguity_exponent(root) < 2;
        let hybrid_line_fast_path = !hybrid_direct_captures
            && !hybrid_short_direct_captures
            && !opts.dfa_floor_rescue
            && opts.capture_count > 0
            && min_len > 0
            && k_map.is_empty()
            && line_slice_safe(root)
            && anchored_to_bol(root)
            && anchored_to_eol(root)
            && !has_ambiguous_general_loop(root)
            && !has_unproven_general_loop(root)
            && loops_confined_within_line(root, opts.line_terminator)
            && trailing_forbids_byte(root, opts.line_terminator);
        let hybrid_run_from_body = if hybrid_direct_captures {
            quote! {
                #required_guard
                #search_state_decl
                #run_forward_call
                #k_map
            }
        } else {
            let short_direct_try = if hybrid_short_direct_captures {
                quote! {
                    if bytes.len() <= 1024 {
                        #search_state_decl
                        return #run_forward_call #k_map;
                    }
                }
            } else {
                TokenStream::new()
            };
            let line_try = if hybrid_line_fast_path {
                let term = Literal::u8_unsuffixed(opts.line_terminator);
                quote! {
                    if from < bytes.len() {
                        let line_start = if from == 0 || bytes[from - 1] == #term {
                            from
                        } else if bytes[from] == #term {
                            from + 1
                        } else {
                            usize::MAX
                        };
                        if line_start < bytes.len() {
                            let line_end = #rt::find_byte_set(bytes, line_start, &[#term])
                                .unwrap_or(bytes.len());
                            if line_end - line_start >= MIN_LEN {
                                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                                if let ::core::option::Option::Some(end) =
                                    (#entry_arg)(&bytes[..line_end], &mut caps, line_start)
                                    && end == line_end
                                {
                                    return ::core::option::Option::Some((line_start, end, caps));
                                }
                            }
                        }
                    }
                }
            } else {
                TokenStream::new()
            };
            quote! {
                #short_direct_try
                #required_guard
                #search_state_decl
                #line_try
                let (start, expected_end) = match #dfa_span_search {
                    #rt::DfaSpanOutcome::Found(start, end) => (start, end),
                    #rt::DfaSpanOutcome::NoMatch => return ::core::option::Option::None,
                    #rt::DfaSpanOutcome::Quit => {
                        return #run_forward_call;
                    }
                };
                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                if let ::core::option::Option::Some(end) = (#entry_arg)(#verification_bytes, &mut caps, start)
                    && end == expected_end
                {
                    return ::core::option::Option::Some((start, end, caps));
                }
                // A disagreement is a DFA defect, not permission to change the
                // answer. Preserve semantics by rerunning the ordinary search.
                #run_forward_call
            }
        };
        quote! {
            #hybrid_span_impl

            #hybrid_span_unfiltered_impl

            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #invocation_start_decl
                #length_gate
                #end_suffix_guard
                #anchored_prefix_guard
                #hybrid_run_from_body
            }
        }
    } else if let Some(validator) = &anchored_ascii_validator_tokens {
        quote! {
            #validator

            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #invocation_start_decl
                #length_gate
                #end_suffix_guard
                #anchored_prefix_guard
                #required_guard
                #search_state_decl
                #run_forward_call
                    #k_map
            }
        }
    } else if let Some((_, span_module)) = &span_matcher {
        quote! {
            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #required_guard
                #span_module::run_from(bytes, from)
            }

            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #invocation_start_decl
                #length_gate
                #end_suffix_guard
                #anchored_prefix_guard
                #required_guard
                #search_state_decl
                #run_forward_call
                    #k_map
            }
        }
    } else {
        quote! {
            #[inline]
            pub fn run_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize, Caps)> {
                #invocation_start_decl
                #length_gate
                #end_suffix_guard
                #anchored_prefix_guard
                #required_guard
                #search_state_decl
                #run_forward_call
                    #k_map
            }
        }
    };
    let capture_prefilter = opts.capture_count > 0
        && !k_reset
        && !opts.right_to_left
        && hybrid_dfa.is_none()
        && span_matcher.is_none()
        && matches!(strategy, SearchStrategy::Literals);
    let capture_required_guard = capture_prefilter
        .then(|| {
            opts.required_facts
                .ascii_bytes
                .iter()
                .copied()
                .min_by_key(|&byte| byte_rank(byte))
        })
        .flatten()
        .map_or_else(TokenStream::new, |byte| {
            let byte = Literal::u8_suffixed(byte);
            quote! {
                if !#rt::contains_byte(bytes, from, #byte) {
                    return ::core::option::Option::None;
                }
            }
        });
    let run_captures_from = if hybrid_dfa.is_some() {
        let capture_search = if hybrid_capture_span {
            quote! {
                run_span_from_unfiltered(bytes, from).map(|(start, end)| {
                    (start, end, [::core::option::Option::None; NCAPS])
                })
            }
        } else {
            quote!(run_from(bytes, from))
        };
        let search = emit_start_search(
            root,
            opts,
            capture_search,
            quote!(::core::option::Option::None),
        );
        Some(quote! {
            #[inline]
            pub fn run_captures_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #search
            }
        })
    } else {
        capture_prefilter.then(|| {
            let candidate = if em.fuse_run_end && fused_entry.is_some() {
                quote! {
                    let (candidate, _) = scan(bytes, from)?;
                }
            } else {
                quote! {
                    let candidate = scan(bytes, from)?;
                }
            };
            quote! {
                #[inline]
                pub fn run_captures_from(
                    bytes: &[u8],
                    from: usize,
                ) -> ::core::option::Option<(usize, usize, Caps)> {
                    #capture_required_guard
                    let scan = #next_start_arg;
                    #candidate
                    run_from(bytes, candidate)
                }
            }
        })
    };
    let selected_runtime_shape = select_runtime_shape(RuntimeShapeInput {
        reverse: opts.right_to_left,
        span_matcher: span_matcher.is_some() || anchored_ascii_validator.is_some(),
        span_count: count_plan.backend == PlanBackend::Span,
        hybrid_dfa: hybrid_dfa.is_some(),
        hybrid_dfa_needs_memo: count_suffix_matcher.is_some() || is_line_spanning_lazy_match(root),
        specialized_count: custom_count || !count_fn.is_empty(),
        capture_prefilter,
        resettable_start: has_k_reset,
    });
    let dfa_count = (hybrid_dfa.is_some()
        && matches!(selected_runtime_shape, SelectedRuntimeShape::ForwardSpan))
    .then(|| {
        quote! {
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_spans(bytes, #utf8_lit, MIN_LEN, run_span_from_unfiltered)
            }
        }
    });
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        match selected_runtime_shape {
            SelectedRuntimeShape::Forward => RegexImplShape::Forward,
            SelectedRuntimeShape::ForwardMemo => RegexImplShape::ForwardMemo,
            SelectedRuntimeShape::ForwardReset => RegexImplShape::ForwardReset,
            SelectedRuntimeShape::ForwardSpan | SelectedRuntimeShape::ForwardSpanMemo
                if hybrid_dfa.is_some() =>
            {
                RegexImplShape::ForwardSpanOperations
            }
            SelectedRuntimeShape::ForwardSpan => RegexImplShape::ForwardSpan,
            SelectedRuntimeShape::ForwardSpanMemo => RegexImplShape::ForwardSpanMemo,
            SelectedRuntimeShape::ForwardPrefilter => RegexImplShape::ForwardPrefilter,
            SelectedRuntimeShape::ForwardPrefilterCount => RegexImplShape::ForwardPrefilterCount,
            SelectedRuntimeShape::Backward => RegexImplShape::Backward,
        },
        opts.bytes,
        !names.is_empty(),
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let span_defs = span_matcher
        .as_ref()
        .map(|(tokens, _)| tokens)
        .cloned()
        .unwrap_or_default();
    let count_suffix_defs = count_suffix_matcher
        .as_ref()
        .map(|(tokens, _)| tokens)
        .cloned()
        .unwrap_or_default();
    let dfa_tables_def = hybrid_dfa
        .map(|dfa| emit_dfa_tables(dfa, rt, tables))
        .unwrap_or_default();
    let native_dfa_count_support = uses_dfa_count_tables.then(|| {
        if hybrid_dfa.is_none() {
            return dfa_count_support
                .as_ref()
                .expect("the selected DFA count retains its dedicated tables")
                .dedicated
                .clone();
        }
        quote! {
            use self::{
                TERMINATOR as COUNT_TERMINATOR,
                f_tables as count_f_tables,
                f_find_end as count_f_find_end,
                f_find_end_ascii as count_f_find_end_ascii,
                run_span_from_unfiltered as count_run_span_from,
            };
        }
    });
    let funcs = &em.funcs;
    let tokens = quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            #span_defs
            #count_suffix_defs
            pub const NCAPS: usize = #ncaps;
            pub const MIN_LEN: usize = #min_len_const;
            pub const NGROUPS: usize = #ngroups;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            #ctx_def
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #name_index_fn
            #dfa_tables_def
            #( #funcs )*

            #next_start_def

            /// Run the matcher starting exactly at byte position `start`.
            #[inline]
            pub fn entry(
                bytes: &[u8],
                caps: &mut Caps,
                #memo_param
                #budget_param
                start: usize,
            ) -> ::core::option::Option<usize> {
                #entry_body
            }

            #run_from
            #run_captures_from
            #native_dfa_count_support
            #dfa_count
            #count_fn
        }

        #regex_impl
        #push_type
    };
    (tokens, facts)
}

/// Whether every match of `node` begins with a plain single-byte line-start
/// anchor (`AnchorKind::Bol`, excluding CRLF and multi-terminator dialects).
fn anchored_to_bol(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::Bol) => true,
        Node::Concatenate(children) => children.first().is_some_and(anchored_to_bol),
        Node::Capture { child, .. } | Node::Atomic(child) => anchored_to_bol(child),
        Node::Alternate(branches) => !branches.is_empty() && branches.iter().all(anchored_to_bol),
        _ => false,
    }
}

/// Whether every match of `node` ends with a plain single-byte line-end anchor
/// (`AnchorKind::Eol`, excluding CRLF and multi-terminator dialects).
fn anchored_to_eol(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::Eol) => true,
        Node::Concatenate(children) => children.last().is_some_and(anchored_to_eol),
        Node::Capture { child, .. } | Node::Atomic(child) => anchored_to_eol(child),
        Node::Alternate(branches) => !branches.is_empty() && branches.iter().all(anchored_to_eol),
        _ => false,
    }
}

/// Whether `unit` cannot match the ASCII byte `byte`.
fn unit_forbids_byte(unit: &SingleUnit, byte: u8) -> bool {
    let ch = char::from(byte);
    match unit {
        SingleUnit::One(c) => *c != ch,
        SingleUnit::Notone(c) => *c == ch,
        SingleUnit::Set(cc) => !cc.contains(ch),
    }
}

/// Whether `node` can match at most one span from any starting position without
/// internal backtracking. Used to distinguish deterministic prefix-free loop
/// bodies (such as `(?:(?:\[[^\]]*?\]|\([^\)]*?\)): )*`) from exponential ones.
fn node_is_deterministic(node: &Node) -> bool {
    match node {
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::Anchor(_)
        | Node::Boundary(_) => true,
        Node::Capture { child, .. } | Node::Atomic(child) => node_is_deterministic(child),
        Node::SingleLoop { min, max, kind, .. } => *min == *max || matches!(kind, LoopKind::Atomic),
        Node::Concatenate(children) => {
            for (i, child) in children.iter().enumerate() {
                if node_is_deterministic(child) {
                    continue;
                }
                let Node::SingleLoop { unit, .. } = child else {
                    return false;
                };
                let rest = &children[i + 1..];
                let Some(firsts) = branch_first_bytes_sequence(rest) else {
                    return false;
                };
                if firsts.is_empty() || !firsts.iter().all(|&b| unit_forbids_byte(unit, b)) {
                    return false;
                }
            }
            true
        }
        Node::Alternate(branches) => {
            let mut seen = [false; 128];
            for branch in branches {
                if !node_is_deterministic(branch) {
                    return false;
                }
                let Some(firsts) = branch_first_bytes(branch) else {
                    return false;
                };
                if firsts.is_empty() {
                    return false;
                }
                for b in firsts {
                    if b >= 128 || seen[b as usize] {
                        return false;
                    }
                    seen[b as usize] = true;
                }
            }
            true
        }
        _ => false,
    }
}

/// Whether `node` contains an unbounded general loop whose body is not proven
/// deterministic (so repeated iterations could branch exponentially).
fn has_nondeterministic_general_loop(node: &Node) -> bool {
    if let Node::Loop {
        child, max, kind, ..
    } = node
        && *max == INFINITE
        && !matches!(kind, LoopKind::Atomic)
    {
        let (lo, hi) = child.width();
        if (lo != hi || has_choice_point(child, Dir::Forward)) && !node_is_deterministic(child) {
            return true;
        }
    }
    match node {
        Node::Concatenate(v) | Node::Alternate(v) => {
            v.iter().any(has_nondeterministic_general_loop)
        }
        Node::Loop { child, .. }
        | Node::Capture { child, .. }
        | Node::Atomic(child)
        | Node::Lookaround { child, .. } => has_nondeterministic_general_loop(child),
        Node::BackreferenceConditional { yes, no, .. } => {
            has_nondeterministic_general_loop(yes) || has_nondeterministic_general_loop(no)
        }
        Node::ExpressionConditional { cond, yes, no } => {
            has_nondeterministic_general_loop(cond)
                || has_nondeterministic_general_loop(yes)
                || has_nondeterministic_general_loop(no)
        }
        _ => false,
    }
}

/// Whether running `node` on `&bytes[..line_end]` (where `bytes[line_end]` is
/// the single-byte line terminator) preserves every assertion's semantics.
fn line_slice_safe(node: &Node) -> bool {
    match node {
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::SingleLoop { .. }
        | Node::Anchor(AnchorKind::Bol | AnchorKind::Eol) => true,
        Node::Boundary(kind) => !matches!(kind, BoundaryKind::NonPythonAsciiBoundary),
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().all(line_slice_safe),
        Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
            line_slice_safe(child)
        }
        _ => false,
    }
}

/// Whether no consuming atom in `node` can match the ASCII byte `byte`.
fn node_forbids_byte(node: &Node, byte: u8) -> bool {
    let ch = char::from(byte);
    match node {
        Node::Empty | Node::Nothing | Node::Anchor(_) | Node::Boundary(_) => true,
        Node::One(c) => *c != ch,
        Node::Notone(c) => *c == ch,
        Node::Set(cc) => !cc.contains(ch),
        Node::Multi(s) => !s.as_bytes().contains(&byte),
        Node::SingleLoop { unit, .. } => unit_forbids_byte(unit, byte),
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().all(|c| node_forbids_byte(c, byte)),
        Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
            node_forbids_byte(child, byte)
        }
        _ => false,
    }
}

/// Whether every loop in `node` is guaranteed never to observe a difference
/// between EOF at `line_end` and `bytes[line_end] == term` on a successful
/// single-line match: each loop either forbids `term`, or is followed by a
/// sequence requiring an ASCII byte the loop cannot match (so it must stop
/// strictly before `line_end` on any match within the line). Inside an
/// alternation, every branch must forbid `term` so an earlier branch cannot
/// fail at `line_end` and spuriously fall through to a later branch.
fn loops_confined_within_line(node: &Node, term: u8) -> bool {
    match node {
        Node::SingleLoop { unit, .. } => unit_forbids_byte(unit, term),
        Node::Loop { child, .. } => loops_confined_within_line(child, term),
        Node::Concatenate(children) => {
            for (i, child) in children.iter().enumerate() {
                if loops_confined_within_line(child, term) {
                    continue;
                }
                let inner = unwrap_capture(child);
                let Node::SingleLoop { unit, .. } = inner else {
                    return false;
                };
                let rest = &children[i + 1..];
                let stopped_before_eol = rest.iter().any(|next| {
                    required_ascii_bytes(next)
                        .into_iter()
                        .any(|b| unit_forbids_byte(unit, b))
                });
                if !stopped_before_eol {
                    return false;
                }
            }
            true
        }
        Node::Alternate(v) => v.iter().all(|c| node_forbids_byte(c, term)),
        Node::Capture { child, .. } | Node::Atomic(child) => {
            loops_confined_within_line(child, term)
        }
        _ => true,
    }
}

fn unwrap_capture(mut node: &Node) -> &Node {
    while let Node::Capture { child, .. } | Node::Atomic(child) = node {
        node = child;
    }
    node
}

/// Whether no trailing consuming element of `node` (walking backward from the
/// end through nullable elements) can match the ASCII byte `byte`.
fn trailing_forbids_byte(node: &Node, byte: u8) -> bool {
    let ch = char::from(byte);
    match node {
        Node::Empty | Node::Anchor(_) | Node::Boundary(_) => true,
        Node::One(c) => *c != ch,
        Node::Notone(c) => *c == ch,
        Node::Multi(s) => s.bytes().last().is_none_or(|b| b != byte),
        Node::Set(cc) => !cc.contains(ch),
        Node::SingleLoop { unit, .. } => match unit {
            SingleUnit::One(c) => *c != ch,
            SingleUnit::Notone(c) => *c == ch,
            SingleUnit::Set(cc) => !cc.contains(ch),
        },
        Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
            trailing_forbids_byte(child, byte)
        }
        Node::Concatenate(children) => {
            for child in children.iter().rev() {
                if !trailing_forbids_byte(child, byte) {
                    return false;
                }
                if !node_nullable(child) {
                    return true;
                }
            }
            true
        }
        Node::Alternate(branches) => branches
            .iter()
            .all(|branch| trailing_forbids_byte(branch, byte)),
        _ => false,
    }
}

#[cfg(test)]
mod demand_tests {
    use super::*;
    use crate::RegexBuilder;

    #[test]
    fn hybrid_capture_fast_paths_fire_only_when_sound() {
        let log_line = RegexBuilder::new(
            "LogLine",
            r#"^(\S+) (\S+) \[([^\]]+)\] "(\w+) ([^ ]+)" (\d{3}) (\d+)$"#,
        )
        .dialect(Dialect::Rust)
        .multi_line(true)
        .analyze()
        .expect("LogLine analyzes");
        let (log_tokens, _) = emit_regex_reporting(&log_line.root, &log_line.ctx);
        let log_code = log_tokens.to_string();
        assert!(
            log_code.contains("let line_start ="),
            "LogLine should emit single-line capture fast path"
        );

        let unsafe_multiline = RegexBuilder::new("UnsafeLine", r"(?ms)^(.*)a$")
            .dialect(Dialect::Rust)
            .analyze()
            .expect("UnsafeLine analyzes");
        let (unsafe_tokens, _) =
            emit_regex_reporting(&unsafe_multiline.root, &unsafe_multiline.ctx);
        assert!(
            !unsafe_tokens.to_string().contains("let line_start ="),
            "cross-line greedy pattern must not emit single-line capture fast path"
        );

        let unsafe_alt = RegexBuilder::new("UnsafeAlt", r"(?m)^(?:([^\]]+)\]|(a))$")
            .dialect(Dialect::Rust)
            .analyze()
            .expect("UnsafeAlt analyzes");
        let (unsafe_alt_tokens, _) = emit_regex_reporting(&unsafe_alt.root, &unsafe_alt.ctx);
        assert!(
            !unsafe_alt_tokens.to_string().contains("let line_start ="),
            "alternation whose branch can cross newline must not emit single-line fast path"
        );

        let case29 = RegexBuilder::new(
            "Case29",
            r"^([^ ]+ [^ ]+) ([DIWEF])[1234]: ((?:(?:\[[^\]]*?\]|\([^\)]*?\)): )*)(.*?) \{([^\}]*)\}$",
        )
        .dialect(Dialect::Rust)
        .bytes(true)
        .analyze()
        .expect("Case29 analyzes");
        let (case29_tokens, _) = emit_regex_reporting(&case29.root, &case29.ctx);
        let case29_code = case29_tokens.to_string();
        assert!(
            case29_code.contains("bytes . len () <= 1024"),
            "Case29 should emit bounded short-haystack direct capture fast path"
        );

        let exp_loop = RegexBuilder::new("ExpLoop", r"^((a|aa)+)(b).*z$")
            .dialect(Dialect::Rust)
            .analyze()
            .expect("ExpLoop analyzes");
        let (exp_tokens, _) = emit_regex_reporting(&exp_loop.root, &exp_loop.ctx);
        assert!(
            !exp_tokens.to_string().contains("bytes . len () <= 1024"),
            "exponential general loop must not emit direct capture fast path"
        );
    }

    #[test]
    fn ascii_digit_end_count_requires_an_exact_word_bounded_field() {
        for (pattern, eligible) in [
            (r"\b\d{4}\b$", true),
            (r"\b(\d{4})\b$", true),
            (r"\b\d{3,4}\b$", false),
            (r"\b\d{4}\b", false),
            (r"\B\d{4}\b$", false),
            (r"\b\w{4}\b$", false),
            (r"\b\d{4}\b(?m:$)", false),
        ] {
            let analyzed = RegexBuilder::new("DigitEnd", pattern)
                .dialect(Dialect::Rust)
                .analyze()
                .expect("fixture compiles");
            assert_eq!(
                !fixed_ascii_digit_end_count(&analyzed.root, &analyzed.ctx).is_empty(),
                eligible,
                "{pattern}"
            );
        }
        let lookbehind = RegexBuilder::new("DigitEndLookbehind", r"(?<=A )\b\d{4}\b\z")
            .dialect(Dialect::DotNet)
            .analyze()
            .expect("lookbehind fixture compiles");
        assert!(fixed_ascii_digit_end_count(&lookbehind.root, &lookbehind.ctx).is_empty());
    }

    #[test]
    fn facts_only_demand_preserves_concrete_reporting() {
        for pattern in [
            "literal",
            r"(?:alpha|beta|gamma)",
            r"(?i)prefix[a-z]+",
            r"(?P<whole>a(?P<b>b)?c?z)",
            r"((a|aa)+)z",
            r"((a|aa)+)(a?)\z",
            r"[a-z]+|[0-9]+",
            r"(?-u:[ab]{98})[XYZ]",
        ] {
            let analyzed = RegexBuilder::new("Demand", pattern)
                .dialect(Dialect::Rust)
                .analyze()
                .unwrap();
            let (tokens, expected) = emit_regex_reporting(&analyzed.root, &analyzed.ctx);
            assert!(!tokens.is_empty(), "{pattern}");
            assert_eq!(
                emit_regex_facts(&analyzed.root, &analyzed.ctx),
                expected,
                "{pattern}"
            );
        }
    }

    #[test]
    fn discarded_general_assembly_preserves_count_support_and_facts() {
        for pattern in [
            r"(?P<whole>a(?P<b>b)?c?z)",
            r"((a|aa)+)z",
            r"((a|aa)+)(a?)\z",
            r"(?m)^",
        ] {
            let analyzed = RegexBuilder::new("CountDemand", pattern)
                .dialect(Dialect::Rust)
                .analyze()
                .unwrap();
            let mut full_count = None;
            let mut demand_count = None;
            let (full, expected) = emit_regex_selected(
                &analyzed.root,
                &analyzed.ctx,
                &DfaTableSource::Inline,
                &mut full_count,
                true,
                None,
                SelectedEmitMode::Assemble,
            );
            let (discarded, actual) = emit_regex_selected(
                &analyzed.root,
                &analyzed.ctx,
                &DfaTableSource::Inline,
                &mut demand_count,
                true,
                None,
                SelectedEmitMode::FactsOnly,
            );
            assert!(!full.is_empty(), "{pattern}");
            assert!(discarded.is_empty(), "{pattern}");
            assert_eq!(actual, expected, "{pattern}");
            let full_count = full_count.unwrap();
            let demand_count = demand_count.unwrap();
            assert_eq!(
                demand_count.tokens.to_string(),
                full_count.tokens.to_string(),
                "{pattern}"
            );
            assert_eq!(demand_count.plan, full_count.plan, "{pattern}");
            assert_eq!(demand_count.backends, full_count.backends, "{pattern}");
            assert_eq!(demand_count.portable, full_count.portable, "{pattern}");
        }
    }
}
