//! End-terminal class guards, guarded DFA, reverse end-word, and boundary-literal lowerers.

use super::*;

pub(in crate::emit) fn end_terminal_class_guard(
    root: &Node,
    opts: &EmitContext,
    on_miss: TokenStream,
) -> TokenStream {
    if opts.bytes
        || opts.right_to_left
        || !opts.heuristics
        || end_anchor_kind(root) != Some(AnchorKind::End)
    {
        TokenStream::new()
    } else {
        end_required_ascii_mask(root)
            .filter(|&mask| mask != u128::MAX)
            .map_or_else(TokenStream::new, |mask| {
                let mask = Literal::u128_suffixed(mask);
                quote! {
                    {
                        let ::core::option::Option::Some(&terminal_byte) = bytes.last() else {
                            #on_miss
                        };
                        // A UTF-8 continuation byte cannot prove a final-scalar mismatch.
                        if terminal_byte.is_ascii() && ((#mask >> terminal_byte) & 1) == 0 {
                            #on_miss
                        }
                    }
                }
            })
    }
}

pub(in crate::emit) fn long_end_terminal_class_guard(
    root: &Node,
    opts: &EmitContext,
    on_miss: TokenStream,
) -> TokenStream {
    if anchored_to_start(root) {
        return TokenStream::new();
    }
    let guard = end_terminal_class_guard(root, opts, on_miss);
    if guard.is_empty() {
        guard
    } else {
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        quote! {
            if bytes.len() > #short_max {
                #guard
            }
        }
    }
}

pub(super) fn lower_reverse_class_presence(
    module: &Ident,
    cx: &RegexCountContext<'_>,
) -> Option<TokenStream> {
    let opts = cx.opts;
    let root = cx.reverse_count_root;
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || !cx.end_suffix_count_guard.is_empty()
        || anchored_to_start(root)
        || has_match_start_reset(root)
        || unbounded_wildcards(root) == 0
        || leading_literal_set(root).is_some()
    {
        return None;
    }
    let terminal_mask = end_required_ascii_mask(root)?;
    let mask = |ranges: &[(u8, u8)]| {
        ranges
            .iter()
            .flat_map(|&(low, high)| low..=high.min(127))
            .fold(0u128, |mask, byte| mask | (1u128 << byte))
    };
    let (required, required_high) = required_character_classes(root)
        .iter()
        .filter_map(class_run_ranges)
        .map(|(ranges, high)| (mask(&ranges), high))
        .filter(|(mask, _)| (1..=16).contains(&mask.count_ones()))
        .filter(|(mask, _)| terminal_mask & !mask != 0)
        .min_by_key(|(mask, high)| (*high, mask.count_ones()))?;
    let plan = opts.reverse()?;
    let probe_module = format_ident!("{module}_probe");
    let definitions = super::reverse::emit_reverse_probe_module(plan, opts, &probe_module)?;
    let rt = &opts.runtime_path;
    let required = Literal::u128_suffixed(required);
    let required_high = Literal::u128_suffixed(if required_high { u128::MAX } else { 0 });
    let min_len = Literal::usize_unsuffixed(REVERSE_PROBE_MIN_LEN);
    let budget = Literal::usize_unsuffixed(REVERSE_PROBE_MAX_BUDGET);
    Some(quote! {
        #definitions
        #[inline(never)]
        fn count_with_required_class(bytes: &[u8]) -> usize {
            if bytes.len() >= #min_len
                && let ::core::option::Option::Some(found) =
                    #probe_module::probe(bytes, (bytes.len() >> 6).min(#budget))
            {
                return usize::from(found);
            }
            const REQUIRED_CLASS: #rt::ByteClass = #rt::ByteClass::new(#required, #required_high);
            if REQUIRED_CLASS.find(bytes, 0).is_none() {
                return 0;
            }
            usize::from(#module::is_match(bytes))
        }
        if bytes.len() >= 64 {
            return count_with_required_class(bytes);
        }
    })
}

pub(super) fn lower_end_anchored_reverse(
    module: &Ident,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let root = cx.reverse_count_root;
    if opts.heuristics
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !opts.right_to_left
        && end_anchor_kind(root) == Some(AnchorKind::End)
        && unconditionally_matches_at_end(root)
    {
        return quote! {
            #[inline]
            pub fn count(_bytes: &[u8]) -> usize {
                1
            }
        };
    }
    let end_class_count_guard = cx.end_class_count_guard;
    let required_count_guard = cx.required_count_guard;
    let end_suffix_count_guard = cx.end_suffix_count_guard;
    let terminal_guard = end_count_terminal_guard(cx);
    let plan = cx
        .opts
        .reverse()
        .expect("the reverse count family is offered only with a reverse plan");
    let reverse_probe_guard = if required_count_guard.is_empty() {
        TokenStream::new()
    } else {
        super::reverse::reverse_program_guard(plan, &cx.opts.runtime_path, quote! { return 0; })
    };
    if plan.positional_pike() {
        let module_defs =
            emit_reverse_count(plan, cx.opts, module, !required_count_guard.is_empty());
        let max = Literal::u64_unsuffixed(ASSERTION_REVERSE_MIN_LEN);
        let dense = assertion_density_probe(
            cx.opts.line_terminator,
            cx.opts
                .required_facts
                .trailing_literal
                .as_ref()
                .map(String::len),
        );
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #end_suffix_count_guard
                #end_class_count_guard
                #terminal_guard
                #reverse_probe_guard
                #required_count_guard
                #module_defs
                if bytes.len() <= #max || #dense {
                    usize::from(run_from(bytes, 0).is_some())
                } else {
                    usize::from(#module::is_match(bytes))
                }
            }
        };
    }
    let probed = (!required_count_guard.is_empty())
        .then(|| super::reverse::emit_reverse_count_with_probe(plan, cx.opts, module, true))
        .flatten();
    if let Some(module_defs) = probed {
        let min_len = Literal::usize_unsuffixed(REVERSE_PROBE_MIN_LEN);
        let budget = Literal::usize_unsuffixed(REVERSE_PROBE_MAX_BUDGET);
        // A short backward walk often settles the answer from the fixed end,
        // before content guards scan the whole haystack.
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #end_suffix_count_guard
                #end_class_count_guard
                #terminal_guard
                #reverse_probe_guard
                #module_defs
                if bytes.len() >= #min_len
                    && let ::core::option::Option::Some(found) =
                        #module::probe(bytes, (bytes.len() >> 6).min(#budget))
                {
                    return usize::from(found);
                }
                #required_count_guard
                usize::from(#module::is_match(bytes))
            }
        };
    }
    let module_defs = emit_reverse_count(plan, cx.opts, module, !required_count_guard.is_empty());
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #end_suffix_count_guard
            #end_class_count_guard
            #terminal_guard
            #reverse_probe_guard
            #required_count_guard
            #module_defs
            usize::from(#module::is_match(bytes))
        }
    }
}

/// Returns zero when a budgeted backward walk dies at every end a match of an
/// end-anchored pattern may reach, before any family scans forward.
pub(super) fn end_reverse_probe_guard(cx: &RegexCountContext<'_>) -> TokenStream {
    let opts = cx.opts;
    let root = cx.reverse_count_root;
    if !opts.heuristics
        || opts.right_to_left
        || end_anchor_kind(root).is_none()
        || anchored_to_start(root)
        || has_boundary_assertion(root)
    {
        return TokenStream::new();
    }
    let Some(plan) = opts.reverse() else {
        return TokenStream::new();
    };
    let module = format_ident!("__regexity_end_probe");
    let Some(definitions) = super::reverse::emit_reverse_probe_module(plan, opts, &module) else {
        return TokenStream::new();
    };
    let min_len = Literal::usize_unsuffixed(REVERSE_PROBE_MIN_LEN);
    let budget = Literal::usize_unsuffixed(REVERSE_PROBE_MAX_BUDGET);
    quote! {
        #definitions
        if bytes.len() >= #min_len
            && #module::probe(bytes, (bytes.len() >> 6).min(#budget))
                == ::core::option::Option::Some(false)
        {
            return 0;
        }
    }
}

/// The shortest haystack on which a count probes backward before its content guards.
pub(super) const REVERSE_PROBE_MIN_LEN: usize = 1024;

/// The most bytes that backward probe may walk before it yields to the guards.
pub(super) const REVERSE_PROBE_MAX_BUDGET: usize = 256;

/// The fewest bytes a forward probe from the anchor walks before it yields to
/// the guards, which covers a typical first line.
pub(super) const FORWARD_PROBE_MIN_BUDGET: usize = 128;

pub(super) fn lower_count_suffix(count_module: &Ident) -> TokenStream {
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            usize::from(self::#count_module::is_match(bytes))
        }
    }
}

pub(super) fn lower_line_spanning(cx: &RegexCountContext<'_>) -> TokenStream {
    let opts = cx.opts;
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.is_empty() {
                0
            } else {
                1 + bytes[..bytes.len() - 1]
                    .iter()
                    .filter(|&&byte| byte == #terminator)
                    .count()
            }
        }
    }
}

pub(super) fn boundary_prefix_count_covers_required_guard(root: &Node, opts: &EmitContext) -> bool {
    if opts.bytes || opts.right_to_left {
        return false;
    }
    let Some(BoundaryLiteralCount::Verified {
        literals,
        ci: false,
        ..
    }) = boundary_wrapped_literal_count(root)
    else {
        return false;
    };
    let Node::Concatenate(children) = root else {
        return false;
    };
    let [_, inner, _] = children.as_slice() else {
        return false;
    };
    if !matches!(peel_capture(inner), Node::Alternate(_))
        || !(2..=4).contains(&literals.len())
        || !literals.iter().any(|literal| literal.len() == 1)
        || !literals.iter().all(|literal| literal.is_ascii())
    {
        return false;
    }
    let alternatives = mandatory_literal_alternations(root);
    if alternatives.is_empty()
        || !alternatives.iter().all(|required| {
            literals
                .iter()
                .all(|literal| required.iter().any(|needle| literal.contains(needle)))
        })
    {
        return false;
    }
    let fixed = required_literals(root);
    let bytes = required_ascii_bytes(root);
    let classes = required_character_classes(root);
    literals.iter().all(|literal| {
        fixed.iter().all(|required| literal.contains(required))
            && bytes
                .iter()
                .chain(&opts.required_facts.ascii_bytes)
                .all(|byte| literal.as_bytes().contains(byte))
            && classes
                .iter()
                .chain(&opts.required_facts.classes)
                .all(|class| literal.bytes().any(|byte| class.contains(char::from(byte))))
    })
}

pub(super) fn lower_shared_span(
    span_module: &Ident,
    span_count: Option<&TokenStream>,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    if opts.heuristics
        && !opts.bytes
        && !opts.right_to_left
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && span_count.is_some()
        && let Some(BoundaryLiteralCount::Exact {
            start,
            end,
            literals,
            ci: true,
        }) = boundary_wrapped_literal_count(cx.reverse_count_root)
        && let [literal] = literals.as_slice()
        && let Some(body) = lower_folded_boundary_pair(literal, start, end, cx)
    {
        return body;
    }
    let end_suffix_count_guard = cx.end_suffix_count_guard;
    // Count checks the final byte once per haystack, so short inputs need no gate.
    let terminal_guard = end_suffix_count_guard
        .is_empty()
        .then(|| end_terminal_class_guard(cx.reverse_count_root, cx.opts, quote! { return 0; }));
    let repeated_prefix_scan = span_count.is_some()
        && !cx.required_count_guard.is_empty()
        && boundary_prefix_count_covers_required_guard(cx.reverse_count_root, cx.opts);
    let required_count_guard = (!repeated_prefix_scan).then_some(cx.required_count_guard);
    let nullable_count_guard = cx.nullable_count_guard;
    let guards = quote! {
        #end_suffix_count_guard
        #terminal_guard
        #nullable_count_guard
        #required_count_guard
    };
    // The span module's count is complete alone, so its guards are optional
    // here, and they would only repeat tests it already opens with.
    let short_folded_counter = span_count.is_some()
        && matches!(
            boundary_wrapped_literal_count(cx.reverse_count_root),
            Some(BoundaryLiteralCount::Exact { literals, ci: true, .. })
                if literals.len() == 1 && literals[0].len() == 2 && literals[0].is_ascii()
        );
    let guards = if short_folded_counter
        || span_count.is_some_and(|body| starts_with_tokens(body, &guards))
    {
        TokenStream::new()
    } else {
        guards
    };
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #guards
            #span_module::count(bytes)
        }
    }
}

pub(super) fn lower_terminal_class_literal_span_count(
    cx: &RegexCountContext<'_>,
) -> Option<TokenStream> {
    let opts = cx.opts;
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return None;
    }
    let (literals, false) = literal_set_expansion(cx.reverse_count_root, 32, false)?.into_parts()
    else {
        return None;
    };
    let (terminals, prefixes) = terminal_class_literal_count(&literals)?;
    let min_len = prefixes.iter().map(String::len).min()? + 1;
    let count = emit_terminal_class_literal_count(&terminals, &prefixes, &opts.runtime_path);
    Some(quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < #min_len {
                return 0;
            }
            #count
        }
    })
}

pub(super) fn merged_unicode_literal_set(literals: &[String], ci: bool, bytes: bool) -> bool {
    !bytes
        && (2..=8).contains(&literals.len())
        && literals.iter().all(|literal| !literal.is_empty())
        && literals.iter().any(|literal| !literal.is_ascii())
        && literals
            .iter()
            .flat_map(|literal| literal.chars())
            .all(|character| {
                (character.is_ascii() || character.len_utf8() == 2)
                    && (!ci || !character.is_ascii_alphabetic())
            })
}

/// The ASCII punctuation character every literal has at one character offset.
/// It has no case variant, so it is an exact probe for every folded spelling.
pub(super) fn folded_punctuation_probe(literals: &[String]) -> Option<(u8, usize)> {
    literals
        .first()?
        .chars()
        .enumerate()
        .find_map(|(offset, character)| {
            (character.is_ascii_punctuation()
                && literals
                    .iter()
                    .all(|literal| literal.chars().nth(offset) == Some(character)))
            .then_some((character as u8, offset))
        })
}

pub(super) fn lower_captured_exact_literal_set(
    literals: &[String],
    case_insensitive: bool,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    if !case_insensitive
        && cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && let Some(count) = emit_prefixed_literal_triple_count(literals, &cx.opts.runtime_path)
    {
        return count;
    }
    if !case_insensitive
        && cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && let Some(literals) = independent_literal_count(literals, false)
    {
        return emit_independent_literal_count(&literals, &cx.opts.runtime_path);
    }
    if !case_insensitive
        && cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && let Some((class, pair)) = paired_class_literals(literals)
    {
        return lower_paired_class(class, pair, cx);
    }
    if !case_insensitive
        && cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && let Some((class, literals)) = disjoint_class_literal_set(literals, false)
    {
        return lower_disjoint_class_literals(class, literals, cx);
    }
    if literals.len() > 8
        && !case_insensitive
        && !cx.opts.bytes
        && cx
            .opts
            .forced_for(RegexOperation::Count)
            .or(cx.opts.forced_backend)
            .is_none()
        && let Some(plan) = path_opener_count(cx.reverse_count_root)
    {
        return lower_path_opener(plan, cx, Some(literals));
    }
    let terminal_count = if !case_insensitive
        && cx.opts.heuristics
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && let Some(terminal) = terminal_literal_count(literals)
        && terminal.is_ascii_punctuation()
    {
        let min_len = literals
            .iter()
            .map(String::len)
            .min()
            .expect("nonempty literal set");
        let count = emit_terminal_literal_count(literals, terminal, &cx.opts.runtime_path);
        Some(quote! {
            if bytes.len() <= 256 {
                if bytes.len() < #min_len {
                    return 0;
                }
                return #count;
            }
        })
    } else {
        None
    };
    let optional_literal_probe = if literals.len() > 8
        && !case_insensitive
        && cx.opts.heuristics
        && cx.opts.semantic_profile.dialect == Dialect::Rust
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && let Some(plan) = fixed_opener_field_count(cx.reverse_count_root, false)
        && plan.anchors.len() == 1
        && plan.branches.len() > 1
        && plan.branches.iter().all(|branch| {
            branch.anchor_piece == 0
                && matches!(branch.pieces.last(), Some(FixedFieldPiecePlan::Literal(_)))
                && branch.pieces.iter().all(|piece| match piece {
                    FixedFieldPiecePlan::Literal(literal) => literal.is_ascii(),
                    FixedFieldPiecePlan::Run {
                        ascii_only: true,
                        min: 0,
                        max: 1,
                        ..
                    } => true,
                    FixedFieldPiecePlan::Run { .. } => false,
                })
                && branch
                    .pieces
                    .iter()
                    .filter(|piece| matches!(piece, FixedFieldPiecePlan::Run { .. }))
                    .count()
                    >= 2
                && branch.pieces.iter().enumerate().all(|(index, piece)| {
                    let FixedFieldPiecePlan::Run { ascii_mask, .. } = piece else {
                        return true;
                    };
                    branch.pieces[index + 1..]
                        .iter()
                        .find_map(|piece| match piece {
                            FixedFieldPiecePlan::Literal(literal) => literal.first(),
                            FixedFieldPiecePlan::Run { .. } => None,
                        })
                        .is_some_and(|&byte| ascii_mask & (1u128 << byte) == 0)
                })
        }) {
        literals[0]
            .bytes()
            .filter(|byte| !plan.anchors[0].contains(byte))
            .filter(|&byte| {
                literals
                    .iter()
                    .all(|literal| literal.as_bytes().contains(&byte))
            })
            .min_by_key(|&byte| byte_rank(byte))
            .map(Literal::u8_unsuffixed)
    } else {
        None
    };
    let rt = &cx.opts.runtime_path;
    if case_insensitive && !cx.opts.bytes {
        let compact = compact_folded_literals(literals);
        if !compact.is_empty()
            && compact.len() < literals.len()
            && compact.len() <= 32
            && let Some((probe, offset)) = folded_punctuation_probe(&compact)
        {
            let probe = Literal::u8_unsuffixed(probe);
            let offset = Literal::usize_unsuffixed(offset);
            let compact = compact.iter().map(|literal| Literal::string(literal));
            return quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #rt::count_folded_punctuated_literals(bytes, #probe, #offset, &[#(#compact),*])
                }
            };
        }
    }
    if let [literal] = literals
        && !case_insensitive
    {
        let needle_bytes = literal_needle(cx.opts.bytes, literal);
        let needle = Literal::byte_string(&needle_bytes);
        let body = exact_literal_count_body(&needle_bytes, rt, &quote!(count_finder()));
        return quote! {
            static COUNT_FINDER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();

            #[inline]
            fn count_finder() -> &'static #rt::Substring {
                COUNT_FINDER.get_or_init(|| #rt::Substring::new(#needle))
            }

            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #body
            }
        };
    }
    let (set_type, initializer) =
        if cx.opts.bytes && literals.iter().any(|literal| !literal.is_ascii()) {
            // Byte-mode AST strings store bytes as characters, not UTF-8 text.
            let literals = literals
                .iter()
                .map(|literal| Literal::byte_string(&literal_needle(true, literal)));
            (
                quote!(#rt::AhoLiteralSet),
                quote!(#rt::AhoLiteralSet::new_bytes(&[#(#literals),*], #case_insensitive)),
            )
        } else {
            let merged = merged_unicode_literal_set(literals, case_insensitive, cx.opts.bytes);
            let literals = literals.iter().map(|literal| Literal::string(literal));
            if merged {
                (
                    quote!(#rt::MergedLiteralSet),
                    quote!(#rt::MergedLiteralSet::new(&[#(#literals),*])),
                )
            } else {
                (
                    quote!(#rt::LiteralSet),
                    quote!(#rt::LiteralSet::new(&[#(#literals),*], #case_insensitive)),
                )
            }
        };
    let optional_literal_guard = optional_literal_probe.map(|byte| {
        quote! {
            if bytes.len() > 128
                // A non-short-circuit prefix check vectorizes without a search-helper call.
                && !bytes[..16].iter().fold(false, |present, &byte| present | (byte == #byte))
            {
                #[inline(never)]
                fn count_optional_literal_tail(bytes: &[u8]) -> usize {
                    if bytes.len() > 128 && !#rt::contains_byte(bytes, 0, #byte) {
                        return 0;
                    }
                    COUNT_LITERALS.get_or_init(|| #initializer).count(bytes)
                }
                return count_optional_literal_tail(bytes);
            }
        }
    });
    quote! {
        static COUNT_LITERALS: #rt::OnceLock<#set_type> = #rt::OnceLock::new();

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #terminal_count
            #optional_literal_guard
            COUNT_LITERALS
                .get_or_init(|| #initializer)
                .count(bytes)
        }
    }
}

pub(super) fn guarded_dfa_count_uses_table(
    max_bytes: Option<u32>,
    hybrid_quits: bool,
    required: Option<u8>,
) -> bool {
    !hybrid_quits && max_bytes.is_some() && required.is_some()
}

pub(super) fn lower_bounded_dfa(cx: &mut RegexCountContext<'_>) -> TokenStream {
    let fallback = super::nfa::emit_span_counter(
        cx.reverse_count_root,
        cx.opts
            .nfa()
            .expect("the bounded Count fallback retained its program"),
        cx.opts,
    );
    cx.uses_dfa_count_tables = true;
    let rt = &cx.opts.runtime_path;
    let guard = cx.required_count_guard;
    let dfa = cx.opts.dfa.as_deref().or_else(|| cx.opts.operation_dfa());
    let acceleration =
        dfa.and_then(|dfa| super::count::acceleration::CountAcceleration::analyze(&dfa.forward));
    let short_runs = dfa
        .filter(|_| acceleration.is_some() && crate::reduce::min_length(cx.reverse_count_root) > 0)
        .and_then(|dfa| {
            super::count::ascii_row::emit(
                &dfa.forward,
                quote!(count_f_tables()),
                cx.opts,
                &TokenStream::new(),
                quote!(COUNT_TERMINATOR),
            )
        });
    let projection = acceleration.as_ref().and_then(|_| {
        super::count::unicode_projection::UnicodeCountProjection::analyze(
            cx.reverse_count_root,
            cx.opts,
        )
    });
    let projection_helper = projection
        .as_ref()
        .map_or_else(TokenStream::new, |plan| plan.emit(cx.opts));
    let gate = dfa
        .zip(acceleration.as_ref())
        .zip(projection.as_ref())
        .and_then(|((dfa, plan), projection)| {
            plan.gate(&dfa.forward, &projection.non_ascii_representatives()?)
        });
    let gated_helper = gate.as_ref().map_or_else(TokenStream::new, |gate| {
        gate.emit(rt, &quote!(count_f_tables()))
    });
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    let projection_dispatch = if gate.is_some() {
        quote! {
            return count_gated_unicode(bytes);
        }
    } else {
        projection.map_or_else(TokenStream::new, |_| {
            quote! {
                if bytes.len() > #short_max {
                    if let ::core::option::Option::Some(projected) = project_unicode_count(bytes) {
                        return count_long_ascii(&projected);
                    }
                }
            }
        })
    };
    let (long_helper, long_dispatch) = acceleration.map_or_else(
        || (TokenStream::new(), TokenStream::new()),
        |plan| {
            let walk = plan.emit(rt, quote!(COUNT_TERMINATOR));
            let probe = plan.probe();
            let idle_probe = plan.idle_probe();
            let synchronized = dfa
                .filter(|_| crate::reduce::min_length(cx.reverse_count_root) > 0)
                .and_then(|dfa| {
                    plan.emit_synchronized_counter(
                        &dfa.forward,
                        rt,
                        quote!(count_f_tables()),
                        quote!(COUNT_TERMINATOR),
                    )
                });
            let synchronized_dispatch = synchronized.as_ref().map(|_| {
                quote! {
                    if bytes[0] != bytes[8]
                        && bytes[..16].iter().all(u8::is_ascii_alphabetic)
                        && !(#probe)
                    {
                        return count_synchronized_ascii(bytes);
                    }
                }
            });
            let short_runs_dispatch = short_runs.as_ref().map(|_| {
                quote! {
                    if bytes[0] != bytes[8]
                        && !bytes[..16].iter().all(|byte| {
                            byte.is_ascii_alphanumeric() || *byte == b'_'
                        })
                        && !(#probe || #idle_probe)
                    {
                        return count_short_runs(bytes);
                    }
                }
            });
            let has_start_literals = dfa.is_some_and(|dfa| {
                dfa.start_literals.is_some()
                    && super::dfa::walk_scans_start_literals(&dfa.forward)
            });
            let accelerated_min =
                Literal::u64_unsuffixed(if short_runs.is_some() && !has_start_literals {
                    64
                } else {
                    SHORT_BAND_MAX_LEN
                });
            let short_dispatch = (short_runs.is_some() && !has_start_literals).then(|| {
                quote! {
                    if bytes.len() < #short_max {
                        return count_short_runs(bytes);
                    }
                }
            });
            (
                quote! {
                    #synchronized
                    #[inline(never)]
                    fn count_long_ascii(bytes: &[u8]) -> usize {
                        let mut tables = count_f_tables();
                        tables.quit_non_ascii = false;
                        let mut count = 0usize;
                        let mut from = 0usize;
                        while bytes.len() - from >= MIN_LEN {
                            match #walk {
                                #rt::DfaOutcome::Found(end) => {
                                    debug_assert!(end > from);
                                    count += 1;
                                    from = end;
                                }
                                #rt::DfaOutcome::NoMatch => break,
                                #rt::DfaOutcome::Quit => unreachable!("ASCII Count table cannot quit"),
                            }
                        }
                        count
                    }
                },
                quote! {
                    if bytes.len() >= #accelerated_min {
                        #short_dispatch
                        #synchronized_dispatch
                        #short_runs_dispatch
                        return count_long_ascii(bytes);
                    }
                },
            )
        },
    );
    let unicode_fallback = gate
        .is_none()
        .then(|| quote!(return count_unicode_fallback::count(bytes);));
    quote! {
        #fallback
        #long_helper
        #short_runs
        #projection_helper
        #gated_helper
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < MIN_LEN { return 0; }
            #guard
            if !#rt::is_ascii(bytes) {
                #projection_dispatch
                #unicode_fallback
            }
            #long_dispatch
            let mut count = 0usize;
            let mut from = 0usize;
            while bytes.len() - from >= MIN_LEN {
                match count_f_find_end_ascii(bytes, from, COUNT_TERMINATOR) {
                    #rt::DfaOutcome::Found(end) => {
                        debug_assert!(end > from);
                        count += 1;
                        from = end;
                    }
                    #rt::DfaOutcome::NoMatch => break,
                    #rt::DfaOutcome::Quit => unreachable!("ASCII Count table cannot quit"),
                }
            }
            count
        }
    }
}

pub(super) fn guarded_dfa_count_plan(
    root: &Node,
    opts: &EmitContext,
    hybrid_quits: bool,
    can_project_unicode: bool,
    required: Option<u8>,
    cps_bound: CpsWorkBound,
) -> (CountPlanSpec, ComplexityBound, Option<CpsWorkBound>) {
    let max_bytes = bounded_match_bytes(root);
    let total_unicode_projection = hybrid_quits
        && can_project_unicode
        && !opts.bytes
        && !opts.right_to_left
        && crate::reduce::min_length(root) > 0
        && super::count::unicode_projection::UnicodeCountProjection::analyze(root, opts)
            .is_some_and(|projection| projection.non_ascii_representatives().is_some());
    if !hybrid_quits
        || total_unicode_projection
        || guarded_dfa_count_uses_table(max_bytes, hybrid_quits, required)
    {
        let spec = CountPlanSpec::dfa();
        let complexity =
            if !hybrid_quits && crate::reduce::min_length(root) == 0 && max_bytes.is_none() {
                ComplexityBound::PolynomialBytes { degree: 2 }
            } else {
                spec.complexity_bound(max_bytes)
            };
        return (spec, complexity, None);
    }
    let complexity = max_bytes
        .filter(|_| matches!(cps_bound, CpsWorkBound::Polynomial { .. }))
        .map_or_else(
            || cps_bound.complexity(),
            |max| ComplexityBound::LinearWithRestart {
                max_validation_bytes: Some(max),
                max_candidates: None,
            },
        );
    let spec = if hybrid_quits {
        CountPlanSpec::cps(false)
    } else {
        CountPlanSpec::dfa_validated()
    };
    (spec, complexity, Some(cps_bound))
}

pub(super) fn literal_class_line_count(
    cx: &RegexCountContext<'_>,
    fallback: &TokenStream,
) -> Option<TokenStream> {
    fn peel(mut node: &Node) -> &Node {
        while let Node::Capture { child, .. } = node {
            node = child;
        }
        node
    }

    let opts = cx.opts;
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return None;
    }
    let Node::Concatenate(parts) = peel(cx.reverse_count_root) else {
        return None;
    };
    let [prefix @ .., scalar, tail] = parts.as_slice() else {
        return None;
    };
    let Node::Set(class) = peel(scalar) else {
        return None;
    };
    let Node::SingleLoop {
        unit,
        min: 0,
        max: INFINITE,
        kind: LoopKind::Greedy | LoopKind::Atomic,
    } = peel(tail)
    else {
        return None;
    };
    let terminator = match unit {
        SingleUnit::Set(class) if class_is_universal(class) => None,
        SingleUnit::Notone(character)
            if opts.line_terminator.is_ascii()
                && *character as u32 == u32::from(opts.line_terminator) =>
        {
            Some(opts.line_terminator)
        }
        _ => return None,
    };
    let literals = literal_set_expansion(&Node::concat(prefix.to_vec()), 16, false)?;
    if literals.case_insensitive {
        return None;
    }
    let literals = &literals.sequence.original;
    if !(2..=4).contains(&literals.len())
        || literals.iter().any(|literal| {
            !(2..=32).contains(&literal.len())
                || !literal.is_ascii()
                || terminator.is_some_and(|byte| literal.as_bytes().contains(&byte))
        })
        || literals.iter().enumerate().any(|(index, left)| {
            literals[index + 1..]
                .iter()
                .any(|right| left.starts_with(right.as_str()) || right.starts_with(left.as_str()))
        })
    {
        return None;
    }
    let leads = literals
        .iter()
        .map(|literal| literal.as_bytes()[0])
        .collect::<BTreeSet<_>>();
    if leads.len() > 3 {
        return None;
    }
    let leads = leads
        .into_iter()
        .map(Literal::u8_unsuffixed)
        .collect::<Vec<_>>();
    let rt = &opts.runtime_path;
    let prefixes = literals
        .iter()
        .map(|literal| Literal::byte_string(literal.as_bytes()))
        .collect::<Vec<_>>();
    let lengths = literals
        .iter()
        .map(|literal| Literal::usize_unsuffixed(literal.len()))
        .collect::<Vec<_>>();
    let mut anchors = BTreeSet::new();
    let mut max_anchor_offset = 0usize;
    for literal in literals {
        let (offset, byte) = literal
            .as_bytes()
            .iter()
            .copied()
            .enumerate()
            .min_by_key(|&(offset, byte)| (byte_rank(byte), offset))?;
        anchors.insert(byte);
        max_anchor_offset = max_anchor_offset.max(offset);
    }
    if anchors.len() > 3 {
        return None;
    }
    let anchors = anchors.into_iter().map(Literal::u8_unsuffixed);
    let max_anchor_offset = Literal::usize_unsuffixed(max_anchor_offset);
    let indices = (0..literals.len())
        .map(Literal::usize_unsuffixed)
        .collect::<Vec<_>>();
    let size = Literal::usize_unsuffixed(literals.len());
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    let test = cx
        .emitter
        .unit_test(&SingleUnit::Set(class.clone()), &quote! { ch });
    let advance = terminator.map_or_else(
        || quote! { let _ = end; return count; },
        |terminator| {
            quote! {
                let ::core::option::Option::Some(line_end) =
                    #rt::find_byte_set(bytes, end, &[#terminator])
                else {
                    break;
                };
                from = line_end + 1;
            }
        },
    );
    Some(quote! {
        #[inline(always)]
        fn count_original_literal_class_lines(bytes: &[u8]) -> usize {
            #fallback
        }

        #[inline(never)]
        fn count_literal_class_lines(bytes: &[u8], mut from: usize) -> usize {
            // The runtime substring layer keeps vector probes on their shared call site.
            static FINDERS: #rt::OnceLock<[#rt::Substring; #size]> = #rt::OnceLock::new();
            let finders = FINDERS.get_or_init(|| [#(#rt::Substring::new(#prefixes)),*]);
            let mut next = [#(finders[#indices].find(bytes, from)),*];
            let mut count = 0usize;
            while let ::core::option::Option::Some((found, index)) =
                next.iter().enumerate().filter_map(|(index, &start)| {
                    start.map(|start| (start, index))
                }).min()
            {
                let end = found + [#(#lengths),*][index];
                let accepted_end = if end < bytes.len() {
                    let (ch, width) = #rt::decode_char(bytes, end);
                    (#test).then_some(end + width)
                } else {
                    ::core::option::Option::None
                };
                if let ::core::option::Option::Some(end) = accepted_end {
                    count += 1;
                    #advance
                } else {
                    from = found + 1;
                }
                #(
                    if next[#indices].is_some_and(|start| start < from) {
                        next[#indices] = finders[#indices].find(bytes, from);
                    }
                )*
            }
            count
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() <= #short_max
                || bytes.first().is_some_and(|&byte| matches!(byte, #(#leads)|*))
            {
                return count_original_literal_class_lines(bytes);
            }
            let ::core::option::Option::Some(anchor) =
                #rt::find_byte_set(bytes, 0, &[#(#anchors),*])
            else {
                return 0;
            };
            count_literal_class_lines(bytes, anchor.saturating_sub(#max_anchor_offset))
        }
    })
}

pub(super) fn greedy_surrounded_literal_set_count(
    root: &Node,
    opts: &EmitContext,
    fallback: &TokenStream,
) -> Option<TokenStream> {
    fn gap(node: &Node, terminal: bool) -> Option<&SingleUnit> {
        match node {
            Node::Capture { child, .. } => gap(child, terminal),
            Node::SingleLoop {
                unit,
                min: 0,
                max: INFINITE,
                kind,
            } if *kind == LoopKind::Greedy || (terminal && *kind == LoopKind::Atomic) => Some(unit),
            _ => None,
        }
    }
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return None;
    }
    let mut root = root;
    while let Node::Capture { child, .. } = root {
        root = child;
    }
    let Node::Concatenate(parts) = root else {
        return None;
    };
    let [first, middle @ .., last] = parts.as_slice() else {
        return None;
    };
    let terminator = match (gap(first, false)?, gap(last, true)?) {
        (SingleUnit::Set(left), SingleUnit::Set(right))
            if class_is_universal(left) && class_is_universal(right) =>
        {
            None
        }
        (SingleUnit::Notone(left), SingleUnit::Notone(right))
            if left == right
                && opts.line_terminator.is_ascii()
                && *left as u32 == u32::from(opts.line_terminator) =>
        {
            Some(opts.line_terminator)
        }
        _ => return None,
    };
    let literals = literal_set_expansion(&Node::concat(middle.to_vec()), 16, false)?;
    if literals.case_insensitive {
        return None;
    }
    let literals = &literals.sequence.original;
    if literals.len() < 4
        || literals.len() > 16
        || terminator
            .is_some_and(|byte| literals.iter().any(|text| text.as_bytes().contains(&byte)))
    {
        return None;
    }
    let literals = literals.iter().map(|text| Literal::string(text));
    let rt = &opts.runtime_path;
    let guard = required_ascii_bytes(root)
        .into_iter()
        .min_by_key(|&byte| byte_rank(byte))
        .map_or_else(TokenStream::new, |byte| {
            let byte = Literal::u8_suffixed(byte);
            quote! {
                if !#rt::contains_byte(bytes, 0, #byte) {
                    return 0;
                }
            }
        });
    let long_count = longest_mandatory_literal(root)
        .filter(|literal| literal.len() >= 2)
        .map_or_else(TokenStream::new, |_| {
            let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
            quote! {
                if bytes.len() > #short_max {
                    return { #fallback };
                }
            }
        });
    let body = terminator.map_or_else(
        || quote! { usize::from(finder.find(bytes, 0).is_some()) },
        |terminator| {
            quote! {
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some((_, end)) = finder.find(bytes, from) {
                    count += 1;
                    let ::core::option::Option::Some(line_end) =
                        #rt::find_byte_set(bytes, end, &[#terminator])
                    else {
                        break;
                    };
                    from = line_end + 1;
                }
                count
            }
        },
    );
    Some(quote! {
        static GREEDY_LINE_ALTERNATIVES: #rt::OnceLock<#rt::LiteralSet> =
            #rt::OnceLock::new();

        #[inline(never)]
        fn count_greedy_literal_alternative_lines(bytes: &[u8]) -> usize {
            let finder = GREEDY_LINE_ALTERNATIVES
                .get_or_init(|| #rt::LiteralSet::new(&[#(#literals),*], false));
            #body
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #long_count
            #guard
            count_greedy_literal_alternative_lines(bytes)
        }
    })
}

pub(super) fn optional_prefix_class_count(
    root: &Node,
    opts: &EmitContext,
    body: &TokenStream,
    guard: &TokenStream,
) -> Option<TokenStream> {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
    {
        return None;
    }
    let search_root = count_search_root(root);
    if ptr::eq(search_root, root) {
        return None;
    }
    let mut members = BTreeSet::new();
    for class in first_chars(search_root)? {
        members.extend(single_class_ascii_bytes(&Node::Set(class), 16)?);
    }
    if !(5..=16).contains(&members.len()) {
        return None;
    }
    let ranges = members
        .iter()
        .filter(|&&byte| byte == 0 || !members.contains(&(byte - 1)))
        .count();
    // Compact starter ranges already have cheap DFA transitions.
    if ranges < 3 {
        return None;
    }
    let mask = Literal::u128_suffixed(
        members
            .iter()
            .fold(0u128, |mask, byte| mask | (1u128 << byte)),
    );
    let members = members.into_iter().map(Literal::u8_unsuffixed);
    let rt = &opts.runtime_path;
    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
    Some(quote! {
        #[inline(never)]
        fn count_optional_prefix_candidates(bytes: &[u8]) -> usize {
            const COUNT_START_CLASS: #rt::ByteClass = #rt::ByteClass::new(#mask, 0);
            let ::core::option::Option::Some(first) = COUNT_START_CLASS.find(bytes, 0) else {
                return 0;
            };
            let bytes = &bytes[first..];
            #guard
            let mut count = 0usize;
            let mut from = 0usize;
            loop {
                match count_f_find_end(bytes, from, COUNT_TERMINATOR) {
                    #rt::DfaOutcome::Found(end) => {
                        debug_assert!(end > from);
                        count += 1;
                        let ::core::option::Option::Some(next) =
                            COUNT_START_CLASS.find(bytes, end)
                        else {
                            break;
                        };
                        from = next;
                    }
                    #rt::DfaOutcome::NoMatch => break,
                    #rt::DfaOutcome::Quit => unreachable!("nonquitting DFA returned Quit"),
                }
            }
            count
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #guard
            if bytes.len() > #short_max
                && !bytes.first().is_some_and(|&byte| matches!(byte, #(#members)|*))
            {
                return count_optional_prefix_candidates(bytes);
            }
            #body
        }
    })
}

pub(super) fn lower_guarded_dfa(
    required: Option<u8>,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    if !cx.opts.bytes
        && !cx.opts.right_to_left
        && let Some(plan) =
            greedy_any_literal_chain_count(cx.reverse_count_root, cx.opts.line_terminator)
    {
        return emit_greedy_any_literal_chain_count(plan, cx.opts);
    }
    let rt = &cx.opts.runtime_path;
    let utf8 = !cx.opts.bytes;
    let required_search_guard = cx.required_search_guard;
    let max_bytes = bounded_match_bytes(cx.reverse_count_root);
    let guard = required.map_or_else(TokenStream::new, |required| {
        let required = Literal::u8_suffixed(required);
        quote! {
            if !#rt::contains_byte(bytes, 0, #required) {
                return 0;
            }
        }
    });
    if !guarded_dfa_count_uses_table(max_bytes, cx.hybrid_quits, required)
        || finite_start_bytes(count_search_root(cx.reverse_count_root), cx.opts).is_some()
    {
        // The required count guard runs next and proves its bytes itself. On a
        // short haystack its own probe scan costs the same as this one, so
        // only a long haystack gains a second, different absence test.
        let long_guard = match required {
            Some(byte) if cx.required_count_present.contains(&byte) => {
                let byte = Literal::u8_suffixed(byte);
                quote! {
                    if bytes.len() >= 128 && !#rt::contains_byte(bytes, 0, #byte) {
                        return 0;
                    }
                }
            }
            _ => guard,
        };
        // A byte that the count guard scans for alone, wherever that guard
        // runs on every haystack, needs no second scan.
        let guard = match required {
            Some(byte) if cx.required_count_scanned.contains(&byte) => TokenStream::new(),
            _ => long_guard.clone(),
        };
        let required_count_guard = cx
            .count_start_gate
            .and(cx.gated_required_count_guard)
            .unwrap_or(cx.required_count_guard);
        if !cx.hybrid_quits && crate::reduce::min_length(cx.reverse_count_root) > 0 {
            cx.uses_dfa_count_tables = true;
            let search_limit = emit_search_limit(cx.reverse_count_root, cx.opts, quote!(return 0;));
            let prefix = (!cx.opts.right_to_left && !anchored_to_start(cx.reverse_count_root))
                .then(|| extract_lit(cx.reverse_count_root))
                .flatten()
                .filter(|(prefix, case_insensitive)| !case_insensitive && prefix.len() >= 2)
                .map(|(prefix, _)| {
                    let prefix: String = prefix.into_iter().collect();
                    let prefix = literal_needle(cx.opts.bytes, &prefix);
                    (Literal::byte_string(&prefix), prefix)
                });
            let ci_prefix = (prefix.is_none()
                && !cx.opts.right_to_left
                && !anchored_to_start(cx.reverse_count_root))
            .then(|| extract_lit(cx.reverse_count_root))
            .flatten()
            .filter(|(p, ci)| {
                *ci && (p.len() >= 3 || (p.len() == 2 && p.iter().all(char::is_ascii_alphabetic)))
                    && p.iter().all(|c| {
                        c.is_ascii()
                            && (cx.opts.bytes || !matches!(c.to_ascii_lowercase(), 'k' | 's'))
                    })
            })
            .map(|(p, _)| p.into_iter().collect::<String>());
            let start_search = cx.count_guard_after_start.filter(|&(start_byte, _)| {
                prefix.is_none()
                    && !cx.opts.right_to_left
                    && !anchored_to_start(cx.reverse_count_root)
                    && finite_start_bytes(count_search_root(cx.reverse_count_root), cx.opts)
                        .is_some_and(|set| set == [start_byte])
            });
            // The start search scans first, so a separate long-haystack test
            // for a byte the guards test anyway only repeats their scan.
            if prefix.is_none()
                && ci_prefix.is_none()
                && start_search.is_none()
                && search_limit.is_none()
                && cx.count_start_gate.is_none()
                && !cx.opts.right_to_left
                && !anchored_to_start(cx.reverse_count_root)
                && let Some(inner) = ReverseInnerCount::detect(cx.opts)
            {
                // The literal search finds no occurrence of a required first
                // byte at the same cost as a separate test for it.
                let guard = if required == Some(inner.first_byte()) {
                    TokenStream::new()
                } else {
                    guard
                };
                return inner.emit_count(cx.opts, &quote! { #guard #required_count_guard });
            }
            let prefix_absorbs_required = prefix.as_ref().is_some_and(|(_, prefix_bytes)| {
                required.is_some_and(|byte| prefix_bytes.contains(&byte))
            });
            let guarded_byte = if search_limit.is_none() && !prefix_absorbs_required {
                required
            } else {
                None
            };
            let guard = match (search_limit, start_search) {
                (Some(limit), _) => limit,
                (None, Some((start_byte, _)))
                    if required.is_some_and(|byte| {
                        byte == start_byte || cx.required_count_present.contains(&byte)
                    }) =>
                {
                    TokenStream::new()
                }
                // When the required byte lives inside the prefix, `prefix_required_guard`
                // below scans for it once and reuses its position directly.
                (None, _) if prefix_absorbs_required => TokenStream::new(),
                // The prefix count runs its required guard only on a long
                // haystack.
                (None, _) if prefix.is_some() => long_guard,
                (None, _) => guard,
            };
            let has_prefix = prefix.is_some();
            let exact_start_literals = cx
                .opts
                .dfa
                .as_deref()
                .or_else(|| cx.opts.operation_dfa())
                .and_then(|dfa| {
                    let start = dfa.start_literals.as_ref()?;
                    let unanchored_start = dfa.forward.starts[0] == dfa.forward.starts[1]
                        && dfa.forward.starts[1] == dfa.forward.starts[2]
                        && dfa.forward.starts[2] == dfa.forward.starts[3];
                    (unanchored_start
                        && !start.ci
                        && !start.group
                        && !start.delayed
                        && start.stops.is_empty()
                        && start.literals.len() >= 4
                        && start.literals.iter().all(|literal| literal.len() >= 3))
                    .then_some(start.literals.as_slice())
                });
            let (required_count_guard, count_start) = if let Some((prefix, prefix_bytes)) = prefix {
                let mut prefix_search_from = quote!(0);
                let mut first_candidate = quote!(::core::option::Option::Some(0usize));
                let prefix_required_guard = cx
                    .opts
                    .required_facts
                    .ascii_bytes
                    .iter()
                    .copied()
                    .min_by_key(|&byte| (byte_rank(byte), byte))
                    .filter(|&byte| Some(byte) != guarded_byte)
                    .map(|byte| {
                        let offset = prefix_bytes.iter().position(|&other| other == byte);
                        let byte = Literal::u8_suffixed(byte);
                        let Some(offset) = offset else {
                            return quote! {
                                if !#rt::contains_byte(bytes, 0, #byte) {
                                    return 0;
                                }
                            };
                        };
                        // Every prefix occurrence holds the byte at `offset`, so
                        // none starts before `required_at - offset`. If that
                        // first candidate fails `starts_with`, the next must
                        // have its `offset` byte at `>= required_at + 1`.
                        let offset = Literal::usize_unsuffixed(offset);
                        prefix_search_from = quote!((required_at + 1).saturating_sub(#offset));
                        first_candidate = quote!(required_at.checked_sub(#offset));
                        quote! {
                            let required_at = if bytes.get(#offset) == ::core::option::Option::Some(&#byte) {
                                #offset
                            } else {
                                let at = #rt::scan_to(bytes, 0, &[#byte]);
                                if at == bytes.len() {
                                    return 0;
                                }
                                at
                            };
                        }
                    });
                // No match starts before `count_start`, so the presence probes
                // need not read the bytes before it.
                let word_prefix = cx.opts.heuristics
                    && !cx.opts.bytes
                    && !cx.opts.right_to_left
                    && cx.opts.forced_backend.is_none()
                    && cx.opts.forced_operation.is_none()
                    && cx.count_start_gate.is_none()
                    && !anchored_to_line(cx.reverse_count_root)
                    && prefix_bytes.len() >= 8
                    && prefix_bytes.last() == Some(&b' ')
                    && prefix_bytes[..prefix_bytes.len() - 1]
                        .iter()
                        .all(u8::is_ascii_lowercase);
                let prefix_search = if word_prefix {
                    let (offset, &byte) = prefix_bytes
                        .iter()
                        .enumerate()
                        .filter(|(_, byte)| byte.is_ascii_alphabetic())
                        .min_by_key(|(offset, byte)| (byte_rank(**byte), *offset))
                        .expect("word prefix contains an alphabetic byte");
                    let offset = Literal::usize_unsuffixed(offset);
                    let byte = Literal::u8_suffixed(byte);
                    let last = Literal::usize_unsuffixed(prefix_bytes.len() - 1);
                    quote! {
                        #[inline(never)]
                        fn count_word_prefix_start(bytes: &[u8], from: usize)
                            -> ::core::option::Option<usize>
                        {
                            #[inline]
                            fn scalar_start(bytes: &[u8], from: usize)
                                -> ::core::option::Option<usize>
                            {
                                static COUNT_PREFIX: #rt::OnceLock<#rt::Substring> =
                                    #rt::OnceLock::new();
                                COUNT_PREFIX
                                    .get_or_init(|| #rt::Substring::new(#prefix))
                                    .find_with_probe(bytes, from)
                            }
                            if bytes.len() < 256
                                || !cfg!(all(target_arch = "x86_64", target_feature = "avx2"))
                            {
                                return scalar_start(bytes, from);
                            }
                            if #rt::find_byte_set(bytes, from.saturating_add(#last), &[b' '])
                                .is_none()
                            {
                                return ::core::option::Option::None;
                            }
                            static COUNT_WORD_PREFIX_PROBES: #rt::ProbeScanner =
                                #rt::ProbeScanner::new(&[(#offset, #byte), (#last, b' ')]);
                            let mut from = from;
                            let mut misses = 0;
                            loop {
                                let start = COUNT_WORD_PREFIX_PROBES.find(bytes, from)?;
                                if bytes[start..].starts_with(#prefix) {
                                    return ::core::option::Option::Some(start);
                                }
                                misses += 1;
                                from = start + 1;
                                if misses == 8 {
                                    return scalar_start(bytes, from);
                                }
                            }
                        }
                        let ::core::option::Option::Some(start) =
                            count_word_prefix_start(bytes, #prefix_search_from)
                        else {
                            return 0;
                        };
                        start
                    }
                } else {
                    quote! {
                        static COUNT_PREFIX: #rt::OnceLock<#rt::Substring> =
                            #rt::OnceLock::new();
                        let ::core::option::Option::Some(start) = COUNT_PREFIX
                            .get_or_init(|| #rt::Substring::new(#prefix))
                            .find_with_probe(bytes, #prefix_search_from)
                        else {
                            return 0;
                        };
                        start
                    }
                };
                let guarded_bytes = whole_ascii_class_match(cx.reverse_count_root)
                    .is_none()
                    .then(|| quote! { let bytes = &bytes[count_start..]; });
                let guard_min = if prefix_bytes.len() >= 12 {
                    128usize
                } else if required_count_guard
                    .to_string()
                    .contains("CONTEXT_LITERALS")
                {
                    32usize
                } else {
                    64usize
                };
                let guard_min = Literal::usize_unsuffixed(guard_min);
                (
                    quote! {
                        #prefix_required_guard
                        // The earliest possible occurrence is often the first,
                        // and a compare there is cheaper than starting the finder.
                        let count_start = match #first_candidate {
                            ::core::option::Option::Some(first)
                                if bytes[first..].starts_with(#prefix) =>
                            {
                                first
                            }
                            _ => {
                                #prefix_search
                            }
                        };
                        // The prefix is necessary, not sufficient. The DFA still
                        // validates it in the original haystack and assertion context.
                        if bytes.len() >= #guard_min {
                            #guarded_bytes
                            #required_count_guard
                        }
                    },
                    quote!(count_start),
                )
            } else if let Some((start_byte, after_start)) = start_search {
                let start = Literal::u8_suffixed(start_byte);
                let after_start = quote! {
                    {
                        let bytes = &bytes[count_start..];
                        #after_start
                    }
                };
                let after_start = if cx.opts.heuristics
                    && !cx.opts.bytes
                    && cx.opts.forced_backend.is_none()
                    && cx.opts.forced_operation.is_none()
                    && extract_lit(cx.reverse_count_root).is_some_and(|(prefix, folded)| {
                        folded
                            && prefix.len() >= 3
                            && prefix.iter().all(char::is_ascii)
                            && prefix[1..3].iter().all(char::is_ascii_alphabetic)
                            && prefix.first().is_some_and(|&character| {
                                character as u8 == start_byte && character.is_ascii_punctuation()
                            })
                    }) {
                    let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
                    quote! {
                        if bytes.len() > #short_max {
                            #after_start
                        }
                    }
                } else {
                    after_start
                };
                // No match starts before the first start byte, so the guards
                // need not read the bytes before it, and the loop need not
                // search for it again.
                (
                    quote! {
                        let ::core::option::Option::Some(count_start) =
                            #rt::find_byte_set(bytes, 0, &[#start])
                        else {
                            return 0;
                        };
                        #after_start
                    },
                    quote!(count_start),
                )
            } else if cx.count_start_gate.is_none()
                && let Some(literals) = exact_start_literals
            {
                let literals = literals.iter().map(|literal| Literal::string(literal));
                (
                    quote! {
                        if bytes.len() < MIN_LEN {
                            return 0;
                        }
                        static COUNT_START_LITERALS: #rt::OnceLock<#rt::Prefilter> =
                            #rt::OnceLock::new();
                        let ::core::option::Option::Some(count_start) = COUNT_START_LITERALS
                            .get_or_init(|| #rt::Prefilter::new(&[#(#literals),*], false))
                            .find(bytes, 0)
                        else {
                            return 0;
                        };
                    },
                    quote!(count_start),
                )
            } else if !required_count_guard.is_empty()
                && prefer_literal_over_horizontal_space(cx.reverse_count_root, cx.opts)
                && let Some((start, used_class_start)) =
                    bounded_required_pair_count_start(cx.reverse_count_root, cx.opts, required)
                        .map(|s| (s, false))
                        .or_else(|| {
                            bounded_required_class_count_start(
                                cx.reverse_count_root,
                                cx.opts,
                                required,
                            )
                            .map(|s| (s, true))
                        })
            {
                let after_guard = if used_class_start {
                    cx.count_guard_after_class_start
                        .unwrap_or(required_count_guard)
                } else {
                    required_count_guard
                };
                let guarded_bytes = whole_ascii_class_match(cx.reverse_count_root)
                    .is_none()
                    .then(|| quote! { let bytes = &bytes[count_start..]; });
                (
                    quote! {
                        if bytes.len() < MIN_LEN {
                            return 0;
                        }
                        if bytes.len() > 256 {
                            #required_count_guard
                        }
                        #start
                        if bytes.len() <= 256 {
                            #guarded_bytes
                            #after_guard
                        }
                    },
                    quote!(count_start),
                )
            } else if let Some((start, used_class_start)) =
                bounded_required_pair_count_start(cx.reverse_count_root, cx.opts, required)
                    .map(|s| (s, false))
                    .or_else(|| {
                        bounded_required_class_count_start(cx.reverse_count_root, cx.opts, required)
                            .map(|s| (s, true))
                    })
            {
                let after_guard = if used_class_start {
                    cx.count_guard_after_class_start
                        .unwrap_or(required_count_guard)
                } else {
                    required_count_guard
                };
                let guarded_bytes = whole_ascii_class_match(cx.reverse_count_root)
                    .is_none()
                    .then(|| quote! { let bytes = &bytes[count_start..]; });
                (
                    quote! {
                        #start
                        {
                            #guarded_bytes
                            #after_guard
                        }
                    },
                    quote!(count_start),
                )
            } else if cx.count_start_gate.is_none()
                && let Some(find) = short_literal_pair_count_start(cx.reverse_count_root, cx.opts)
            {
                (
                    quote! {
                        let count_start = if bytes.len() < 64 {
                            let ::core::option::Option::Some(start) = (#find) else {
                                return 0;
                            };
                            start
                        } else {
                            #required_count_guard
                            0usize
                        };
                    },
                    quote!(count_start),
                )
            } else {
                (
                    required_count_guard.clone(),
                    cx.prefix_count_start
                        .cloned()
                        .unwrap_or_else(|| quote!(0usize)),
                )
            };
            // A walk that scans its idle start state for start literals of two
            // or more bytes skips more than a first-byte search would. A
            // first-byte candidate would instead enter the walk at every byte
            // of a run such as `000`, where no literal starts.
            let walk_scans_literals = cx
                .opts
                .dfa
                .as_deref()
                .or_else(|| cx.opts.operation_dfa())
                .is_some_and(|dfa| {
                    dfa.start_literals.as_ref().is_some_and(|start| {
                        start.literals.iter().all(|literal| literal.len() >= 2)
                    }) && super::dfa::walk_scans_start_literals(&dfa.forward)
                });
            let repeated_start = (cx.opts.heuristics
                && cx.opts.semantic_profile.dialect == Dialect::Rust
                && !cx.opts.bytes
                && !cx.opts.right_to_left
                && cx.opts.forced_backend.is_none()
                && cx.opts.forced_operation.is_none())
            .then(|| leading_repeated_ascii_whitespace(cx.reverse_count_root))
            .flatten();
            let next_end = if let Some(byte) = repeated_start.filter(|_| !walk_scans_literals) {
                let pair = Literal::byte_string(&[byte, byte]);
                let byte = Literal::u8_suffixed(byte);
                quote! {
                    {
                        let candidate = if bytes.get(from) == ::core::option::Option::Some(&#byte)
                            && bytes.get(from + 1) == ::core::option::Option::Some(&#byte)
                        {
                            ::core::option::Option::Some(from)
                        } else {
                            static COUNT_START_PAIR: #rt::OnceLock<#rt::Substring> =
                                #rt::OnceLock::new();
                            COUNT_START_PAIR
                                .get_or_init(|| #rt::Substring::new(#pair))
                                .find(bytes, from)
                        };
                        match candidate {
                            ::core::option::Option::Some(from) =>
                                count_f_find_end(bytes, from, COUNT_TERMINATOR),
                            ::core::option::Option::None => #rt::DfaOutcome::NoMatch,
                        }
                    }
                }
            } else if let Some(ci_prefix_lit) = ci_prefix.as_deref()
                && !walk_scans_literals
            {
                let lit = Literal::string(ci_prefix_lit);
                quote! {{
                    static COUNT_CI_PREFIX: #rt::OnceLock<#rt::CiSubstring> =
                        #rt::OnceLock::new();
                    let finder = COUNT_CI_PREFIX.get_or_init(|| #rt::CiSubstring::new(#lit));
                    #rt::helpers::find_end_prefiltered(
                        &count_f_tables(),
                        bytes,
                        from,
                        COUNT_TERMINATOR,
                        |bytes, at| finder.find(bytes, at),
                    )
                }}
            } else if walk_scans_literals {
                quote!(count_f_find_end(bytes, from, COUNT_TERMINATOR))
            } else {
                emit_start_search(
                    count_search_root(cx.reverse_count_root),
                    cx.opts,
                    quote!(count_f_find_end(bytes, from, COUNT_TERMINATOR)),
                    quote!(#rt::DfaOutcome::NoMatch),
                )
            };
            let (gate_prep, gate) = cx.count_start_gate.map_or_else(
                || {
                    let prefix_jump = (!has_prefix
                        && start_search.is_none()
                        && !walk_scans_literals
                        && repeated_start.is_none())
                    .then(|| {
                        super::dfa::required_byte_prefix_jump_gate(cx.reverse_count_root, cx.opts)
                    })
                    .flatten()
                    .unwrap_or_default();
                    (TokenStream::new(), prefix_jump)
                },
                |start_gate| {
                    (
                        quote!(let next_start = #start_gate;),
                        quote! {
                            let ::core::option::Option::Some(start) = next_start(bytes, from)
                            else {
                                break;
                            };
                            from = start;
                        },
                    )
                },
            );
            let count_body = quote! {
                    #gate_prep
                    let mut count = 0usize;
                    let mut from = #count_start;
                    while bytes.len() - from >= MIN_LEN {
                        #gate
                        // Nonempty matches need only their preferred end; start
                        // recovery and capture replay cannot change the next search.
                        match #next_end {
                            #rt::DfaOutcome::Found(end) => {
                                debug_assert!(end > from);
                                count += 1;
                                from = end;
                            }
                            #rt::DfaOutcome::NoMatch => break,
                            #rt::DfaOutcome::Quit => {
                                unreachable!("nonquitting DFA returned Quit");
                            }
                        }
                    }
                    count
            };
            if cx.count_start_gate.is_none()
                && cx.prefix_count_start.is_none()
                && required_alternative_prefix_probe(cx.reverse_count_root, cx.opts).is_some()
                && required_character_classes(cx.reverse_count_root)
                    .iter()
                    .any(|class| class_run_ranges(class).is_none())
            {
                let whole_class = whole_alternative_class_count(cx.reverse_count_root, cx.opts);
                return quote! {
                    #[inline(never)]
                    fn count_after_prefix_presence(bytes: &[u8]) -> usize {
                        #count_body
                    }

                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        #guard
                        #whole_class
                        #required_count_guard
                        count_after_prefix_presence(bytes)
                    }
                };
            }
            let guarded_body = quote! {
                #guard
                #required_count_guard
                #count_body
            };
            if cx.count_start_gate.is_none()
                && cx.prefix_count_start.is_none()
                && let Some(count) = literal_class_line_count(cx, &guarded_body)
            {
                return count;
            }
            if let Some(count) =
                greedy_surrounded_literal_set_count(cx.reverse_count_root, cx.opts, &guarded_body)
            {
                return count;
            }
            if cx.count_start_gate.is_none()
                && cx.prefix_count_start.is_none()
                && let Some(count) = optional_prefix_class_count(
                    cx.reverse_count_root,
                    cx.opts,
                    &count_body,
                    &quote! { #guard #required_count_guard },
                )
            {
                return count;
            }
            return quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #guarded_body
                }
            };
        }
        if !cx.hybrid_quits && crate::reduce::min_length(cx.reverse_count_root) == 0 {
            cx.uses_dfa_count_tables = true;
            return quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #guard
                    #required_count_guard
                    #rt::count_match_ends(bytes, #utf8, |from| {
                        match count_f_find_end(bytes, from, COUNT_TERMINATOR) {
                            #rt::DfaOutcome::Found(end) => ::core::option::Option::Some(end),
                            #rt::DfaOutcome::NoMatch => ::core::option::Option::None,
                            #rt::DfaOutcome::Quit => unreachable!("nonquitting DFA returned Quit"),
                        }
                    })
                }
            };
        }
        // Count needs only spans, so it takes the table's span and replays
        // captures only where the table quits.
        cx.uses_dfa_count_tables = true;
        let span = cx.count_start_gate.map_or_else(
            || quote!(count_run_span_from),
            |_| {
                quote! {
                    |bytes: &[u8], from: usize| count_run_span_from(bytes, next_start(bytes, from)?)
                }
            },
        );
        let gate_prep = cx
            .count_start_gate
            .map(|start_gate| quote!(let next_start = #start_gate;));
        let required_count_guard = cx
            .spanned_required_count_guard
            .filter(|_| cx.count_start_gate.is_none())
            .unwrap_or(required_count_guard);
        if !cx.opts.right_to_left && crate::reduce::min_length(cx.reverse_count_root) > 0 {
            if !cx.opts.bytes
                && cx.prefix_count_start.is_none()
                && cx.count_start_gate.is_none()
                && let Some(projection) =
                    super::count::unicode_projection::UnicodeCountProjection::analyze(
                        cx.reverse_count_root,
                        cx.opts,
                    )
            {
                let total = projection.non_ascii_representatives().is_some();
                let projection_helper = projection.emit(cx.opts);
                let dfa = cx.opts.dfa.as_deref().or_else(|| cx.opts.operation_dfa());
                let gate = dfa.and_then(|dfa| {
                    let plan =
                        super::count::acceleration::CountAcceleration::analyze(&dfa.forward)?;
                    let reps = projection.non_ascii_representatives()?;
                    plan.gate(&dfa.forward, &reps)
                });
                let gated_helper = gate.as_ref().map_or_else(TokenStream::new, |gate| {
                    gate.emit(rt, &quote!(count_f_tables()))
                });
                let ascii_counter = quote! {
                    #[inline(never)]
                    fn count_long_ascii(bytes: &[u8]) -> usize {
                        let mut count = 0usize;
                        let mut from = 0usize;
                        while bytes.len() - from >= MIN_LEN {
                            match count_f_find_end_ascii(bytes, from, COUNT_TERMINATOR) {
                                #rt::DfaOutcome::Found(end) => {
                                    debug_assert!(end > from);
                                    count += 1;
                                    from = end;
                                }
                                #rt::DfaOutcome::NoMatch => break,
                                #rt::DfaOutcome::Quit => unreachable!("ASCII Count table cannot quit"),
                            }
                        }
                        count
                    }
                };
                if gate.is_some() {
                    return quote! {
                        #ascii_counter
                        #projection_helper
                        mod count_unicode_fallback {
                            #[inline(never)]
                            pub(super) fn count(bytes: &[u8]) -> usize {
                                let projected = super::project_unicode_count(bytes)
                                    .expect("total ASCII projection");
                                super::count_long_ascii(&projected)
                            }
                        }
                        #gated_helper
                        #[inline]
                        pub fn count(bytes: &[u8]) -> usize {
                            #guard
                            #required_count_guard
                            if !#rt::is_ascii(bytes) {
                                return count_gated_unicode(bytes);
                            }
                            count_long_ascii(bytes)
                        }
                    };
                }
                if total {
                    return quote! {
                        #ascii_counter
                        #projection_helper
                        #[inline]
                        pub fn count(bytes: &[u8]) -> usize {
                            #guard
                            #required_count_guard
                            if !#rt::is_ascii(bytes) {
                                let projected = project_unicode_count(bytes)
                                    .expect("total ASCII projection");
                                return count_long_ascii(&projected);
                            }
                            count_long_ascii(bytes)
                        }
                    };
                }
                return quote! {
                    #ascii_counter
                    #projection_helper
                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        #guard
                        #required_count_guard
                        if #rt::is_ascii(bytes) {
                            return count_long_ascii(bytes);
                        }
                        if let ::core::option::Option::Some(projected) =
                            project_unicode_count(bytes)
                        {
                            return count_long_ascii(&projected);
                        }
                        let mut count = 0usize;
                        let mut from = 0usize;
                        while bytes.len() - from >= MIN_LEN {
                            let ::core::option::Option::Some((_, end)) =
                                count_run_span_from(bytes, from)
                            else {
                                break;
                            };
                            debug_assert!(end > from);
                            count += 1;
                            from = end;
                        }
                        count
                    }
                };
            }
            let count_start = cx
                .prefix_count_start
                .cloned()
                .unwrap_or_else(|| quote!(0usize));
            let gate = cx.count_start_gate.map(|_| {
                quote! {
                    let ::core::option::Option::Some(start) = next_start(bytes, from) else {
                        break;
                    };
                    from = start;
                }
            });
            return quote! {
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #guard
                    #required_count_guard
                    #gate_prep
                    let ascii = #rt::is_ascii(bytes);
                    let mut count = 0usize;
                    let mut from = #count_start;
                    while bytes.len() - from >= MIN_LEN {
                        #gate
                        let outcome = if ascii {
                            count_f_find_end_ascii(bytes, from, COUNT_TERMINATOR)
                        } else {
                            #rt::DfaOutcome::Quit
                        };
                        let end = match outcome {
                            #rt::DfaOutcome::Found(end) => end,
                            #rt::DfaOutcome::NoMatch => break,
                            #rt::DfaOutcome::Quit => {
                                let ::core::option::Option::Some((_, end)) =
                                    count_run_span_from(bytes, from)
                                else {
                                    break;
                                };
                                end
                            }
                        };
                        debug_assert!(end > from);
                        count += 1;
                        from = end;
                    }
                    count
                }
            };
        }
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #guard
                #required_count_guard
                #gate_prep
                #rt::count_spans(bytes, #utf8, MIN_LEN, #span)
            }
        };
    }
    cx.uses_dfa_count_tables = true;
    if crate::reduce::min_length(cx.reverse_count_root) > 0 {
        let required = required.expect("the mandatory byte was checked");
        // The first `find_byte_set` already proves the byte absent, so a
        // presence test for the same byte would only repeat its scan.
        let required_search_guard = if cx.required_search_byte == Some(required) {
            &TokenStream::new()
        } else {
            required_search_guard
        };
        let required_context = (cx.opts.heuristics
            && !cx.opts.bytes
            && !cx.opts.right_to_left
            && cx.opts.forced_backend.is_none()
            && cx.opts.forced_operation.is_none()
            && fixed_byte_width(cx.reverse_count_root, false).is_some_and(|width| width >= 8))
        .then(|| {
            let edges: [FirstSet; 2] =
                contextual_literal_edges(cx.reverse_count_root, &[required])?.into();
            for edge in edges {
                let FirstSet::Required(Some(class)) = edge else {
                    return None;
                };
                let mask = ascii_class_mask(&class)?;
                if mask == 0 || mask.count_ones() > 64 || mask & (1 << required) != 0 {
                    return None;
                }
            }
            let byte = Literal::u8_suffixed(required);
            emit_short_required_context(
                cx.reverse_count_root,
                cx.opts,
                &[required],
                &quote! {
                    if context_from == from {
                        ::core::option::Option::Some(required_at)
                    } else {
                        #rt::find_byte_set(bytes, context_from, &[#byte])
                    }
                },
            )
        })
        .flatten();
        let required = Literal::u8_suffixed(required);
        let (context_fn, required_scan) = required_context.map_or_else(
            || {
                (
                    TokenStream::new(),
                    quote! { #rt::find_byte_set(bytes, from, &[#required])? },
                )
            },
            |context| {
                (
                    quote! {
                        fn count_required_context<const FIRST: bool>(
                            bytes: &[u8], from: usize, required_at: usize,
                        ) -> ::core::option::Option<usize> {
                            #context
                            ::core::option::Option::Some(required_at)
                        }
                    },
                    quote! {
                        {
                            let required_at = #rt::find_byte_set(bytes, from, &[#required])?;
                            if from == 0 {
                                count_required_context::<true>(bytes, from, required_at)?
                            } else {
                                required_at
                            }
                        }
                    },
                )
            },
        );
        let max_bytes = Literal::usize_unsuffixed(
            max_bytes.expect("the finite match width was checked") as usize,
        );
        let window = if cx.opts.bytes {
            quote! {
                let scan_from = required_at.saturating_sub(#max_bytes).max(from);
            }
        } else {
            quote! {
                let mut scan_from = required_at.saturating_sub(#max_bytes).max(from);
                while scan_from < bytes.len() && bytes[scan_from] & 0xC0 == 0x80 {
                    scan_from += 1;
                }
            }
        };
        return quote! {
            #context_fn
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                if bytes.len() < MIN_LEN {
                    return 0;
                }
                let next_end = |bytes: &[u8], from: usize| {
                    #required_search_guard
                    let required_at = #required_scan;
                    #window
                    match count_f_find_end(bytes, scan_from, COUNT_TERMINATOR) {
                        #rt::DfaOutcome::Found(end) => ::core::option::Option::Some(end),
                        #rt::DfaOutcome::NoMatch => ::core::option::Option::None,
                        #rt::DfaOutcome::Quit => {
                            count_run_span_from(bytes, from).map(|(_, end)| end)
                        }
                    }
                };
                let mut count = 0usize;
                let mut from = 0usize;
                while let ::core::option::Option::Some(end) = next_end(bytes, from) {
                    debug_assert!(end > from);
                    count += 1;
                    from = end;
                }
                count
            }
        };
    }
    let gate_prep = cx
        .count_start_gate
        .map(|start_gate| quote!(let next_start = #start_gate;));
    let gated_from = cx
        .count_start_gate
        .map(|_| quote!(let from = next_start(bytes, from)?;));
    // The search guard's first call repeats a whole-haystack test for the
    // same byte.
    let guard = if required.is_some() && required == cx.required_search_byte {
        TokenStream::new()
    } else {
        guard
    };
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #guard
            #gate_prep
            #rt::count_spans(bytes, #utf8, MIN_LEN, |bytes, from| {
                #required_search_guard
                #gated_from
                count_run_span_from(bytes, from)
            })
        }
    }
}

pub(super) fn guarded_deterministic_count_plan(
    root: &Node,
    opts: &EmitContext,
    cps_bound: CpsWorkBound,
) -> (CountPlanSpec, ComplexityBound, Option<CpsWorkBound>) {
    if !opts.bytes
        && !opts.right_to_left
        && greedy_any_literal_chain_count(root, opts.line_terminator).is_some()
    {
        return (
            CountPlanSpec::linear_literal_validated(CountKernel::Deterministic, false),
            ComplexityBound::LinearBytes,
            None,
        );
    }
    // Each run_from owns a fresh search. Count can restart it O(n) times,
    // including after a short match whose search inspected a much longer tail.
    let iteration_bound = match cps_bound {
        CpsWorkBound::Polynomial { degree } => CpsWorkBound::Polynomial {
            degree: degree.saturating_add(u32::from(!anchored_to_start(root))),
        },
        CpsWorkBound::Unbounded => CpsWorkBound::Unbounded,
    };
    if let Some(dfa) = opts.dfa.as_deref().or_else(|| opts.operation_dfa())
        && (crate::reduce::min_length(root) > 0 || !dfa.quit_non_ascii)
    {
        return if dfa.quit_non_ascii {
            (
                CountPlanSpec::dfa_validated(),
                iteration_bound.complexity(),
                Some(iteration_bound),
            )
        } else {
            (
                CountPlanSpec::dfa(),
                ComplexityBound::PolynomialBytes { degree: 2 },
                None,
            )
        };
    }
    (
        CountPlanSpec::span(),
        iteration_bound.complexity(),
        Some(iteration_bound),
    )
}

pub(super) fn lower_guarded_deterministic(cx: &mut RegexCountContext<'_>) -> TokenStream {
    if !cx.opts.bytes
        && !cx.opts.right_to_left
        && let Some(plan) =
            greedy_any_literal_chain_count(cx.reverse_count_root, cx.opts.line_terminator)
    {
        return emit_greedy_any_literal_chain_count(plan, cx.opts);
    }
    let rt = &cx.opts.runtime_path;
    let utf8 = !cx.opts.bytes;
    let required_count_guard = cx.required_count_guard;
    if cx.has_count_dfa && crate::reduce::min_length(cx.reverse_count_root) > 0 {
        cx.uses_dfa_count_tables = true;
        let prefix = match cx.opts.required_facts.forward.stream() {
            CandidateStream::Forward(start @ StartOpt::Literal(literal)) if !literal.is_empty() => {
                Some(start)
            }
            CandidateStream::Forward(
                start @ StartOpt::Literals {
                    literals,
                    ci: false,
                },
            ) if !literals.is_empty()
                && literals.iter().all(|literal| {
                    !literal.is_empty() && (!cx.opts.bytes || literal.is_ascii())
                }) =>
            {
                Some(start)
            }
            CandidateStream::Forward(start @ StartOpt::Literals { literals, ci: true })
                if literals.len() == 1 && literals[0].len() >= 3 && literals[0].is_ascii() =>
            {
                Some(start)
            }
            _ => None,
        };
        let required_count_guard = if matches!(
            prefix,
            Some(StartOpt::Literal(_) | StartOpt::Literals { ci: false, .. })
        ) {
            cx.span_required_count_guard.unwrap_or(required_count_guard)
        } else {
            required_count_guard
        };
        let dfa = cx.opts.dfa.as_deref().or_else(|| cx.opts.operation_dfa());
        let walk_prefilters = prefix.is_some()
            && dfa.is_some_and(|dfa| {
                dfa.start_literals.is_some() && super::dfa::walk_scans_start_literals(&dfa.forward)
            });
        let next_end = if walk_prefilters {
            // The table's own walk already scans its idle start state for the
            // start literals, between candidates at full speed, and stops
            // scanning once candidates come too close together to pay.
            quote! {
                |bytes: &[u8], from: usize| count_f_find_end(bytes, from, COUNT_TERMINATOR)
            }
        } else if let Some(start) = prefix {
            let mut emitter = Emitter::new(rt.clone(), Dir::Forward, 0);
            emitter.bytes = cx.opts.bytes;
            let NextStart {
                defs, prep, body, ..
            } = super::next_start::build_next_start_selected(
                &emitter,
                cx.reverse_count_root,
                rt,
                start.clone(),
                cx.opts.required_facts.forward.fact(),
            );
            quote! {
                {
                    #defs
                    #prep
                    move |bytes: &[u8], from: usize| {
                        #rt::helpers::find_end_prefiltered(
                            &count_f_tables(), bytes, from, COUNT_TERMINATOR,
                            |bytes, start| { #body },
                        )
                    }
                }
            }
        } else {
            quote! {
                |bytes: &[u8], from: usize| {
                    #rt::helpers::find_end(
                        &count_f_tables(), bytes, from, COUNT_TERMINATOR,
                    )
                }
            }
        };
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #required_count_guard
                if bytes.len() < MIN_LEN {
                    return 0;
                }
                let next_end = #next_end;
                let mut count = 0usize;
                let mut from = 0usize;
                while from < bytes.len() {
                    // Nonempty counting needs only the forward match end, not
                    // a reverse search or capture reconstruction.
                    let end = match next_end(bytes, from) {
                        #rt::DfaOutcome::Found(end) => end,
                        #rt::DfaOutcome::NoMatch => break,
                        #rt::DfaOutcome::Quit => {
                            let ::core::option::Option::Some((_, end, _)) =
                                run_from(bytes, from)
                            else {
                                break;
                            };
                            end
                        }
                    };
                    debug_assert!(end > from);
                    count += 1;
                    from = end;
                }
                count
            }
        };
    }
    cx.uses_guarded_generic_count = true;
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #required_count_guard
            #rt::count_matches::<NCAPS, _>(
                bytes,
                #utf8,
                MIN_LEN,
                run_from,
                true,
            )
        }
    }
}

pub(super) fn fixed_ascii_digit_end_count(root: &Node, opts: &EmitContext) -> TokenStream {
    if opts.bytes || opts.right_to_left || !opts.heuristics {
        return TokenStream::new();
    }
    let Node::Concatenate(parts) = peel_capture(root) else {
        return TokenStream::new();
    };
    let [
        Node::Boundary(BoundaryKind::Boundary),
        run,
        Node::Boundary(BoundaryKind::Boundary),
        Node::Anchor(AnchorKind::End),
    ] = parts.as_slice()
    else {
        return TokenStream::new();
    };
    let Node::SingleLoop {
        unit: SingleUnit::Set(class),
        min,
        max,
        ..
    } = peel_capture(run)
    else {
        return TokenStream::new();
    };
    if *min == 0
        || min != max
        || *max > 16
        || class.negated
        || class.has_ops()
        || !matches!(
            class.items.as_slice(),
            [ClassItem::Builtin(Builtin::Digit | Builtin::AsciiDigit)]
        )
    {
        return TokenStream::new();
    }
    let width = Literal::usize_unsuffixed(*min as usize);
    let boundary = boundary_test(
        BoundaryKind::Boundary,
        &quote!(bytes),
        &quote!(start),
        &opts.runtime_path,
    );
    quote! {
        #[inline(never)]
        fn count_ascii_digit_end(bytes: &[u8], start: usize) -> usize {
            usize::from(#boundary)
        }
        if bytes.len() < #width { return 0; }
        if bytes.last().is_some_and(u8::is_ascii_digit) {
            let start = bytes.len() - #width;
            if bytes[start..].iter().all(u8::is_ascii_digit) {
                return count_ascii_digit_end(bytes, start);
            }
        }
    }
}

fn is_plain_end_anchor(node: &Node) -> bool {
    match node {
        Node::Anchor(AnchorKind::End) => true,
        Node::Capture { child, .. } | Node::Atomic(child) => is_plain_end_anchor(child),
        Node::Concatenate(children) => {
            children.iter().any(is_plain_end_anchor)
                && children
                    .iter()
                    .all(|child| matches!(child, Node::Empty) || is_plain_end_anchor(child))
        }
        _ => false,
    }
}

fn is_tail_slice_invariant(node: &Node) -> bool {
    match node {
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Multi(_)
        | Node::Set(_) => true,
        Node::Anchor(AnchorKind::End) => true,
        Node::Anchor(_)
        | Node::Boundary(_)
        | Node::Lookaround { .. }
        | Node::Backreference { .. }
        | Node::SubroutineCall { .. }
        | Node::MatchStartReset
        | Node::BackreferenceConditional { .. }
        | Node::ExpressionConditional { .. } => false,
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Loop { child, .. } => {
            is_tail_slice_invariant(child)
        }
        Node::SingleLoop { .. } => true,
        Node::Concatenate(children) | Node::Alternate(children) => {
            children.iter().all(is_tail_slice_invariant)
        }
    }
}

fn first_required_ascii_mask(node: &Node) -> Option<u128> {
    match node {
        Node::Capture { child, .. } | Node::Atomic(child) => first_required_ascii_mask(child),
        Node::One(ch) if ch.is_ascii() => Some(1u128 << (*ch as u8)),
        Node::Multi(text) => {
            let ch = text.chars().next()?;
            ch.is_ascii().then_some(1u128 << (ch as u8))
        }
        Node::Set(class) => ascii_class_mask(class).filter(|&mask| mask != 0),
        Node::SingleLoop { unit, min, .. } if *min >= 1 => match unit {
            SingleUnit::One(ch) if ch.is_ascii() => Some(1u128 << (*ch as u8)),
            SingleUnit::Set(class) => ascii_class_mask(class).filter(|&mask| mask != 0),
            _ => None,
        },
        Node::Concatenate(children) => children
            .iter()
            .find(|child| !matches!(child, Node::Empty))
            .and_then(first_required_ascii_mask),
        Node::Alternate(branches) if !branches.is_empty() => branches
            .iter()
            .try_fold(0u128, |acc, branch| {
                Some(acc | first_required_ascii_mask(branch)?)
            })
            .filter(|&mask| mask != 0),
        _ => None,
    }
}

fn trailing_end_or_ascii_delim_mask(node: &Node) -> Option<u128> {
    match node {
        Node::Capture { child, .. } | Node::Atomic(child) => {
            trailing_end_or_ascii_delim_mask(child)
        }
        Node::Concatenate(children) => children
            .iter()
            .rev()
            .find(|child| !matches!(child, Node::Empty))
            .and_then(trailing_end_or_ascii_delim_mask),
        Node::Alternate(branches) => {
            let mut saw_end = false;
            let mut delim_mask = 0u128;
            for branch in branches {
                if is_plain_end_anchor(branch) {
                    saw_end = true;
                } else {
                    delim_mask |= first_required_ascii_mask(branch)?;
                }
            }
            (saw_end && delim_mask != 0 && delim_mask.count_ones() <= 16).then_some(delim_mask)
        }
        _ => None,
    }
}

fn emit_bounded_end_or_delimiter_tail_slice(
    root: &Node,
    opts: &EmitContext,
    next_start_call: &TokenStream,
) -> TokenStream {
    if !opts.heuristics
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || !is_tail_slice_invariant(root)
    {
        return TokenStream::new();
    }
    let Some(delim_mask) = trailing_end_or_ascii_delim_mask(root) else {
        return TokenStream::new();
    };
    let Some(max_utf8) = crate::emit::analysis::maximum_match_bytes(root, false) else {
        return TokenStream::new();
    };
    let Some(max_ascii) = crate::emit::analysis::maximum_match_bytes(root, true) else {
        return TokenStream::new();
    };
    if max_utf8 == 0 || max_utf8 > 4096 || max_ascii == 0 || max_ascii > max_utf8 {
        return TokenStream::new();
    }
    let rt = &opts.runtime_path;
    let threshold = Literal::usize_unsuffixed(max_utf8.saturating_mul(2).max(512));
    let max_utf8 = Literal::usize_unsuffixed(max_utf8);
    let max_ascii = Literal::usize_unsuffixed(max_ascii);
    let delim_mask = Literal::u128_suffixed(delim_mask);
    quote! {
        let bytes = if bytes.len() > #threshold {
            if (#next_start_call)(bytes, 0).is_none() {
                return 0;
            }
            const END_OR_DELIM: #rt::ByteClass = #rt::ByteClass::new(#delim_mask, 0);
            if END_OR_DELIM.find(bytes, 0).is_none() {
                let tail_start = bytes.len() - #max_utf8;
                let start = if #rt::is_ascii(&bytes[tail_start..]) {
                    bytes.len().saturating_sub(#max_ascii)
                } else {
                    let mut s = tail_start;
                    while s > 0 && bytes[s] & 0xC0 == 0x80 {
                        s -= 1;
                    }
                    s
                };
                &bytes[start..]
            } else {
                bytes
            }
        } else {
            bytes
        };
    }
}

fn has_disjoint_trailing_class_loop(root: &Node) -> bool {
    fn trailing_single_char(node: &Node) -> Option<char> {
        match node {
            Node::One(ch) => Some(*ch),
            Node::Multi(text) => text.chars().last(),
            Node::Capture { child, .. } | Node::Atomic(child) => trailing_single_char(child),
            Node::Concatenate(parts) => parts
                .iter()
                .rev()
                .find(|part| !matches!(part, Node::Empty))
                .and_then(trailing_single_char),
            _ => None,
        }
    }
    fn unwrap_group(mut node: &Node) -> &Node {
        while let Node::Capture { child, .. } | Node::Atomic(child) = node {
            node = child;
        }
        node
    }
    let Node::Concatenate(children) = unwrap_group(root) else {
        return false;
    };
    let mut end = children.len();
    let mut saw_end = false;
    while end > 0 {
        match unwrap_group(&children[end - 1]) {
            Node::Empty => end -= 1,
            Node::Anchor(AnchorKind::End) => {
                saw_end = true;
                end -= 1;
            }
            _ => break,
        }
    }
    if !saw_end || end < 2 {
        return false;
    }
    let Node::SingleLoop {
        unit,
        min,
        max: INFINITE,
        ..
    } = unwrap_group(&children[end - 1])
    else {
        return false;
    };
    if *min == 0 {
        return false;
    }
    let Some(sep) = trailing_single_char(&children[end - 2]) else {
        return false;
    };
    match unit {
        SingleUnit::Notone(excluded) => sep == *excluded,
        SingleUnit::Set(class) => !class.contains(sep),
        _ => false,
    }
}

fn emit_nonempty_dfa_count_dispatch(
    cx: &RegexCountContext<'_>,
    eager_unconditional: bool,
    extra_full_guard: Option<&TokenStream>,
) -> (TokenStream, TokenStream) {
    let rt = &cx.opts.runtime_path;
    let ascii_dfa = cx.opts.programs.ascii_dfa();
    let ascii_lazy = ascii_dfa
        .is_none()
        .then(|| cx.opts.programs.ascii_lazy_forward())
        .flatten();
    let utf8_lazy = cx.opts.programs.lazy_forward();
    if ascii_dfa.is_none() && ascii_lazy.is_none() && utf8_lazy.is_none() {
        return (TokenStream::new(), TokenStream::new());
    }
    let mut defs = TokenStream::new();
    let mut eager_dispatch = TokenStream::new();
    let mut lazy_ascii_branch = TokenStream::new();
    if let Some(dfa) = ascii_dfa {
        let terminator = Literal::u8_unsuffixed(dfa.terminator);
        let tables = crate::emit::dfa::emit_table(
            &dfa.forward,
            "CPS_ASCII_COUNT_F",
            false,
            dfa.start_literals.as_ref(),
            rt,
            &quote! {},
        );
        let acceleration = dfa
            .start_literals
            .is_none()
            .then(|| crate::emit::count::acceleration::CountAcceleration::analyze(&dfa.forward))
            .flatten();
        let short_runs = acceleration.as_ref().and_then(|_| {
            crate::emit::count::ascii_row::emit(
                &dfa.forward,
                quote!(cps_ascii_count_f_tables()),
                cx.opts,
                &TokenStream::new(),
                quote!(#terminator),
            )
        });
        let short_runs_dispatch = short_runs.as_ref().map(|_| {
            quote! {
                return count_short_runs(bytes);
            }
        });
        let (long_helper, long_dispatch) = acceleration.map_or_else(
            || (TokenStream::new(), TokenStream::new()),
            |plan| {
                let walk = plan.emit(rt, quote!(#terminator));
                let probe = plan.probe();
                let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
                (
                    quote! {
                        #[inline(never)]
                        fn count_cps_long_ascii(bytes: &[u8]) -> usize {
                            let tables = cps_ascii_count_f_tables();
                            let mut count = 0usize;
                            let mut from = 0usize;
                            while bytes.len() - from >= MIN_LEN {
                                match { #walk } {
                                    #rt::DfaOutcome::Found(end) => {
                                        debug_assert!(end > from);
                                        count += 1;
                                        from = end;
                                    }
                                    #rt::DfaOutcome::NoMatch => break,
                                    #rt::DfaOutcome::Quit => {
                                        unreachable!("ASCII Count table cannot quit")
                                    }
                                }
                            }
                            count
                        }
                    },
                    quote! {
                        if bytes.len() > #short_max && #probe {
                            return count_cps_long_ascii(bytes);
                        }
                    },
                )
            },
        );
        defs.extend(quote! {
            #tables
            #long_helper
            #short_runs
            #[inline(never)]
            fn count_cps_ascii_dfa(bytes: &[u8]) -> usize {
                #long_dispatch
                #short_runs_dispatch
                let mut count = 0usize;
                let mut from = 0usize;
                while bytes.len() - from >= MIN_LEN {
                    match cps_ascii_count_f_find_end_ascii(bytes, from, #terminator) {
                        #rt::DfaOutcome::Found(end) => {
                            debug_assert!(end > from);
                            count += 1;
                            from = end;
                        }
                        #rt::DfaOutcome::NoMatch => break,
                        #rt::DfaOutcome::Quit => unreachable!("ASCII Count table cannot quit"),
                    }
                }
                count
            }
        });
        let branch = quote! {
            if #rt::is_ascii(bytes) {
                return count_cps_ascii_dfa(bytes);
            }
        };
        if eager_unconditional {
            eager_dispatch = branch;
        } else {
            lazy_ascii_branch = branch;
        }
    } else if let Some(lazy) = ascii_lazy {
        let terminator = Literal::u8_unsuffixed(cx.opts.line_terminator);
        let forward =
            crate::emit::lazydfa::emit_lazy_native_program(&lazy.program, &lazy.classes, rt);
        defs.extend(quote! {
            mod cps_ascii_lazy_count_f {
                #forward
            }
        });
        lazy_ascii_branch = quote! {
            if #rt::is_ascii(bytes) {
                return #rt::helpers::native_lazy_count_nonempty(
                    &cps_ascii_lazy_count_f::dir(),
                    bytes,
                    MIN_LEN,
                    #terminator,
                );
            }
        };
    }
    let utf8_branch = utf8_lazy.map(|lazy| {
        let terminator = Literal::u8_unsuffixed(cx.opts.line_terminator);
        let forward =
            crate::emit::lazydfa::emit_lazy_native_program(&lazy.program, &lazy.classes, rt);
        defs.extend(quote! {
            mod cps_utf8_lazy_count_f {
                #forward
            }
        });
        quote! {
            return #rt::helpers::native_lazy_count_nonempty(
                &cps_utf8_lazy_count_f::dir(),
                bytes,
                MIN_LEN,
                #terminator,
            );
        }
    });
    let lazy_block = if !lazy_ascii_branch.is_empty() || utf8_branch.is_some() {
        quote! {
            if bytes.len() >= 128 {
                #extra_full_guard
                #lazy_ascii_branch
                #utf8_branch
            }
        }
    } else {
        TokenStream::new()
    };
    (
        defs,
        quote! {
            #eager_dispatch
            #lazy_block
        },
    )
}

pub(super) fn lower_dfa_fallback(cx: &RegexCountContext<'_>) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let utf8 = !cx.opts.bytes;
    let required_count_guard = cx.required_count_guard;
    let (dfa_defs, dfa_dispatch) = emit_nonempty_dfa_count_dispatch(cx, true, None);
    quote! {
        #dfa_defs
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < MIN_LEN {
                return 0;
            }
            #required_count_guard
            #dfa_dispatch
            #rt::count_spans(bytes, #utf8, MIN_LEN, |bytes, from| {
                run_from(bytes, from).map(|(start, end, _)| (start, end))
            })
        }
    }
}

pub(super) fn lower_custom_cps(cx: &RegexCountContext<'_>) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let ascii_digit_end = fixed_ascii_digit_end_count(cx.reverse_count_root, cx.opts);
    let utf8 = !cx.opts.bytes;
    let invocation_start_decl = cx
        .emitter
        .invocation_start
        .map(|_| quote! { let invocation_start = from; });
    // This route already scans a proven needle cover for every branch before
    // running the complete AST validator. Do not scan a second literal cover
    // first; a prefix override, however, does not use that candidate machine.
    let required_count_guard = if cx.cps_count_prefix.is_none() {
        // A start scan for the byte every match starts with tests that byte
        // first anyway, so a guard test for it only repeats that scan.
        let after_start = cx
            .count_guard_after_start
            .filter(|&(byte, _)| cx.start_scan_byte == Some(byte))
            .map(|(_, guard)| guard);
        let without_entry_literal = matches!(
            cx.opts.required_facts.selected.stream(),
            CandidateStream::Forward(StartOpt::Literal(_) | StartOpt::Literals { ci: false, .. })
        )
        .then_some(cx.span_required_count_guard)
        .flatten();
        cx.branch_candidate_count_guard
            .or(after_start)
            .or(without_entry_literal)
            .unwrap_or(cx.required_count_guard)
    } else {
        cx.required_count_guard
    };
    let anchored_prefix_count_guard = cx.anchored_prefix_count_guard;
    let end_suffix_count_guard = cx.end_suffix_count_guard;
    // Count checks the final byte once per haystack, so short inputs need no gate.
    let terminal_guard = end_suffix_count_guard
        .is_empty()
        .then(|| end_terminal_class_guard(cx.reverse_count_root, cx.opts, quote! { return 0; }));
    let nullable_count_guard = cx.nullable_count_guard;
    let memo_decl = cx.custom_memo_decl;
    // A memo key has no invocation origin. Share it across candidates, not
    // across the distinct searches made by count_spans when `\G` is present.
    let (count_memo_decl, invocation_memo_decl) = if cx.emitter.invocation_start.is_some() {
        (TokenStream::new(), memo_decl.clone())
    } else {
        (memo_decl.clone(), TokenStream::new())
    };
    let length_gate = cx.length_gate;
    let run_forward = cx.run_forward;
    let next_start_arg = cx.next_start_arg;
    let run_forward_extra = cx.run_forward_extra;
    let forward_entry_arg = cx.custom_forward_entry_arg;
    let k_map = cx.k_map;
    let search_from = cx
        .prefix_count_start
        .map_or_else(|| quote!(from), |start| quote!(from.max(#start)));
    let (prefix_guard, next_start_prep, next_start_probe, search) =
        if let Some(prefix) = cx.cps_count_prefix {
            let prefix = Literal::u8_suffixed(prefix);
            let entry_arg = cx.entry_arg;
            (
                quote! {
                    let ::core::option::Option::Some(first_prefix_start) =
                        #rt::find_byte_set(bytes, 0, &[#prefix])
                    else {
                        return 0;
                    };
                },
                TokenStream::new(),
                None,
                quote! {
                    #rt::run_forward::<NCAPS, _, _>(
                        bytes,
                        #utf8,
                        from,
                        |bytes: &[u8], start: usize| {
                            if start <= first_prefix_start {
                                ::core::option::Option::Some(first_prefix_start)
                            } else {
                                #rt::find_byte_set(bytes, start, &[#prefix])
                            }
                        },
                        #entry_arg,
                    )
                },
            )
        } else {
            let (prep, next_start_call) = if cx.next_start_hoisted {
                (
                    quote! { let next_start = next_start(); },
                    quote! { &next_start },
                )
            } else {
                (TokenStream::new(), next_start_arg.clone())
            };
            let probe = cx
                .prefix_count_start
                .is_none()
                .then(|| next_start_call.clone());
            (
                TokenStream::new(),
                prep,
                probe,
                quote! {
                    #run_forward(
                        bytes,
                        #utf8,
                        #search_from,
                        #next_start_call,
                        #run_forward_extra
                        #forward_entry_arg,
                    )
                },
            )
        };
    let end_or_delim_tail_slice = next_start_probe
        .as_ref()
        .map_or_else(TokenStream::new, |probe| {
            emit_bounded_end_or_delimiter_tail_slice(cx.reverse_count_root, cx.opts, probe)
        });
    let downgraded_guard = cx.cps_count_prefix.is_none()
        && (cx.branch_candidate_count_guard.is_some()
            || cx
                .count_guard_after_start
                .is_some_and(|(byte, _)| cx.start_scan_byte == Some(byte))
            || (matches!(
                cx.opts.required_facts.selected.stream(),
                CandidateStream::Forward(
                    StartOpt::Literal(_) | StartOpt::Literals { ci: false, .. }
                )
            ) && cx.span_required_count_guard.is_some()));
    let can_ascii_dfa = cx.opts.heuristics
        && cx.opts.specialized_count
        && !cx.opts.bytes
        && !cx.opts.right_to_left
        && cx.opts.forced_backend.is_none()
        && cx.opts.forced_operation.is_none()
        && cx.cps_count_prefix.is_none()
        && cx.k_map.is_empty()
        && cx.emitter.invocation_start.is_none()
        && cx.prefix_count_start.is_none()
        && end_or_delim_tail_slice.is_empty()
        && crate::reduce::min_length(cx.reverse_count_root) > 0
        && !anchored_to_start(cx.reverse_count_root);
    let (dfa_defs, dfa_dispatch) = if can_ascii_dfa {
        emit_nonempty_dfa_count_dispatch(
            cx,
            false,
            downgraded_guard.then_some(cx.required_count_guard),
        )
    } else {
        (TokenStream::new(), TokenStream::new())
    };
    // The edge guards read a few bytes; the prefix guard scans the haystack.
    let count = quote! {
        #anchored_prefix_count_guard
        #end_suffix_count_guard
        #terminal_guard
        #prefix_guard
        #ascii_digit_end
        #nullable_count_guard
        #required_count_guard
        #dfa_dispatch
        #next_start_prep
        #end_or_delim_tail_slice
        #count_memo_decl
        #rt::count_spans(bytes, #utf8, MIN_LEN, |bytes, from| {
            #invocation_start_decl
            #invocation_memo_decl
            #length_gate
            #search
            #k_map
            .map(|(start, end, _)| (start, end))
        })
    };
    let count = if cx.budgeted {
        quote! {
            #rt::WorkBudget::run_to_completion(|budget| {
                #count
            })
        }
    } else {
        count
    };
    quote! {
        #dfa_defs
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #count
        }
    }
}

pub(super) fn lower_end_wrapped_numeric(
    plan: EndWrappedNumericCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let prefix = Literal::byte_string(plan.prefix.as_bytes());
    let suffix = Literal::byte_string(plan.suffix.as_bytes());
    let digit = em.class_test(&plan.digit, &quote! { character });
    let end_z = matches!(plan.end, AnchorKind::EndZ);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    quote! {
        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_end_wrapped_numeric(
                bytes,
                #prefix,
                #suffix,
                #end_z,
                #terminator,
                |character| #digit,
            )
        }
    }
}

pub(super) fn lower_independent_end_literal(
    plan: IndependentEndLiteralCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let branches = plan.branches.iter().map(|branch| {
        let literal = Literal::byte_string(branch.literal.as_bytes());
        let length = Literal::usize_unsuffixed(branch.literal.len());
        let start = if branch.start_anchored {
            quote! { literal_start == 0 }
        } else {
            quote! { true }
        };
        let compare = if plan.case_insensitive {
            quote! { bytes[literal_start..candidate_end].eq_ignore_ascii_case(#literal) }
        } else {
            quote! { &bytes[literal_start..candidate_end] == #literal }
        };
        let anchor = match &branch.end_anchor {
            AnchorKind::End => quote! { candidate_end == bytes.len() },
            AnchorKind::EndZ => {
                let terminator = Literal::u8_unsuffixed(opts.line_terminator);
                quote! { #rt::is_end_z(bytes, candidate_end, #terminator) }
            }
            AnchorKind::EndZAny(set) => {
                let set = char_slice(set);
                quote! { #rt::is_end_z_any(bytes, candidate_end, #set) }
            }
            _ => unreachable!("recognizer accepts only end anchors"),
        };
        quote! {
            if #anchor && candidate_end >= #length {
                let literal_start = candidate_end - #length;
                if #start && #compare {
                    return true;
                }
            }
        }
    });
    quote! {
        #[inline]
        fn independent_end_literal_matches(bytes: &[u8], candidate_end: usize) -> bool {
            #(#branches)*
            false
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut candidate_end = bytes.len().saturating_sub(4);
            loop {
                if independent_end_literal_matches(bytes, candidate_end) {
                    return 1;
                }
                if candidate_end == bytes.len() {
                    break;
                }
                candidate_end += 1;
            }
            0
        }
    }
}

pub(super) fn lower_reverse_end_finite(
    plan: ReverseEndFiniteCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let branches = plan.branches.iter().map(|branch| {
        let checks = branch.iter().rev().map(|piece| match piece {
            ReverseEndFinitePiece::Literal(text) => {
                let literal = Literal::byte_string(text.as_bytes());
                let length = Literal::usize_unsuffixed(text.len());
                let compare = if plan.case_insensitive {
                    quote! { bytes[pos - #length..pos].eq_ignore_ascii_case(#literal) }
                } else {
                    quote! { &bytes[pos - #length..pos] == #literal }
                };
                quote! {
                    if matched {
                        if pos >= #length && #compare {
                            pos -= #length;
                        } else {
                            matched = false;
                        }
                    }
                }
            }
            ReverseEndFinitePiece::ExactRun(unit, width) => {
                let test = em.unit_test(unit, &quote! { ch });
                let width = Literal::u32_unsuffixed(*width);
                quote! {
                    if matched {
                        let mut consumed = 0u32;
                        while consumed < #width {
                            if pos == 0 {
                                matched = false;
                                break;
                            }
                            let previous = if bytes[pos - 1] < 0x80 {
                                pos - 1
                            } else {
                                #rt::prev_char_boundary(bytes, pos)
                            };
                            let ch = if previous + 1 == pos {
                                bytes[previous] as char
                            } else {
                                #rt::decode_char(bytes, previous).0
                            };
                            if !(#test) {
                                matched = false;
                                break;
                            }
                            pos = previous;
                            consumed += 1;
                        }
                    }
                }
            }
        });
        quote! {{
            let mut pos = candidate_end;
            let mut matched = true;
            #(#checks)*
            matched
        }}
    });
    let anchor = match &plan.anchor {
        AnchorKind::End => quote! { candidate_end == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, candidate_end, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, candidate_end, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        #[inline]
        fn reverse_end_finite_matches(bytes: &[u8], candidate_end: usize) -> bool {
            false #(|| #branches)*
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut candidate_end = bytes.len().saturating_sub(4);
            loop {
                if #anchor && reverse_end_finite_matches(bytes, candidate_end) {
                    return 1;
                }
                if candidate_end == bytes.len() {
                    break;
                }
                candidate_end += 1;
            }
            0
        }
    }
}

pub(super) fn lower_reverse_numeric_field(
    plan: ReverseNumericFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let pieces = plan.pieces.iter().map(|piece| {
        let test = em.unit_test(&piece.unit, &quote! { ch });
        let min = Literal::u32_unsuffixed(piece.min);
        let limit = if piece.max == INFINITE {
            TokenStream::new()
        } else {
            let max = Literal::u32_unsuffixed(piece.max);
            quote! { && consumed < #max }
        };
        quote! {
            {
                let mut consumed = 0u32;
                while pos > 0 #limit {
                    if bytes[pos - 1] < 0x80 {
                        let ch = bytes[pos - 1] as char;
                        if !(#test) {
                            break;
                        }
                        pos -= 1;
                        consumed += 1;
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#test) {
                            break;
                        }
                        pos = previous;
                        consumed += 1;
                    }
                }
                if consumed < #min {
                    return false;
                }
            }
        }
    });
    let prefix = match &plan.prefix {
        ReverseNumericPrefix::Any => quote! { true },
        ReverseNumericPrefix::BeginningOrUnit(unit) => {
            let test = em.unit_test(unit, &quote! { ch });
            quote! {
                pos == 0 || {
                    let ch = if bytes[pos - 1] < 0x80 {
                        bytes[pos - 1] as char
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        #rt::decode_char(bytes, previous).0
                    };
                    #test
                }
            }
        }
    };
    let anchor = match &plan.anchor {
        AnchorKind::End => quote! { candidate_end == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, candidate_end, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, candidate_end, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        #[inline]
        fn reverse_numeric_field_matches(bytes: &[u8], mut pos: usize) -> bool {
            #(#pieces)*
            #prefix
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut candidate_end = bytes.len().saturating_sub(4);
            loop {
                if #anchor
                    && reverse_numeric_field_matches(bytes, candidate_end)
                    && run_from(bytes, 0).is_some()
                {
                    return 1;
                }
                if candidate_end == bytes.len() {
                    break;
                }
                candidate_end += 1;
            }
            0
        }
    }
}

pub(super) fn reverse_ascii_run_jump(rt: &TokenStream, stops: &[TokenStream]) -> TokenStream {
    quote! {
        if end - pos == 512 {
            static REVERSE_STOPS: #rt::OnceLock<#rt::RangeScanner> =
                #rt::OnceLock::new();
            pos = REVERSE_STOPS
                .get_or_init(|| #rt::RangeScanner::new(&[#(#stops),*], true))
                .rfind(bytes, 0, pos)
                .map_or(0, |at| at + 1);
            if pos == 0 {
                break;
            }
        }
    }
}

pub(super) fn lower_reverse_end_word(
    plan: ReverseEndWordCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let terminal_guard = end_count_terminal_guard(cx);
    let required_guard = cx.required_count_guard;
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let reverse_loop = |unit: &SingleUnit, min: u32, direct: bool| {
        let test = em.unit_test(unit, &quote! { ch });
        if direct {
            let class = crate::reduce::unit_to_class(unit);
            let mut ranges = Vec::new();
            let mut stops = Vec::new();
            let mut start = None;
            let mut stop_start = None;
            for byte in 0u8..=128 {
                let included = byte < 128 && class.contains(byte as char);
                match (stop_start, byte < 128 && !included) {
                    (None, true) => stop_start = Some(byte),
                    (Some(first), false) => {
                        let first = Literal::u8_unsuffixed(first);
                        let last = Literal::u8_unsuffixed(byte - 1);
                        stops.push(quote! { (#first, #last) });
                        stop_start = None;
                    }
                    _ => {}
                }
                match (start, included) {
                    (None, true) => start = Some(byte),
                    (Some(first), false) => {
                        let first = Literal::u8_unsuffixed(first);
                        let last = Literal::u8_unsuffixed(byte - 1);
                        ranges.push(quote! { #first..=#last });
                        start = None;
                    }
                    _ => {}
                }
            }
            let ascii_test = if ranges.is_empty() {
                quote! { false }
            } else {
                quote! { matches!(byte, #(#ranges)|*) }
            };
            let required = if min == 0 {
                TokenStream::new()
            } else {
                quote! {
                    if pos == end {
                        return false;
                    }
                }
            };
            let jump = reverse_ascii_run_jump(rt, &stops);
            return quote! {
                {
                    let end = pos;
                    while pos > 0 {
                        #jump
                        let byte = bytes[pos - 1];
                        if #ascii_test {
                            pos -= 1;
                        } else {
                            if byte < 0x80 {
                                break;
                            }
                            let previous = #rt::prev_char_boundary(bytes, pos);
                            let (ch, _) = #rt::decode_char(bytes, previous);
                            if !(#test) {
                                break;
                            }
                            pos = previous;
                        }
                    }
                    #required
                }
            };
        }
        let min = Literal::u32_unsuffixed(min);
        quote! {
            {
                let mut consumed = 0u32;
                while pos > 0 {
                    if bytes[pos - 1] < 0x80 {
                        let ch = bytes[pos - 1] as char;
                        if !(#test) {
                            break;
                        }
                        pos -= 1;
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#test) {
                            break;
                        }
                        pos = previous;
                    }
                    consumed += 1;
                }
                if consumed < #min {
                    return false;
                }
            }
        }
    };
    let mut word_helper = TokenStream::new();
    let mut early_guard = TokenStream::new();
    let mut validator_inline = quote! { #[inline] };
    let (anchor, validator, guard) = match plan {
        ReverseEndWordCount::SegmentedSuffix {
            openers,
            marker,
            separator,
            digits,
            release,
            release_delimiter,
        } => {
            let digits_scan = reverse_loop(&digits, 1, true);
            let release_scan = reverse_loop(&release, 1, true);
            let marker = Literal::u8_unsuffixed(marker);
            let separator = Literal::u8_unsuffixed(separator);
            let delimiter = Literal::u8_unsuffixed(release_delimiter);
            let opener_tests = openers.iter().map(|byte| {
                let byte = Literal::u8_unsuffixed(*byte);
                quote! { bytes[pos - 1] == #byte }
            });
            let hybrid = opts.reverse().map(|plan| {
                let module = format_ident!("__segmented_suffix_reverse");
                let definitions =
                    emit_reverse_count(plan, opts, &module, !required_guard.is_empty());
                quote! {
                    #[inline(never)]
                    fn segmented_suffix_hybrid(bytes: &[u8]) -> bool {
                        #definitions
                        if bytes.len() < 1024
                            || bytes[bytes.len() - 1] >= 0x80
                            || bytes[bytes.len() - 1] != bytes[bytes.len() - 2]
                            || bytes[bytes.len() - 512] != bytes[bytes.len() - 16]
                        {
                            return #module::is_match(bytes);
                        }
                        segmented_suffix_match(bytes)
                    }
                }
            });
            let entry = if hybrid.is_some() {
                quote! { segmented_suffix_hybrid }
            } else {
                quote! { segmented_suffix_match }
            };
            return quote! {
                #hybrid
                #[inline(never)]
                fn segmented_suffix_base(bytes: &[u8], mut pos: usize) -> bool {
                    loop {
                        #digits_scan
                        if pos == 0 || bytes[pos - 1] != #separator {
                            break;
                        }
                        pos -= 1;
                    }
                    if pos > 0 && bytes[pos - 1] == #marker {
                        pos -= 1;
                    }
                    pos > 0 && (false #(|| #opener_tests)*)
                }
                #[inline(never)]
                fn segmented_suffix_release(bytes: &[u8], numeric_tail: bool) -> bool {
                    let mut pos = bytes.len();
                    if numeric_tail {
                        #digits_scan
                        if pos == 0 || bytes[pos - 1] != #separator {
                            return false;
                        }
                        pos -= 1;
                    }
                    #release_scan
                    pos > 0 && bytes[pos - 1] == #delimiter
                        && segmented_suffix_base(bytes, pos - 1)
                }
                #[inline(never)]
                fn segmented_suffix_match(bytes: &[u8]) -> bool {
                    segmented_suffix_base(bytes, bytes.len())
                        || segmented_suffix_release(bytes, true)
                        || segmented_suffix_release(bytes, false)
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #terminal_guard
                    #required_guard
                    usize::from(#entry(bytes))
                }
            };
        }
        ReverseEndWordCount::OptionalSeparatorPair {
            signs,
            digits,
            separator,
        } => {
            let scan = reverse_loop(&digits, 1, true);
            let separator = Literal::u8_unsuffixed(separator);
            let sign_tests = signs.iter().map(|sign| {
                let sign = Literal::u8_unsuffixed(*sign);
                quote! { bytes[pos - 1] == #sign }
            });
            let reverse = opts.reverse().map(|plan| {
                let module = format_ident!("__optional_separator_reverse");
                let definitions =
                    emit_reverse_count(plan, opts, &module, !required_guard.is_empty());
                quote! {
                    #[inline(never)]
                    fn optional_separator_pair_hybrid(bytes: &[u8]) -> bool {
                        #definitions
                        if bytes.len() < 1024 || bytes[bytes.len() - 1] >= 0x80 {
                            return #module::is_match(bytes);
                        }
                        optional_separator_pair_match(bytes)
                    }
                }
            });
            let entry = if reverse.is_some() {
                quote! { optional_separator_pair_hybrid }
            } else {
                quote! { optional_separator_pair_match }
            };
            return quote! {
                #reverse
                #[inline(never)]
                fn optional_separator_pair_match(bytes: &[u8]) -> bool {
                    let mut pos = bytes.len();
                    #scan
                    if pos > 0 && bytes[pos - 1] == #separator {
                        pos -= 1;
                        #scan
                    } else {
                        // Without the separator, the shared run must contain two scalars.
                        let first = #rt::prev_char_boundary(bytes, bytes.len());
                        if first == pos {
                            return false;
                        }
                    }
                    pos > 0 && (false #(|| #sign_tests)*)
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #terminal_guard
                    #required_guard
                    usize::from(#entry(bytes))
                }
            };
        }
        ReverseEndWordCount::FieldChains(branches) => {
            let names = (0..branches.len())
                .map(|index| format_ident!("reverse_field_chain_{index}"))
                .collect::<Vec<_>>();
            let validators = branches.iter().zip(&names).map(|((branch, overlap), name)| {
                let overlap = *overlap;
                let emit_piece = |piece: &ReverseFieldPiece| match piece {
                    ReverseFieldPiece::Unit(unit) => {
                        let test = em.unit_test(unit, &quote! { ch });
                        quote! {
                            if pos == 0 {
                                return false;
                            }
                            let previous = #rt::prev_char_boundary(bytes, pos);
                            let (ch, _) = #rt::decode_char(bytes, previous);
                            if !(#test) {
                                return false;
                            }
                            pos = previous;
                        }
                    }
                    ReverseFieldPiece::Run { unit, min } => reverse_loop(unit, *min, true),
                    ReverseFieldPiece::Literal(text) => {
                        let literal = Literal::byte_string(text.as_bytes());
                        let len = Literal::usize_unsuffixed(text.len());
                        quote! {
                            if pos < #len || &bytes[pos - #len..pos] != #literal {
                                return false;
                            }
                            pos -= #len;
                        }
                    }
                };
                let prefix = branch[..overlap].iter().rev().map(emit_piece);
                let tail = branch[overlap + 2..].iter().rev().map(emit_piece);
                let ReverseFieldPiece::Literal(literal) = &branch[overlap] else { unreachable!() };
                let ReverseFieldPiece::Run { unit, .. } = &branch[overlap + 1] else { unreachable!() };
                let scan = reverse_loop(unit, 1, true);
                let last_byte = Literal::u8_unsuffixed(*literal.as_bytes().last().unwrap());
                let length = Literal::usize_unsuffixed(literal.len());
                let literal = Literal::byte_string(literal.as_bytes());
                let prefix_name = format_ident!("{name}_prefix");
                quote! {
                    #[inline]
                    fn #prefix_name(bytes: &[u8], mut pos: usize) -> bool {
                        #(#prefix)*
                        true
                    }
                    #[inline(never)]
                    fn #name(bytes: &[u8]) -> bool {
                        let mut pos = bytes.len();
                        #(#tail)*
                        let field_end = pos;
                        #scan
                        let floor = pos.saturating_sub(1);
                        let mut search_end = field_end - 1;
                        while let Some(at) = #rt::last_byte_from(&bytes[..search_end], floor, #last_byte) {
                            let literal_end = at + 1;
                            if literal_end >= #length
                                && &bytes[literal_end - #length..literal_end] == #literal
                                && #prefix_name(bytes, literal_end - #length)
                            {
                                return true;
                            }
                            search_end = at;
                        }
                        false
                    }
                }
            });
            let mut probe_definitions = TokenStream::new();
            let mut suffix_probe = TokenStream::new();
            let reverse = opts.reverse().map(|plan| {
                let module = format_ident!("__field_chain_reverse");
                let probed = (opts.heuristics && !required_guard.is_empty())
                    .then(|| {
                        super::reverse::emit_reverse_count_with_probe(plan, opts, &module, false)
                    })
                    .flatten();
                let definitions = if let Some(definitions) = probed {
                    probe_definitions = definitions;
                    let min_len = Literal::usize_unsuffixed(REVERSE_PROBE_MIN_LEN);
                    let budget = Literal::usize_unsuffixed(REVERSE_PROBE_MAX_BUDGET);
                    suffix_probe = quote! {
                        if bytes.len() >= #min_len
                            && bytes[bytes.len() - 512] != bytes[bytes.len() - 16]
                            && let ::core::option::Option::Some(found) =
                                #module::probe(bytes, (bytes.len() >> 6).min(#budget))
                        {
                            return usize::from(found);
                        }
                    };
                    TokenStream::new()
                } else {
                    emit_reverse_count(plan, opts, &module, false)
                };
                let guard =
                    super::reverse::reverse_program_guard(plan, rt, quote! { return false; });
                let tails = branches
                    .iter()
                    .filter_map(|(branch, _)| {
                        let ReverseFieldPiece::Run { unit, .. } = branch.last().unwrap() else {
                            unreachable!()
                        };
                        let class = crate::reduce::unit_to_class(unit);
                        let byte = if class.contains(' ') {
                            Some(b' ')
                        } else {
                            (0u8..=127).find(|byte| class.contains(*byte as char))
                        };
                        byte.map(Literal::u8_unsuffixed)
                    })
                    .collect::<Vec<_>>();
                quote! {
                    #definitions
                    if bytes.len() < 1024 {
                        return #module::is_match(bytes);
                    }
                    let terminal = bytes[bytes.len() - 1];
                    if !(false #(|| terminal == #tails)*)
                        || bytes[bytes.len() - 512] != bytes[bytes.len() - 16]
                    {
                        return #module::is_match(bytes);
                    }
                    #guard
                }
            });
            return quote! {
                #probe_definitions
                #(#validators)*
                #[inline(never)]
                fn reverse_field_chains_match(bytes: &[u8]) -> bool {
                    #reverse
                    false #(|| #names(bytes))*
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #terminal_guard
                    #suffix_probe
                    #required_guard
                    usize::from(reverse_field_chains_match(bytes))
                }
            };
        }
        ReverseEndWordCount::RepeatedTail { delimiters, tail } => {
            let tail_class = crate::reduce::unit_to_class(&tail);
            let tail_test = em.unit_test(&tail, &quote! { ch });
            let mut ranges = Vec::new();
            let mut range_start = None;
            for byte in 0u8..=128 {
                match (range_start, byte < 128 && tail_class.contains(byte as char)) {
                    (None, true) => range_start = Some(byte),
                    (Some(first), false) => {
                        let first = Literal::u8_unsuffixed(first);
                        let last = Literal::u8_unsuffixed(byte - 1);
                        ranges.push(quote! { (#first, #last) });
                        range_start = None;
                    }
                    _ => {}
                }
            }
            let mask = (0u8..=127).fold(0u128, |mask, byte| {
                mask | (u128::from(tail_class.contains(byte as char)) << byte)
            });
            let mask = Literal::u128_suffixed(mask);
            let preceding_tests = delimiters.iter().map(|byte| {
                let byte = Literal::u8_unsuffixed(*byte);
                quote! { preceding == #byte }
            });
            let terminal_delimiter_tests = delimiters.iter().map(|byte| {
                let byte = Literal::u8_unsuffixed(*byte);
                quote! { terminal == #byte }
            });
            let hybrid = opts.reverse().map(|plan| {
                let module = format_ident!("__repeated_suffix_reverse");
                let definitions = emit_reverse_count(plan, opts, &module, false);
                let reverse_guard =
                    super::reverse::reverse_program_guard(plan, rt, quote! { return false; });
                quote! {
                    #[inline(never)]
                    fn repeated_suffix_is_match(bytes: &[u8]) -> bool {
                        #definitions
                        if bytes.len() < 1024 {
                            return #module::is_match(bytes);
                        }
                        let terminal = bytes[bytes.len() - 1];
                        if terminal < 0x80 {
                            if false #(|| #terminal_delimiter_tests)* {
                                return true;
                            }
                            if (#mask >> terminal) & 1 == 0 {
                                return false;
                            }
                            let preceding = bytes[bytes.len() - 2];
                            if false #(|| #preceding_tests)* {
                                return true;
                            }
                            if preceding < 0x80 && (#mask >> preceding) & 1 == 0 {
                                return false;
                            }
                        }
                        let probe = bytes[bytes.len() - 512];
                        if probe < 0x80 && (#mask >> probe) & 1 == 0 {
                            return #module::is_match(bytes);
                        }
                        #reverse_guard
                        repeated_suffix_matches(bytes)
                    }
                }
            });
            let (entry, count_required_guard) = if hybrid.is_some() {
                (quote! { repeated_suffix_is_match }, TokenStream::new())
            } else {
                (quote! { repeated_suffix_matches }, required_guard.clone())
            };
            let delimiters = delimiters.iter().map(|byte| Literal::u8_unsuffixed(*byte));
            return quote! {
                #hybrid
                #[inline(never)]
                fn repeated_suffix_matches(bytes: &[u8]) -> bool {
                    let mut last = None;
                    #(
                        if let Some(at) = #rt::last_byte_from(bytes, 0, #delimiters) {
                            last = Some(last.map_or(at, |old: usize| old.max(at)));
                        }
                    )*
                    let Some(last) = last else {
                        return false;
                    };
                    let mut at = last + 1;
                    let mut repeated_tail_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                        ::core::option::Option::None;
                    while at < bytes.len() {
                        if bytes.len() - at >= 256 && bytes[at].is_ascii() {
                            static REPEATED_TAIL_SCANNER: #rt::OnceLock<#rt::RangeScanner> =
                                #rt::OnceLock::new();
                            let scanner = *repeated_tail_scanner.get_or_insert_with(|| {
                                REPEATED_TAIL_SCANNER
                                    .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false))
                            });
                            at = scanner
                                .find_complement(bytes, at)
                                .unwrap_or(bytes.len());
                            if at == bytes.len() {
                                return true;
                            }
                        }
                        let byte = bytes[at];
                        if byte < 0x80 {
                            if (#mask >> byte) & 1 == 0 {
                                return false;
                            }
                            at += 1;
                        } else {
                            let (ch, width) = #rt::decode_char(bytes, at);
                            if !(#tail_test) {
                                return false;
                            }
                            let repeated = &bytes[at..at + width];
                            at += width;
                            match width {
                                2 => while bytes.get(at..at + 2) == Some(repeated) { at += 2; },
                                3 => while bytes.get(at..at + 3) == Some(repeated) { at += 3; },
                                4 => while bytes.get(at..at + 4) == Some(repeated) { at += 4; },
                                _ => {}
                            }
                        }
                    }
                    true
                }

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #terminal_guard
                    #count_required_guard
                    usize::from(#entry(bytes))
                }
            };
        }
        ReverseEndWordCount::NumericSuffix {
            leading,
            literals,
            separator,
            digits,
            marker,
        } => {
            let marker = Literal::u8_unsuffixed(marker);
            let hybrid = opts.reverse().map(|plan| {
                let module = format_ident!("__numeric_suffix_reverse");
                let definitions =
                    emit_reverse_count(plan, opts, &module, !required_guard.is_empty());
                quote! {
                    #[inline(never)]
                    fn numeric_suffix_is_match(bytes: &[u8]) -> bool {
                        #definitions
                        if bytes.len() < 1024 {
                            return #module::is_match(bytes);
                        }
                        let numeric = match bytes.split_last() {
                            Some((byte, rest)) if *byte == #marker => rest,
                            _ => bytes,
                        };
                        if numeric.last().is_some_and(|byte| !byte.is_ascii()) {
                            return #module::is_match(bytes);
                        }
                        reverse_numeric_suffix_matches(bytes)
                    }
                }
            });
            let entry = if hybrid.is_some() {
                quote! { numeric_suffix_is_match }
            } else {
                quote! { reverse_numeric_suffix_matches }
            };
            let digits = reverse_loop(&digits, 1, true);
            let separator = reverse_loop(&separator, 1, true);
            let leading = em.unit_test(&leading, &quote! { ch });
            let alternatives = literals.iter().map(|literal| {
                let literal_bytes = Literal::byte_string(literal.as_bytes());
                let len = Literal::usize_unsuffixed(literal.len());
                quote! {
                    if pos > #len && &bytes[pos - #len..pos] == #literal_bytes {
                        let start = pos - #len;
                        let ch = if bytes[start - 1] < 0x80 {
                            bytes[start - 1] as char
                        } else {
                            let previous = #rt::prev_char_boundary(bytes, start);
                            #rt::decode_char(bytes, previous).0
                        };
                        if #leading {
                            return true;
                        }
                    }
                }
            });
            return quote! {
                #hybrid
                #[inline(never)]
                fn reverse_numeric_suffix_matches(bytes: &[u8]) -> bool {
                    let mut pos = bytes.len();
                    if pos > 0 && bytes[pos - 1] == #marker {
                        pos -= 1;
                    }
                    #digits
                    #separator
                    #(#alternatives)*
                    false
                }

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #terminal_guard
                    #required_guard
                    usize::from(#entry(bytes))
                }
            };
        }
        ReverseEndWordCount::Keywords {
            anchor,
            boundary,
            literals,
            whitespace,
        } => {
            let trailing = reverse_loop(&whitespace, 0, false);
            let alternatives = literals.iter().map(|literal| {
                let bytes = Literal::byte_string(literal.as_bytes());
                let len = Literal::usize_unsuffixed(literal.len());
                let boundary = boundary_test(boundary, &quote! { bytes }, &quote! { start }, rt);
                quote! {
                    if pos >= #len {
                        let start = pos - #len;
                        if &bytes[start..pos] == #bytes && #boundary {
                            return true;
                        }
                    }
                }
            });
            (
                anchor,
                quote! {
                    #trailing
                    #(#alternatives)*
                    false
                },
                TokenStream::new(),
            )
        }
        ReverseEndWordCount::FixedWord {
            anchor,
            prefix,
            prefix_first_bytes,
            whitespace,
            word,
        } => {
            let trailing = reverse_loop(&whitespace, 0, false);
            let plain_word = reverse_loop(&word, 1, false);
            let accelerated = matches!(anchor, AnchorKind::End)
                && opts.heuristics
                && !opts.bytes
                && !opts.right_to_left
                && opts.forced_backend.is_none()
                && opts.forced_operation.is_none()
                && matches!(prefix_first_bytes.as_slice(), [first, second]
                    if first.is_ascii_alphabetic() && first ^ second == 0x20);
            let word = if accelerated {
                let test = em.unit_test(&word, &quote! { ch });
                word_helper = quote! {
                    #[inline(never)]
                    fn reverse_word_start(bytes: &[u8], mut pos: usize) -> usize {
                        static NON_WORD: #rt::OnceLock<#rt::RangeScanner> =
                            #rt::OnceLock::new();
                        let scanner = NON_WORD.get_or_init(|| {
                            #rt::RangeScanner::new(
                                &[(0, 47), (58, 64), (91, 94), (96, 96), (123, 127)],
                                true,
                            )
                        });
                        while pos > 0 {
                            pos = scanner.rfind(bytes, 0, pos).map_or(0, |at| at + 1);
                            if pos == 0 || bytes[pos - 1] < 128 {
                                return pos;
                            }
                            let before = #rt::prev_char_boundary(bytes, pos);
                            let (ch, _) = #rt::decode_char(bytes, before);
                            if !(#test) {
                                return pos;
                            }
                            pos = before;
                        }
                        pos
                    }
                };
                early_guard = quote! {
                    if bytes.len() > 256 && bytes[0] > b' '
                        && bytes[bytes.len() - 1] <= b' '
                        && !reverse_end_word_matches(bytes, bytes.len())
                    {
                        return 0;
                    }
                };
                validator_inline = quote! { #[inline(always)] };
                quote! {
                    {
                        if bytes.len() > 256 && pos > 0
                            && (bytes[pos - 1].is_ascii_alphanumeric() || bytes[pos - 1] == b'_')
                        {
                            let end = pos;
                            pos = reverse_word_start(bytes, pos);
                            if end == pos {
                                return false;
                            }
                        } else {
                            #plain_word
                        }
                    }
                }
            } else {
                plain_word
            };
            let separator = reverse_loop(&whitespace, 1, false);
            let prefix = prefix.iter().rev().map(|unit| {
                let test = em.unit_test(unit, &quote! { ch });
                quote! {
                    if pos == 0 {
                        return false;
                    }
                    let previous = #rt::prev_char_boundary(bytes, pos);
                    let (ch, _) = #rt::decode_char(bytes, previous);
                    if !(#test) {
                        return false;
                    }
                    pos = previous;
                }
            });
            let guard = if prefix_first_bytes.is_empty() {
                TokenStream::new()
            } else {
                let first_bytes = prefix_first_bytes
                    .iter()
                    .map(|byte| Literal::u8_unsuffixed(*byte));
                quote! {
                    if #rt::find_byte_set(bytes, 0, &[#(#first_bytes),*]).is_none() {
                        return 0;
                    }
                }
            };
            (
                anchor,
                quote! {
                    #trailing
                    #word
                    #separator
                    #(#prefix)*
                    true
                },
                guard,
            )
        }
    };
    let anchor = match anchor {
        AnchorKind::End => quote! { candidate_end == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, candidate_end, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, candidate_end, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        #word_helper
        #validator_inline
        fn reverse_end_word_matches(bytes: &[u8], mut pos: usize) -> bool {
            #validator
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #early_guard
            #guard
            let mut candidate_end = bytes.len().saturating_sub(4);
            loop {
                if #anchor
                    && reverse_end_word_matches(bytes, candidate_end)
                    && run_from(bytes, 0).is_some()
                {
                    return 1;
                }
                if candidate_end == bytes.len() {
                    break;
                }
                candidate_end += 1;
            }
            0
        }
    }
}

pub(super) fn lower_reverse_alternative_run(
    plan: ReverseAlternativeRunCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let trailing_test = em.unit_test(&plan.trailing, &quote! { ch });
    let prefix_test = em.unit_test(&plan.prefix, &quote! { ch });
    let branches = plan.branches.iter().map(|branch| {
        let test = em.unit_test(&branch.unit, &quote! { ch });
        let min = Literal::u32_unsuffixed(branch.min);
        let limit = if branch.max == INFINITE {
            TokenStream::new()
        } else {
            let max = Literal::u32_unsuffixed(branch.max);
            quote! { && consumed < #max }
        };
        quote! {
            {
                let mut pos = body_end;
                let mut consumed = 0u32;
                while pos > 0 #limit {
                    if bytes[pos - 1] < 0x80 {
                        let ch = bytes[pos - 1] as char;
                        if !(#test) {
                            break;
                        }
                        pos -= 1;
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#test) {
                            break;
                        }
                        pos = previous;
                    }
                    consumed += 1;
                }
                if consumed >= #min
                    && (pos == 0 || {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        #prefix_test
                    })
                {
                    return true;
                }
            }
        }
    });
    let anchor = match plan.anchor {
        AnchorKind::End => quote! { candidate_end == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, candidate_end, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, candidate_end, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        #[inline]
        fn reverse_alternative_run_matches(bytes: &[u8], mut body_end: usize) -> bool {
            while body_end > 0 {
                if bytes[body_end - 1] < 0x80 {
                    let ch = bytes[body_end - 1] as char;
                    if !(#trailing_test) {
                        break;
                    }
                    body_end -= 1;
                } else {
                    let previous = #rt::prev_char_boundary(bytes, body_end);
                    let (ch, _) = #rt::decode_char(bytes, previous);
                    if !(#trailing_test) {
                        break;
                    }
                    body_end = previous;
                }
            }
            #(#branches)*
            false
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut candidate_end = bytes.len().saturating_sub(4);
            loop {
                if #anchor && reverse_alternative_run_matches(bytes, candidate_end) {
                    return 1;
                }
                if candidate_end == bytes.len() {
                    break;
                }
                candidate_end += 1;
            }
            0
        }
    }
}

pub(super) fn lower_reverse_identifier_param(
    plan: ReverseIdentifierParamCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let identifier_first = em.unit_test(&plan.identifier_first, &quote! { ch });
    let identifier_rest = em.unit_test(&plan.identifier_rest, &quote! { ch });
    let separator = em.unit_test(&plan.separator, &quote! { ch });
    let parameter_first = em.unit_test(&plan.parameter_first, &quote! { ch });
    let parameter_rest = em.unit_test(&plan.parameter_rest, &quote! { ch });
    let find_floor = match plan.parameter_rest {
        SingleUnit::Notone(excluded) if excluded.is_ascii() => {
            let excluded = Literal::u8_unsuffixed(excluded as u8);
            quote! {
                let last_rejected =
                    #rt::scan_back_to(bytes, 0, candidate_end, &[#excluded]);
                let floor = last_rejected
                    .and_then(|last| #rt::scan_back_to(bytes, 0, last, &[#excluded]))
                    .map_or(0, |previous| previous + 1);
            }
        }
        _ => quote! {
            let mut floor = 0usize;
            let mut cursor = candidate_end;
            let mut rejected = 0u8;
            while cursor > 0 {
                let previous = #rt::prev_char_boundary(bytes, cursor);
                let (ch, _) = #rt::decode_char(bytes, previous);
                if !(#parameter_rest) {
                    rejected += 1;
                    if rejected == 2 {
                        floor = cursor;
                        break;
                    }
                }
                cursor = previous;
            }
        },
    };
    let tail_check = match plan.parameter_rest {
        SingleUnit::Notone(excluded) if excluded.is_ascii() => quote! {
            if last_rejected.is_none_or(|last| parameter_at + width > last) {
                return true;
            }
        },
        _ => quote! {
            let mut tail = parameter_at + width;
            while tail < candidate_end {
                let (ch, width) = #rt::decode_char(bytes, tail);
                if !(#parameter_rest) {
                    break;
                }
                tail += width;
            }
            if tail == candidate_end {
                return true;
            }
        },
    };
    let anchor = match plan.anchor {
        AnchorKind::End => quote! { candidate_end == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, candidate_end, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, candidate_end, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    quote! {
        #[inline]
        fn reverse_identifier_param_matches(bytes: &[u8], candidate_end: usize) -> bool {
            #find_floor

            let mut from = floor;
            while from < candidate_end {
                let start = loop {
                    if from == candidate_end {
                        return false;
                    }
                    let byte = bytes[from];
                    if byte < 0x80 {
                        let ch = byte as char;
                        if #identifier_first {
                            break from;
                        }
                    }
                    from += 1;
                };
                let mut word_end = start + 1;
                while word_end < candidate_end {
                    if bytes[word_end] < 0x80 {
                        let ch = bytes[word_end] as char;
                        if !(#identifier_rest) {
                            break;
                        }
                        word_end += 1;
                    } else {
                        let (ch, width) = #rt::decode_char(bytes, word_end);
                        if !(#identifier_rest) {
                            break;
                        }
                        word_end += width;
                    }
                }

                let mut parameter_at = word_end;
                while parameter_at < candidate_end {
                    if bytes[parameter_at] < 0x80 {
                        let ch = bytes[parameter_at] as char;
                        if !(#separator) {
                            break;
                        }
                        parameter_at += 1;
                    } else {
                        let (ch, width) = #rt::decode_char(bytes, parameter_at);
                        if !(#separator) {
                            break;
                        }
                        parameter_at += width;
                    }
                }
                if parameter_at == candidate_end {
                    return true;
                }
                if parameter_at > word_end {
                    let (ch, width) = #rt::decode_char(bytes, parameter_at);
                    if #parameter_first {
                        #tail_check
                    }
                }
                from = word_end.max(start + 1);
            }
            false
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut candidate_end = bytes.len().saturating_sub(4);
            loop {
                if #anchor && reverse_identifier_param_matches(bytes, candidate_end) {
                    return 1;
                }
                if candidate_end == bytes.len() {
                    break;
                }
                candidate_end += 1;
            }
            0
        }
    }
}

pub(super) fn lower_reverse_end_class_field(
    plan: ReverseEndClassFieldCount,
    cx: &mut RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let em = &mut *cx.emitter;
    let mut outline_validator = false;
    let (anchor, validator) = match plan {
        ReverseEndClassFieldCount::Bounded {
            anchor,
            delimiter,
            whitespace,
            field,
            width,
        } => {
            let delimiter_test = em.unit_test(&delimiter, &quote! { ch });
            let whitespace_test = em.unit_test(&whitespace, &quote! { ch });
            let field_test = em.unit_test(&field, &quote! { ch });
            let width = Literal::u32_unsuffixed(width);
            (
                anchor,
                quote! {
                    while pos > 0 {
                        if bytes[pos - 1] < 0x80 {
                            let ch = bytes[pos - 1] as char;
                            if !(#whitespace_test) {
                                break;
                            }
                            pos -= 1;
                        } else {
                            let previous = #rt::prev_char_boundary(bytes, pos);
                            let (ch, _) = #rt::decode_char(bytes, previous);
                            if !(#whitespace_test) {
                                break;
                            }
                            pos = previous;
                        }
                    }

                    let mut consumed = 0u32;
                    while consumed < #width && pos > 0 {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#field_test) {
                            return false;
                        }
                        pos = previous;
                        consumed += 1;
                    }
                    if consumed != #width {
                        return false;
                    }

                    let mut delimiter_seen = false;
                    while pos > 0 {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        if !(#whitespace_test) {
                            break;
                        }
                        delimiter_seen |= #delimiter_test;
                        pos = previous;
                    }
                    pos == 0 || delimiter_seen || {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        #delimiter_test
                    }
                },
            )
        }
        ReverseEndClassFieldCount::Adjacent {
            anchor,
            prefix,
            prefix_min,
            suffix,
            suffix_min,
        } => {
            let prefix_test = em.unit_test(&prefix, &quote! { ch });
            let suffix_test = em.unit_test(&suffix, &quote! { ch });
            let suffix_class = crate::reduce::unit_to_class(&suffix);
            let suffix_jump = class_matches_no_non_ascii(&suffix_class).then(|| {
                let stops = ascii_member_ranges(|byte| !suffix_class.contains(byte as char))
                    .into_iter()
                    .map(|(first, last)| {
                        let first = Literal::u8_unsuffixed(first);
                        let last = Literal::u8_unsuffixed(last);
                        quote! { (#first, #last) }
                    })
                    .collect::<Vec<_>>();
                reverse_ascii_run_jump(rt, &stops)
            });
            outline_validator = suffix_jump.is_some();
            let (suffix_init, suffix_step, suffix_length) = if suffix_jump.is_some() {
                (
                    quote! { let end = pos; },
                    TokenStream::new(),
                    quote! { end - pos },
                )
            } else {
                (
                    quote! { let mut suffix_count = 0u32; },
                    quote! { suffix_count += 1; },
                    quote! { suffix_count },
                )
            };
            let prefix_min = Literal::u32_unsuffixed(prefix_min);
            let suffix_min = Literal::u32_unsuffixed(suffix_min);
            (
                anchor,
                quote! {
                    #suffix_init
                    while pos > 0 {
                        #suffix_jump
                        if bytes[pos - 1] < 0x80 {
                            let ch = bytes[pos - 1] as char;
                            if !(#suffix_test) {
                                break;
                            }
                            pos -= 1;
                        } else {
                            let previous = #rt::prev_char_boundary(bytes, pos);
                            let (ch, _) = #rt::decode_char(bytes, previous);
                            if !(#suffix_test) {
                                break;
                            }
                            pos = previous;
                        }
                        #suffix_step
                    }
                    if #suffix_length < #suffix_min {
                        return false;
                    }

                    let mut prefix_count = 0u32;
                    while pos > 0 {
                        if bytes[pos - 1] < 0x80 {
                            let ch = bytes[pos - 1] as char;
                            if !(#prefix_test) {
                                break;
                            }
                            pos -= 1;
                        } else {
                            let previous = #rt::prev_char_boundary(bytes, pos);
                            let (ch, _) = #rt::decode_char(bytes, previous);
                            if !(#prefix_test) {
                                break;
                            }
                            pos = previous;
                        }
                        prefix_count += 1;
                    }
                    prefix_count >= #prefix_min
                },
            )
        }
        ReverseEndClassFieldCount::PrefixTail {
            anchor,
            prefix,
            tail,
            tail_min,
        } => {
            let prefix_test = em.unit_test(&prefix, &quote! { ch });
            let tail_test = em.unit_test(&tail, &quote! { ch });
            let tail_min = Literal::u32_unsuffixed(tail_min);
            (
                anchor,
                quote! {
                    let mut tail_count = 0u32;
                    while pos > 0 {
                        if bytes[pos - 1] < 0x80 {
                            let ch = bytes[pos - 1] as char;
                            if !(#tail_test) {
                                break;
                            }
                            pos -= 1;
                        } else {
                            let previous = #rt::prev_char_boundary(bytes, pos);
                            let (ch, _) = #rt::decode_char(bytes, previous);
                            if !(#tail_test) {
                                break;
                            }
                            pos = previous;
                        }
                        tail_count += 1;
                    }
                    if tail_count < #tail_min || pos == 0 {
                        return false;
                    }
                    if bytes[pos - 1] < 0x80 {
                        let ch = bytes[pos - 1] as char;
                        #prefix_test
                    } else {
                        let previous = #rt::prev_char_boundary(bytes, pos);
                        let (ch, _) = #rt::decode_char(bytes, previous);
                        #prefix_test
                    }
                },
            )
        }
    };
    let anchor = match anchor {
        AnchorKind::End => quote! { candidate_end == bytes.len() },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! { #rt::is_end_z(bytes, candidate_end, #terminator) }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! { #rt::is_end_z_any(bytes, candidate_end, #set) }
        }
        _ => unreachable!("recognizer accepts only end anchors"),
    };
    let inline = if outline_validator {
        quote! { #[inline(never)] }
    } else {
        quote! { #[inline] }
    };
    quote! {
        #inline
        fn reverse_end_class_field_matches(bytes: &[u8], mut pos: usize) -> bool {
            #validator
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let mut candidate_end = bytes.len().saturating_sub(4);
            loop {
                if #anchor && reverse_end_class_field_matches(bytes, candidate_end) {
                    return 1;
                }
                if candidate_end == bytes.len() {
                    break;
                }
                candidate_end += 1;
            }
            0
        }
    }
}

pub(super) fn lower_reverse_end(cx: &mut RegexCountContext<'_>) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let end_class_count_guard = cx.end_class_count_guard;
    let reverse_count_root = cx.reverse_count_root;
    // Reversal changes traversal direction, not the forward search's origin.
    let forward_origin_init = |em: &Emitter| {
        em.invocation_start.map(|slot| {
            if em.memo || em.budget {
                quote! { scratch.caps[#slot] = ::core::option::Option::Some((0, 0)); }
            } else {
                quote! { scratch[#slot] = ::core::option::Option::Some((0, 0)); }
            }
        })
    };
    if end_anchor_kind(reverse_count_root) != Some(AnchorKind::End) {
        let em = &mut *cx.emitter;
        let previous = em.dir;
        em.dir = Dir::Backward;
        let accept = em.accept_ident();
        let reverse = em.emit(reverse_count_root, &accept);
        em.dir = previous;
        let scratch = em.scratch_decl(rt);
        let invocation_init = forward_origin_init(em);
        let call_reverse = |at: TokenStream| {
            if em.trampoline {
                quote! { run_cps(bytes, &mut scratch, #reverse, #at) }
            } else {
                quote! { #reverse(bytes, &mut scratch, #at) }
            }
        };
        let call_at_end = call_reverse(quote! { end });
        let call_at_len = call_reverse(quote! { bytes.len() });
        let fallback = match end_anchor_kind(reverse_count_root) {
            Some(AnchorKind::EndZ) => {
                let terminator = Literal::u8_unsuffixed(cx.opts.line_terminator);
                quote! {
                    if let ::core::option::Option::Some(end) = bytes.len().checked_sub(1)
                        && #rt::is_end_z(bytes, end, #terminator)
                    {
                        #scratch
                        #invocation_init
                        return usize::from(#call_at_end.is_some());
                    }
                }
            }
            Some(AnchorKind::EndZAny(set)) => {
                let set = char_slice(set);
                let candidates = (1u8..=3).map(|width| {
                    let width = Literal::u8_unsuffixed(width);
                    quote! {
                        if let ::core::option::Option::Some(end) =
                            bytes.len().checked_sub(#width as usize)
                            && #rt::is_end_z_any(bytes, end, #set)
                        {
                            #scratch
                            #invocation_init
                            if #call_at_end.is_some() {
                                return 1;
                            }
                        }
                    }
                });
                quote! { #(#candidates)* }
            }
            _ => TokenStream::new(),
        };
        return quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #end_class_count_guard
                #scratch
                #invocation_init
                if #call_at_len.is_some() {
                    return 1;
                }
                // Anchors and lookarounds must still see the original haystack.
                #fallback
                0
            }
        };
    }
    let disjoint_reverse_tail = has_disjoint_trailing_class_loop(reverse_count_root);
    let required_prefix_guard = (cx.opts.heuristics
        && !cx.opts.bytes
        && !disjoint_reverse_tail
        && unbounded_repetitions(reverse_count_root) == 1)
        .then(|| extract_lit(reverse_count_root))
        .flatten()
        .filter(|(prefix, folded)| !folded && prefix.len() >= 4)
        .map(|(prefix, _)| {
            let literal: String = prefix.into_iter().collect();
            let pair_guard = contextual_literal_edges(reverse_count_root, literal.as_bytes())
                .and_then(|(_, after)| selective_context_class(&after))
                .map(|(mask, high)| {
                    let present = required_pair_mask_present(
                        rt,
                        &quote! { 0 },
                        literal.as_bytes()[literal.len() - 1],
                        mask,
                        high,
                        &[],
                    );
                    quote! {
                        if !(#present) {
                            return 0;
                        }
                    }
                });
            let literal_guard = emit_contextual_required_literal_guard(
                reverse_count_root,
                cx.opts,
                &[literal],
                &quote! { 0 },
                &quote! { return 0; },
                false,
            );
            quote! {
                #pair_guard
                #literal_guard
            }
        });
    let mut em = Emitter::new(rt.clone(), Dir::Backward, 1);
    em.line_terminator = cx.opts.line_terminator;
    em.bytes = cx.opts.bytes;
    let accept = em.accept_ident();
    let reverse = em.emit(reverse_count_root, &accept);
    let scratch = em.scratch_decl(rt);
    let invocation_init = forward_origin_init(&em);
    let ncaps = Literal::usize_unsuffixed(em.capture_layout.len());
    let funcs = &em.funcs;
    let min_len = crate::reduce::min_length(reverse_count_root);
    let length_gate = (min_len > 0).then(|| {
        let min_len = Literal::u32_unsuffixed(min_len);
        quote! {
            if bytes.len() < #min_len {
                return 0;
            }
        }
    });
    let class_presence = (!disjoint_reverse_tail && required_prefix_guard.is_none())
        .then(|| lower_reverse_class_presence(&format_ident!("reverse_count"), cx))
        .flatten();
    quote! {
        mod reverse_count {
            const NCAPS: usize = #ncaps;
            type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            #(#funcs)*

            #[inline]
            pub fn is_match(bytes: &[u8]) -> bool {
                #scratch
                #invocation_init
                #reverse(bytes, &mut scratch, bytes.len()).is_some()
            }
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #length_gate
            #end_class_count_guard
            #required_prefix_guard
            #class_presence
            usize::from(reverse_count::is_match(bytes))
        }
    }
}

pub(super) fn lower_folded_boundary_pair(
    literal: &str,
    start: BoundaryKind,
    end: BoundaryKind,
    cx: &RegexCountContext<'_>,
) -> Option<TokenStream> {
    if !literal.is_ascii() || literal.len() != 2 {
        return None;
    }
    let first = literal.as_bytes()[0];
    if !first.is_ascii_alphanumeric() && first != b'_' {
        return None;
    }
    let first = case_variants(char::from(first)).collect::<Vec<_>>();
    if first.iter().any(|character| !character.is_ascii()) {
        return None;
    }
    let tail = case_variants(char::from(literal.as_bytes()[1])).collect::<Vec<_>>();
    if first.len() != 1 && tail.iter().all(char::is_ascii) {
        return None;
    }
    Some(emit_folded_boundary_pair(
        literal, &first, &tail, start, end, cx,
    ))
}

pub(super) fn emit_folded_boundary_pair(
    literal: &str,
    first: &[char],
    tail: &[char],
    start: BoundaryKind,
    end: BoundaryKind,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let first_len = Literal::usize_unsuffixed(first.len());
    let first_values = first
        .iter()
        .map(|character| Literal::character(*character))
        .collect::<Vec<_>>();
    let first_byte = Literal::u8_unsuffixed(literal.as_bytes()[0]);
    let second_byte = Literal::u8_unsuffixed(literal.as_bytes()[1]);
    let unicode_tail = tail.iter().any(|character| !character.is_ascii());
    let tails = tail.iter().map(|character| {
        let mut buffer = [0; 4];
        let needle = Literal::byte_string(character.encode_utf8(&mut buffer).as_bytes());
        let width = Literal::usize_unsuffixed(character.len_utf8());
        quote! {
            if tail.starts_with(#needle) {
                break 'matched_tail start + 1 + #width;
            }
        }
    });
    let rt = &cx.opts.runtime_path;
    let start_boundary = boundary_test(start, &quote! { bytes }, &quote! { start }, rt);
    let end_boundary = boundary_test(end, &quote! { bytes }, &quote! { end }, rt);
    let candidate = quote! {
        #rt::find_byte_set(bytes, from, FOLDED_PAIR_STARTS).and_then(|at| {
            if bytes.get(at + 1).is_some_and(|&byte| {
                byte.eq_ignore_ascii_case(&#second_byte) || (#unicode_tail && !byte.is_ascii())
            }) {
                ::core::option::Option::Some(at)
            } else {
                #rt::find_folded_ascii_pair::<#first_byte, #second_byte, #unicode_tail>(bytes, at + 1)
            }
        })
    };
    let candidate = if boundary_rejects_word_runs(start) {
        quote! {
            #rt::skip_word_run_candidates(bytes, from, true, |bytes, from| {
                #candidate
            })
        }
    } else {
        candidate
    };
    quote! {
        const FOLDED_PAIR_STARTS: &[u8; #first_len] = &[#(#first_values as u8),*];
        #[inline(never)]
        fn count_folded_boundary_pair_nonempty(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut from = 0usize;
            'candidates: while let ::core::option::Option::Some(start) = #candidate {
                let tail = &bytes[start + 1..];
                let end = 'matched_tail: {
                    #(#tails)*
                    from = start + 1;
                    continue 'candidates;
                };
                if #start_boundary && #end_boundary {
                    count += 1;
                    from = end;
                } else {
                    from = start + 1;
                }
            }
            count
        }

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            if bytes.len() < 2 {
                return 0;
            }
            count_folded_boundary_pair_nonempty(bytes)
        }
    }
}

pub(super) fn lower_boundary_literal(
    plan: BoundaryLiteralCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let opts = cx.opts;
    let rt = &cx.opts.runtime_path;
    let utf8_lit = !cx.opts.bytes;
    let memo_decl = cx.memo_decl;
    let entry_arg = cx.entry_arg;
    match plan {
        BoundaryLiteralCount::EndOnly { end, literals } => {
            let minimum_len = literals
                .iter()
                .map(String::len)
                .min()
                .expect("terminal-boundary literals are nonempty");
            let minimum_len = Literal::usize_unsuffixed(minimum_len);
            let mut endings = literals
                .iter()
                .map(|literal| literal.as_bytes()[literal.len() - 1])
                .collect::<Vec<_>>();
            endings.sort_unstable();
            endings.dedup();
            let endings = endings.iter().map(|byte| Literal::u8_unsuffixed(*byte));
            let short_guard = cx.required_count_guard;
            let lookbehind = literals
                .iter()
                .map(String::len)
                .max()
                .expect("terminal-boundary literals are nonempty")
                - 1;
            let lookbehind = Literal::usize_unsuffixed(lookbehind);
            let constructor = if literals.len() == 2 {
                quote! { #rt::LiteralSet::new }
            } else {
                quote! { #rt::LiteralSet::new_nfa }
            };
            let values = literals.iter().map(|literal| Literal::string(literal));
            let literal_bytes = literals
                .iter()
                .map(|literal| Literal::byte_string(literal.as_bytes()));
            let end_boundary = boundary_test(end, &quote! { bytes }, &quote! { end }, rt);
            let run_boundary = boundary_test(end, &quote! { bytes }, &quote! { word_end }, rt);
            let paired_prefix = (literals.len() == 3).then(|| {
                let probes = literals
                    .iter()
                    .map(|literal| {
                        literal
                            .as_bytes()
                            .windows(2)
                            .take(2)
                            .enumerate()
                            .min_by_key(|(_, pair)| byte_rank(pair[0]))
                            .expect("terminal-boundary literals have at least three bytes")
                    })
                    .collect::<Vec<_>>();
                let first = probes
                    .iter()
                    .map(|(_, pair)| Literal::u8_unsuffixed(pair[0]));
                let second = probes
                    .iter()
                    .map(|(_, pair)| Literal::u8_unsuffixed(pair[1]));
                let offsets = probes
                    .iter()
                    .map(|(offset, _)| Literal::usize_unsuffixed(*offset));
                let lookbehind = Literal::usize_unsuffixed(
                    probes.iter().map(|(offset, _)| *offset).max().unwrap(),
                );
                quote! {
                    #[inline(never)]
                    fn first_terminal_keyword(bytes: &[u8]) -> Option<usize> {
                        static PREFIXES: #rt::OnceLock<#rt::FixedByteSetScanner<3>> =
                            #rt::OnceLock::new();
                        let set = PREFIXES.get_or_init(|| {
                            #rt::FixedByteSetScanner::new_with_required_seconds(
                                [#(#first),*], [#(#second),*],
                            )
                        });
                        let mut matches = set.matches(bytes);
                        while let Some((base, mut mask)) = matches.next_window() {
                            while mask != 0 {
                                let start = base + mask.trailing_zeros() as usize;
                                if END_BOUNDARY_LITERAL_BYTES.iter().zip([#(#offsets),*])
                                    .any(|(literal, offset)| start.checked_sub(offset)
                                        .is_some_and(|start| bytes[start..].starts_with(literal)))
                                {
                                    return Some(start.saturating_sub(#lookbehind));
                                }
                                mask &= mask - 1;
                            }
                        }
                        None
                    }
                }
            });
            let initial_from = if paired_prefix.is_some() {
                quote! {
                    let Some(from) = first_terminal_keyword(bytes) else {
                        return 0;
                    };
                }
            } else {
                quote! { let from = ending.saturating_sub(#lookbehind); }
            };
            let sparse_tail = (literals.len() == 2).then(|| {
                quote! {
                    if set.find_pattern(bytes, start + 1).is_none() {
                        for literal in END_BOUNDARY_LITERAL_BYTES {
                            let end = start + literal.len();
                            if bytes[start..].starts_with(literal) && #end_boundary {
                                count += 1;
                                break;
                            }
                        }
                        break;
                    }
                }
            });
            let start_binding = if sparse_tail.is_some() {
                quote! { start }
            } else {
                quote! { _ }
            };
            let ending_binding = if paired_prefix.is_some() {
                quote! { _ }
            } else {
                quote! { ending }
            };
            quote! {
                static END_BOUNDARY_LITERALS: #rt::OnceLock<#rt::LiteralSet> =
                    #rt::OnceLock::new();
                static END_BOUNDARY_LITERAL_BYTES: &[&[u8]] = &[#(#literal_bytes),*];
                #paired_prefix

                #[inline(never)]
                fn count_terminal_keyword_literals(
                    bytes: &[u8],
                    set: &#rt::LiteralSet,
                    mut from: usize,
                ) -> usize {
                    let mut count = 0usize;
                    while let ::core::option::Option::Some((#start_binding, end, _)) =
                        set.find_pattern(bytes, from)
                    {
                        if #end_boundary {
                            count += 1;
                            from = end;
                            continue;
                        }
                        #sparse_tail
                        let word_end = #rt::find_ascii_word_end(bytes, end);
                        if word_end > end
                            && #run_boundary
                            && END_BOUNDARY_LITERAL_BYTES
                                .iter()
                                .any(|literal| bytes[from..word_end].ends_with(literal))
                        {
                            count += 1;
                        }
                        from = word_end;
                    }
                    count
                }

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    if bytes.len() <= 256 {
                        #short_guard
                        return #rt::count_spans(bytes, true, MIN_LEN, |bytes, from| {
                            run_from(bytes, from).map(|(start, end, _)| (start, end))
                        });
                    }
                    if bytes.len() < #minimum_len {
                        return 0;
                    }
                    let ::core::option::Option::Some(#ending_binding) =
                        #rt::find_byte_set(bytes, 0, &[#(#endings),*])
                    else {
                        return 0;
                    };
                    #initial_from
                    let set = END_BOUNDARY_LITERALS.get_or_init(|| {
                        #constructor(&[#(#values),*], false)
                    });
                    count_terminal_keyword_literals(bytes, set, from)
                }
            }
        }
        BoundaryLiteralCount::Exact {
            start,
            end,
            literals,
            ci,
        } => {
            if ci
                && !opts.bytes
                && opts.forced_backend.is_none()
                && opts.forced_operation.is_none()
                && start == crate::ast::BoundaryKind::Boundary
                && end == crate::ast::BoundaryKind::Boundary
                && let Some(body) = lower_folded_boundary_suffix(&literals, cx)
            {
                return body;
            }
            let literal_values = literals.iter().map(|literal| Literal::string(literal));
            let folded_literal_values = literals.iter().map(|literal| Literal::string(literal));
            let literal_bytes = literals
                .iter()
                .map(|literal| Literal::byte_string(&literal_needle(opts.bytes, literal)));
            let start_boundary =
                boundary_test(start, &quote! { haystack }, &quote! { position }, rt);
            let end_boundary = boundary_test(end, &quote! { haystack }, &quote! { position }, rt);
            let word_start = boundary_rejects_word_runs(start);
            if ci {
                quote! {
                    static BOUNDARY_LITERALS: #rt::OnceLock<#rt::FoldedBoundaryLiteralSet> =
                        #rt::OnceLock::new();

                    #[inline]
                    pub fn count(bytes: &[u8]) -> usize {
                        let set = BOUNDARY_LITERALS.get_or_init(|| {
                            #rt::FoldedBoundaryLiteralSet::new(
                                &[#(#folded_literal_values),*]
                            )
                        });
                        #rt::count_stable_folded_boundary_literals(
                            bytes,
                            set,
                            (|haystack, position| #start_boundary)
                                as fn(&[u8], usize) -> bool,
                            #word_start,
                            (|haystack, position| #end_boundary)
                                as fn(&[u8], usize) -> bool,
                            #utf8_lit,
                        )
                    }
                }
            } else {
                let stable_word_boundaries = start == end
                    && matches!(
                        start,
                        crate::ast::BoundaryKind::Boundary
                            | crate::ast::BoundaryKind::EcmaBoundary
                            | crate::ast::BoundaryKind::PythonBoundary
                            | crate::ast::BoundaryKind::DotNetBoundary
                            | crate::ast::BoundaryKind::JavaBoundary
                    )
                    || matches!(
                        (start, end),
                        (
                            crate::ast::BoundaryKind::WordStart,
                            crate::ast::BoundaryKind::WordEnd
                        ) | (
                            crate::ast::BoundaryKind::AsciiWordStart,
                            crate::ast::BoundaryKind::AsciiWordEnd
                        )
                    );
                let stable_words = literals.len() >= 8
                    && stable_word_boundaries
                    && literals.iter().all(|literal| {
                        literal.len() >= 3
                            && literal
                                .bytes()
                                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
                    });
                if stable_words {
                    quote! {
                        static BOUNDARY_LITERALS:
                            #rt::OnceLock<#rt::StableBoundaryLiteralSet> =
                            #rt::OnceLock::new();
                        static LITERALS: &[&[u8]] = &[#(#literal_bytes),*];

                        #[inline]
                        pub fn count(bytes: &[u8]) -> usize {
                            let set = BOUNDARY_LITERALS.get_or_init(|| {
                                #rt::StableBoundaryLiteralSet::new(
                                    &[#(#literal_values),*]
                                )
                            });
                            #rt::count_stable_boundary_literals(
                                bytes,
                                set,
                                LITERALS,
                                (|haystack, position| #start_boundary)
                                    as fn(&[u8], usize) -> bool,
                                (|haystack, position| #end_boundary)
                                    as fn(&[u8], usize) -> bool,
                                #utf8_lit,
                            )
                        }
                    }
                } else {
                    quote! {
                        static BOUNDARY_LITERALS: #rt::OnceLock<#rt::LiteralSet> =
                            #rt::OnceLock::new();
                        static LITERALS: &[&[u8]] = &[#(#literal_bytes),*];

                        #[inline]
                        pub fn count(bytes: &[u8]) -> usize {
                            let set = BOUNDARY_LITERALS.get_or_init(|| {
                                #rt::LiteralSet::new(&[#(#literal_values),*], false)
                            });
                            #rt::count_boundary_literals(
                                bytes,
                                set,
                                LITERALS,
                                (|haystack, position| #start_boundary)
                                    as fn(&[u8], usize) -> bool,
                                #word_start,
                                (|haystack, position| #end_boundary)
                                    as fn(&[u8], usize) -> bool,
                                #utf8_lit,
                            )
                        }
                    }
                }
            }
        }
        BoundaryLiteralCount::Verified {
            start: start_boundary,
            literals,
            ci,
        } => {
            let invocation_decl = cx
                .emitter
                .invocation_start
                .map(|_| quote! { let mut invocation_start = 0; });
            let invocation_advance = cx
                .emitter
                .invocation_start
                .map(|_| quote! { invocation_start = end; });
            let literal_values = literals.iter().map(|literal| Literal::string(literal));
            let literal_values2 = literals.iter().map(|literal| Literal::string(literal));
            let ci_teddy_ok =
                (1..=8).contains(&literals.len()) && literals.iter().all(|s| s.len() >= 3);
            let (set_ty, set_new) = if ci_teddy_ok {
                (
                    quote! { #rt::CiTeddy },
                    quote! {
                        #rt::CiTeddy::new(&[#(#literal_values),*])
                            .expect("ci-teddy buildable")
                    },
                )
            } else if ci {
                (
                    quote! { #rt::CiLiteralSet },
                    quote! { #rt::CiLiteralSet::new(&[#(#literal_values2),*]) },
                )
            } else {
                (
                    quote! { #rt::LiteralSet },
                    quote! { #rt::LiteralSet::new(&[#(#literal_values2),*], false) },
                )
            };
            let at_start_boundary =
                boundary_test(start_boundary, &quote! { bytes }, &quote! { start }, rt);
            let at_next_boundary =
                boundary_test(start_boundary, &quote! { bytes }, &quote! { next }, rt);
            let skip_word_run = boundary_rejects_word_runs(start_boundary)
                .then(|| quote! { next = next.max(#rt::ascii_word_run_end(bytes, start)); });
            quote! {
                static BOUNDARY_LITERALS: #rt::OnceLock<#set_ty> = #rt::OnceLock::new();

                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    let set = BOUNDARY_LITERALS.get_or_init(|| #set_new);
                    #memo_decl
                    #invocation_decl
                    let mut count = 0;
                    let mut from = 0;
                    while let ::core::option::Option::Some((start, _)) = set.find(bytes, from) {
                        if !(#at_start_boundary) {
                            let mut next = if #utf8_lit {
                                start + #rt::decode_char(bytes, start).1
                            } else {
                                start + 1
                            };
                            #skip_word_run
                            while next < bytes.len() && !(#at_next_boundary) {
                                next += if #utf8_lit {
                                    #rt::decode_char(bytes, next).1
                                } else {
                                    1
                                };
                            }
                            from = next;
                            continue;
                        }
                        let mut caps: Caps = [::core::option::Option::None; NCAPS];
                        if let ::core::option::Option::Some(end) =
                            (#entry_arg)(bytes, &mut caps, start)
                        {
                            count += 1;
                            from = end;
                            #invocation_advance
                        } else {
                            from = if #utf8_lit {
                                start + #rt::decode_char(bytes, start).1
                            } else {
                                start + 1
                            };
                        }
                    }
                    count
                }
            }
        }
    }
}

pub(super) fn lower_token_alternation(
    plan: TokenAlternationCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let run_excluded = plan.run_excluded.iter();
    let run_excluded_len = plan.run_excluded.len();
    let quote_delimiters = plan.quote_delimiters.iter();
    let quote_delimiters_len = plan.quote_delimiters.len();
    let escape = plan.escape;
    let escaped_forbidden = plan.escaped_forbidden;
    quote! {
        static TOKEN_RUN_EXCLUDED: [u8; #run_excluded_len] =
            [#(#run_excluded),*];
        static TOKEN_QUOTE_DELIMITERS: [u8; #quote_delimiters_len] =
            [#(#quote_delimiters),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            #rt::count_token_alternation(
                bytes,
                &TOKEN_RUN_EXCLUDED,
                &TOKEN_QUOTE_DELIMITERS,
                #escape,
                #escaped_forbidden,
            )
        }
    }
}

pub(super) fn lower_finite_keyword_phrase(
    plan: FiniteKeywordPhraseCount,
    cx: &RegexCountContext<'_>,
) -> TokenStream {
    let rt = &cx.opts.runtime_path;
    let first_strings = plan
        .first
        .iter()
        .map(|literal| Literal::string(literal))
        .collect::<Vec<_>>();
    let first_bytes = plan
        .first
        .iter()
        .map(|literal| Literal::byte_string(literal.as_bytes()))
        .collect::<Vec<_>>();
    let mut first_leads = plan
        .first
        .iter()
        .map(|literal| literal.as_bytes()[0])
        .collect::<Vec<_>>();
    first_leads.sort_unstable();
    first_leads.dedup();
    if first_leads.len() > 3 {
        first_leads.clear();
    }
    let direct_first = !first_leads.is_empty();
    let first_leads_len = Literal::usize_unsuffixed(first_leads.len());
    let first_leads = first_leads.iter().map(|byte| Literal::u8_unsuffixed(*byte));
    let optional = plan
        .optional
        .iter()
        .map(|literal| Literal::byte_string(literal.as_bytes()));
    let middle = plan
        .middle
        .iter()
        .map(|literal| Literal::byte_string(literal.as_bytes()));
    let (final_literal, final_class_mask) = match &plan.final_atom {
        FiniteKeywordPhraseFinal::Literal(literal) => (
            Literal::byte_string(literal.as_bytes()),
            Literal::u128_unsuffixed(0),
        ),
        FiniteKeywordPhraseFinal::AsciiClass(mask) => {
            (Literal::byte_string(b""), Literal::u128_unsuffixed(*mask))
        }
    };
    let boundary = plan.boundary.map_or_else(
        || quote! { true },
        |kind| boundary_test(kind, &quote! { bytes }, &quote! { start }, rt),
    );
    let whitespace = match plan.whitespace {
        Builtin::Space => quote! { #rt::is_space(character) },
        Builtin::PythonSpace => quote! { #rt::is_space_python(character) },
        Builtin::AsciiSpace => {
            quote! { ::core::matches!(character, ' ' | '\t' | '\n' | '\r' | '\u{0B}' | '\u{0C}') }
        }
        _ => unreachable!("finite phrase recognizer accepts only whitespace builtins"),
    };
    quote! {
        static FINITE_KEYWORD_FINDER: #rt::OnceLock<#rt::LiteralSet> =
            #rt::OnceLock::new();
        static FINITE_KEYWORD_FIRST: &[&[u8]] = &[#(#first_bytes),*];
        static FINITE_KEYWORD_FIRST_BYTES: [u8; #first_leads_len] =
            [#(#first_leads),*];
        static FINITE_KEYWORD_OPTIONAL: &[&[u8]] = &[#(#optional),*];
        static FINITE_KEYWORD_MIDDLE: &[&[u8]] = &[#(#middle),*];

        #[inline]
        pub fn count(bytes: &[u8]) -> usize {
            let finder = if #direct_first {
                None
            } else {
                Some(FINITE_KEYWORD_FINDER
                    .get_or_init(|| #rt::LiteralSet::new(&[#(#first_strings),*], false)))
            };
            #rt::count_finite_keyword_phrases(
                bytes,
                finder,
                FINITE_KEYWORD_FIRST,
                &FINITE_KEYWORD_FIRST_BYTES,
                FINITE_KEYWORD_OPTIONAL,
                FINITE_KEYWORD_MIDDLE,
                #final_literal,
                #final_class_mask,
                |bytes, start| #boundary,
                |character| #whitespace,
            )
        }
    }
}

pub(super) fn keyword_phrase_follow_class(plan: &BranchKeywordPhraseCount) -> Option<(u128, bool)> {
    if plan.first_case_insensitive
        || plan.first.iter().any(|literal| {
            plan.first
                .iter()
                .any(|other| other != literal && other.starts_with(literal.as_str()))
        })
    {
        return None;
    }
    let mut mask = 0u128;
    let mut include_high = false;
    for branch in &plan.branches {
        let mut required = false;
        for piece in branch.pieces.iter().skip(1) {
            let min = match piece {
                KeywordPhrasePiecePlan::Literals {
                    values,
                    case_insensitive: false,
                } => {
                    let mut nullable = false;
                    for literal in values {
                        let Some(first) = literal.chars().next() else {
                            nullable = true;
                            continue;
                        };
                        if first.is_ascii() {
                            mask |= 1u128 << first as u32;
                        } else {
                            include_high = true;
                        }
                    }
                    u32::from(!nullable)
                }
                KeywordPhrasePiecePlan::Literals {
                    case_insensitive: true,
                    ..
                } => return None,
                KeywordPhrasePiecePlan::Whitespace { min } => {
                    for byte in b" \t\r\n\x0b\x0c" {
                        mask |= 1u128 << byte;
                    }
                    match plan.whitespace.as_ref()? {
                        Builtin::Space => include_high = true,
                        Builtin::PythonSpace => {
                            include_high = true;
                            mask |= 0xfu128 << 28;
                        }
                        Builtin::AsciiSpace => {}
                        _ => return None,
                    }
                    *min
                }
                KeywordPhrasePiecePlan::ClassRun { min, .. } => {
                    let class = plan.class.as_ref()?;
                    for byte in 0u8..=127 {
                        let matches = match class {
                            SingleUnit::One(expected) => byte as char == *expected,
                            SingleUnit::Notone(excluded) => byte as char != *excluded,
                            SingleUnit::Set(class) => class.contains(byte as char),
                        };
                        mask |= u128::from(matches) << byte;
                    }
                    include_high |= match class {
                        SingleUnit::One(character) => !character.is_ascii(),
                        SingleUnit::Notone(_) => true,
                        SingleUnit::Set(class) => !class_matches_no_non_ascii(class),
                    };
                    *min
                }
            };
            if min > 0 {
                required = true;
                break;
            }
        }
        if !required {
            return None;
        }
    }
    Some((mask, include_high))
}
