//! Emitting a compiled Pike-VM program as a matcher (P8).
//!
//! The program is built in [`crate::dfa::pike`]; this turns it into the module
//! a generated matcher expects, with the same `run_from` signature
//! [`super::dfa`] and every other shape produce, so `impl_regex!` does not need
//! to know which engine it is wrapping -- `find_iter`, `count`, `replace` and
//! friends come from that one shared macro rather than from anything emitted
//! here.
//!
//! # Two programs, two lowerings
//!
//! A pattern with no capture groups is lowered from the capture-erased
//! program and its `run_from` reports the whole match alone, exactly as
//! [`super::dfa`]'s does. A pattern *with* groups is lowered from the tagged
//! program [`crate::dfa::pike::compile_tagged`] builds, and its `run_from`
//! publishes every group directly out of the slot vector the search
//! maintains. There is no third shape and no span-then-replay wrapper: the
//! whole point of the tagged form is that an ambiguous regular expression --
//! which the one-pass tier declines by construction -- still has a bounded
//! backend for `captures`, `replace` and `split`.
//!
//! A small capture-erased program is emitted as direct state dispatch:
//! instruction tags, byte ranges, split targets, and look conditions become
//! literal branches in the generated loop, and its bounded work arrays are
//! fixed-size stack values. Small tagged programs use the same strategy with
//! fixed-size capture-history arenas. Larger programs use heap-backed work
//! buffers, but their instructions are also compiled into Rust branches.
//!
//! # Why this is reachable only through forcing today
//!
//! Every other tier this emitter selects has run against the differential
//! oracle for years. This one has not: its correctness has been established by
//! hand-tracing the algorithm against `regex` on a fixed set of shapes (see
//! `crate::dfa::pike`'s and `crate::nfa_search`'s own tests), not by running
//! the fuzz corpus, because the environment this was built in cannot run a
//! test suite. So [`super::EmitContext::forced_backend`] is the *ordinary*
//! way this module is reached. The one exception is the safety floor in
//! `crate::emit::regex`: a pattern whose only other lowering is a
//! continuation-passing search with no proven work bound is routed here
//! instead, because an unproven bound is worse than an unproven constant
//! factor (P14).

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::CaptureLayout;
use super::count::acceleration::CountAcceleration;
use super::generated_attr::{default_derives, default_doc, describe_pattern, generated_code_attr};
use super::plan::{PlanBackend, SHORT_BAND_MAX_LEN};
use super::regex::{
    EmitContext, RegexImplShape, capture_names_array, emit_name_index, emit_push_type,
    emit_regex_impl, emit_required_literal_guard_unbounded, nfa_class_run_entry_points,
    nfa_class_run_span_shortcut, nfa_deterministic_repetition_span,
    nfa_nullable_prefix_count_shortcut,
};
use crate::ast::{BoundaryKind, Node};
use crate::dfa::pike::{PikeInst, PikeProgram};
use crate::dfa::{CompiledDfa, Look};
use crate::dialect::Dialect;
use std::mem;

/// The largest capture-erased program using stack-backed work buffers.
const DIRECT_STATE_THRESHOLD: usize = 12;

/// The largest tagged program using stack-backed capture histories.
const DIRECT_TAGGED_STATE_THRESHOLD: usize = 12;

/// Entries reserved up front by a heap-backed work list, so a walk that ends
/// early never pays to allocate the full program width.
const HEAP_LIST_RESERVE: usize = 32;

const LARGE_STATE_THRESHOLD: usize = 256;

/// Count bodies selected independently, or the generic span counter's guard.
pub(super) enum NfaCount<'a> {
    Default,
    Guarded(&'a TokenStream, Option<&'a TokenStream>),
    Selected(&'a TokenStream),
    SpanSelected(&'a TokenStream),
}

impl NfaCount<'_> {
    pub(super) fn allows_ascii_count(&self) -> bool {
        match self {
            Self::Default | Self::Guarded(_, _) => true,
            Self::Selected(tokens) | Self::SpanSelected(tokens) => tokens.is_empty(),
        }
    }
}

pub(super) fn ascii_count_dfa<'a>(
    root: &Node,
    _program: &PikeProgram,
    opts: &'a EmitContext,
) -> Option<&'a CompiledDfa> {
    if !opts.heuristics
        || !opts.specialized_count
        || opts.bytes
        || (opts.forced_backend.is_some() && !opts.internal_span_fallback)
        || opts.forced_operation.is_some()
        || super::prefilter::has_positional_class_span(root, opts)
        || super::regex::class_run_alternative(root, opts).is_some()
    {
        return None;
    }
    opts.programs.ascii_dfa()
}

pub(super) fn ascii_lazy_count_program<'a>(
    root: &Node,
    program: &PikeProgram,
    opts: &'a EmitContext,
) -> Option<&'a crate::dfa::LazyDirProgram> {
    if program.insts.len() <= DIRECT_STATE_THRESHOLD
        || crate::reduce::min_length(root) == 0
        || !opts.heuristics
        || !opts.specialized_count
        || opts.bytes
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || super::prefilter::has_positional_class_span(root, opts)
        || super::regex::class_run_alternative(root, opts).is_some()
        || has_literal_entry_scan(root, program, opts)
    {
        return None;
    }
    opts.programs.ascii_lazy_forward()
}

pub(super) fn utf8_lazy_count_program<'a>(
    root: &Node,
    program: &PikeProgram,
    opts: &'a EmitContext,
) -> Option<&'a crate::dfa::LazyDirProgram> {
    if crate::reduce::min_length(root) == 0
        || !opts.heuristics
        || !opts.specialized_count
        || opts.bytes
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || super::prefilter::has_positional_class_span(root, opts)
        || super::regex::class_run_alternative(root, opts).is_some()
        || has_literal_entry_scan(root, program, opts)
    {
        return None;
    }
    opts.programs.lazy_forward()
}

pub(super) fn emit_span_counter(
    root: &Node,
    program: &PikeProgram,
    opts: &EmitContext,
) -> TokenStream {
    let seed_scan = emit_seed_candidate_scan(root, program, opts);
    let compact = compact_byte_prefixes(program);
    let program = compact.as_ref().unwrap_or(program);
    let reachable = program.compact_reachable();
    let program = reachable.as_ref().unwrap_or(program);
    let walk = emit_pike_direct_walk(program, opts, seed_scan.as_ref());
    let rt = &opts.runtime_path;
    let utf8 = !opts.bytes;
    let search = if program.insts.len() > DIRECT_STATE_THRESHOLD {
        let (workspace_ty, workspace_args) = native_span_workspace_spec(program, rt);
        quote! {
            if bytes.len() < super::MIN_LEN {
                return 0;
            }
            #workspace_ty::with_reused(#workspace_args, |workspace| {
                #rt::count_spans(bytes, #utf8, super::MIN_LEN, |bytes, from| {
                    direct_find_span_with_workspace(bytes, from, workspace)
                })
            })
        }
    } else {
        quote! {
            #rt::count_spans(bytes, #utf8, super::MIN_LEN, direct_find_span)
        }
    };
    quote! {
        mod count_unicode_fallback {
            #walk
            pub(super) fn count(bytes: &[u8]) -> usize {
                #search
            }
        }
    }
}

/// Emit a matcher whose search is a Pike-VM walk over `program`.
///
/// `program` must be the tagged form whenever `opts.capture_count` is
/// non-zero: a capture-erased program has no `Save` instructions to fill the
/// slots this emits reads of, so the generated `captures` would report every
/// group as absent rather than as unmatched. `RegexBuilder::analyze` is what
/// upholds that, by compiling the tagged form exactly when the pattern
/// declares groups.
///
/// `NfaCount::Selected` holds a `pub fn count(bytes: &[u8]) -> usize` body that
/// [`super::regex::emit_regex_selected`]'s own count portfolio already chose
/// for this pattern independently of which primary search backend wins --
/// counting never needs a start position or captures, so its winner stays
/// valid whichever program answers `run_from`. Reusing it here (P14's
/// bounded-floor reroute and its banded admission both pass one) is what
/// keeps flooring or banding the *primary* matcher from silently discarding
/// an already-selected, possibly heavily specialized count kernel in favor of
/// the generic derivation over `run_from`. With no specialized body, tagged
/// programs count whole spans without maintaining capture histories.
/// `NfaCount::Guarded` retains a whole-haystack rejection before that counter.
/// `NfaCount::SpanSelected` retains a selected kernel and supplies its
/// span-only `run_span_from` confirmation entry.
pub(super) fn emit_nfa(
    root: &Node,
    program: &PikeProgram,
    opts: &EmitContext,
    required_literals: Option<&[String]>,
    count: NfaCount<'_>,
    exclusive_prefix: Option<super::regex::ExclusiveEndPrefix>,
    required_pair: Option<[u8; 2]>,
) -> TokenStream {
    let compact_program = compact_byte_prefixes(program);
    let program = compact_program.as_ref().unwrap_or(program);
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let positional_defs = super::prefilter::positional_class_span(root, opts);
    let positional_span = positional_defs.is_some();
    let delimited_span = (opts.heuristics
        && opts.forced_backend.is_none()
        && opts.capture_count == 0
        && !opts.right_to_left)
        .then(|| super::analysis::simple_delimited_bytes(root))
        .flatten()
        .map(|(openings, closings)| {
            quote! {
                #[inline]
                fn delimited_find_span(
                    bytes: &[u8],
                    from: usize,
                ) -> ::core::option::Option<(usize, usize)> {
                    let start = #rt::scan_to(bytes, from, &[#(#openings),*]);
                    if start == bytes.len() {
                        return ::core::option::Option::None;
                    }
                    let closing = #rt::scan_to(bytes, start + 1, &[#(#closings),*]);
                    (closing < bytes.len()).then_some((start, closing + 1))
                }
            }
        });

    let direct_looks = program.insts.iter().all(|inst| {
        !matches!(
            inst,
            PikeInst::Look {
                look: Look::StartLineAny { .. }
                    | Look::EndLineAny { .. }
                    | Look::EndZ
                    | Look::EndZAny(_),
                ..
            }
        )
    });
    let direct_erased =
        opts.capture_count == 0 && direct_looks && program.insts.len() <= DIRECT_STATE_THRESHOLD;
    let direct_tagged = opts.capture_count != 0
        && direct_looks
        && program.insts.len() <= DIRECT_TAGGED_STATE_THRESHOLD;
    let mut entry_scan = if direct_erased || direct_tagged {
        TokenStream::new()
    } else {
        emit_entry_start_scan(program, rt)
    };
    let deterministic_span = nfa_deterministic_repetition_span(root, opts);
    let class_entry_points = nfa_class_run_entry_points(root, opts);
    let span_shortcut = nfa_class_run_span_shortcut(root, opts)
        .or_else(|| nfa_nullable_prefix_count_shortcut(root, opts));
    let seed_scan = emit_seed_candidate_scan(root, program, opts);
    let seed_scan = seed_scan.as_ref();
    let mut program_defs = if direct_erased {
        emit_pike_direct_walk(program, opts, seed_scan)
    } else if direct_tagged {
        emit_pike_direct_tagged_walk(program, opts, slot_count(program, opts), seed_scan)
    } else if let Some(span) = deterministic_span.as_ref() {
        emit_native_pike_with_span(program, opts, Some(span), seed_scan)
    } else {
        emit_native_pike(program, opts, span_shortcut.as_ref(), seed_scan)
    };
    program_defs.extend(positional_defs);
    let mut literal_entry = false;
    let mut literal_entry_needle: Option<Vec<u8>> = None;
    let mut prefix_entry = false;
    if opts.heuristics && !opts.right_to_left && !positional_span {
        let mut emitter = super::Emitter::new(
            rt.clone(),
            super::Dir::Forward,
            opts.capture_count as usize + 1,
        );
        emitter.bytes = opts.bytes;
        if let Some(scan) = super::prefilter::positional_class_literal_scan(&mut emitter, root, rt)
        {
            let (defs, prep, body) = (scan.defs, scan.prep, scan.body);
            let funcs = emitter.funcs;
            program_defs.extend(quote! {
                #defs
                #(#funcs)*
                #[inline]
                fn positional_start(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                    #prep
                    #body
                }
            });
            entry_scan = quote! { let from = positional_start(bytes, from)?; };
        } else if !direct_erased
            && !direct_tagged
            && delimited_span.is_none()
            && deterministic_span.is_none()
            && class_entry_points.is_none()
            && span_shortcut.is_none()
        {
            if let Some((defs, scan)) =
                emit_literal_entry_start_scan(root, program, opts, seed_scan, &entry_scan)
            {
                program_defs.extend(defs);
                entry_scan = scan;
                literal_entry = true;
                if let super::analysis::StartOpt::Literal(literal) =
                    super::analysis::compute_start_opt(root, opts.bytes)
                {
                    literal_entry_needle = Some(super::analysis::literal_needle(
                        opts.bytes,
                        &literal.iter().collect::<String>(),
                    ));
                }
            } else if let Some((defs, scan)) =
                emit_prefix_entry_start_scan(program, opts, &entry_scan)
            {
                program_defs.extend(defs);
                entry_scan = scan;
                prefix_entry = true;
            }
        }
    }

    // An empty selected body behaves like the default counter.
    let specialized_count = match count {
        _ if positional_span => None,
        NfaCount::Selected(tokens) | NfaCount::SpanSelected(tokens) if !tokens.is_empty() => {
            Some(tokens)
        }
        _ => None,
    };
    let wrap_count_guard = |tokens: &TokenStream| -> Option<TokenStream> {
        if tokens.is_empty() {
            return None;
        }
        if literal_entry {
            let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
            Some(quote! {
                if bytes.len() > #short_max {
                    #tokens
                }
            })
        } else {
            Some(tokens.clone())
        }
    };
    let (count_guard, erased_count_guard) = match count {
        NfaCount::Guarded(tokens, without_entry_literal) => {
            let full = wrap_count_guard(tokens);
            let erased = if (literal_entry_needle.is_some() || seed_scan.is_some())
                && let Some(trimmed) = without_entry_literal
            {
                wrap_count_guard(trimmed)
            } else {
                full.clone()
            };
            (full, erased)
        }
        _ => (None, None),
    };
    let (count_guard, erased_count_guard) = if specialized_count.is_none()
        && let Some(suffix_guard) = super::regex::emit_required_class_suffix_guard(root, opts)
    {
        (
            Some(quote! {
                #count_guard
                #suffix_guard
            }),
            Some(quote! {
                #erased_count_guard
                #suffix_guard
            }),
        )
    } else {
        (count_guard, erased_count_guard)
    };
    let erased_count = specialized_count.is_none()
        && (deterministic_span.is_some()
            || opts.capture_count != 0
            || matches!(count, NfaCount::Guarded(_, _))
            || count_guard.is_some()
            || positional_span);
    let span_selected = matches!(count, NfaCount::SpanSelected(_));
    if direct_tagged {
        program_defs.extend(emit_pike_direct_walk(program, opts, seed_scan));
    }
    let name_index_fn = emit_name_index(&opts.capture_names);
    let epsilon = initial_epsilon_conditions(program, rt);
    let operation_entries = epsilon
        .as_ref()
        .filter(|_| class_entry_points.is_none())
        .map(|(accept, _)| {
            quote! {
                #[inline]
                pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                    assert!(from <= bytes.len(), "search start past the end of the haystack");
                    let pos = from;
                    (#accept) || run_span_from(bytes, from).is_some()
                }

                #[inline]
                pub fn run_find_from(
                    bytes: &[u8],
                    from: usize,
                ) -> ::core::option::Option<(usize, usize, Caps)> {
                    run_span_from(bytes, from)
                        .map(|(s, e)| (s, e, [::core::option::Option::None; NCAPS]))
                }

                pub use run_from as run_captures_from;
            }
        });
    let empty_span_guard =
        epsilon
            .as_ref()
            .filter(|_| opts.capture_count == 0)
            .map(|(accept, consuming)| {
                quote! {
                    assert!(from <= bytes.len(), "search start past the end of the haystack");
                    let pos = from;
                    if (#accept) && !(#consuming) {
                        return ::core::option::Option::Some(
                            (from, from, [::core::option::Option::None; NCAPS])
                        );
                    }
                }
            });
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    let ncaps = Literal::u32_unsuffixed(opts.capture_count + 1);
    // The slot vector must cover every slot the program writes *and* every
    // slot the capture assembly reads. The two agree for any program
    // `analyze` built for this pattern; taking the maximum means a future
    // caller that pairs them wrongly gets an unwritten `None`, never an
    // out-of-bounds index.
    let nslots = slot_count(program, opts);
    let nslots_lit =
        Literal::u32_unsuffixed(u32::try_from(nslots).expect("Pike capture slots fit in u32"));
    let static_ngroups = if let Some(n) = opts.pattern_facts.parsed.static_capture_count {
        let n = Literal::usize_unsuffixed(n as usize + 1);
        quote! { ::core::option::Option::Some(#n) }
    } else {
        quote! { ::core::option::Option::None }
    };
    let required_guard = if positional_span {
        TokenStream::new()
    } else {
        required_literals
            .filter(|literals| {
                !matches!(
                    (*literals, literal_entry_needle.as_deref()),
                    ([literal], Some(entry_needle))
                        if super::analysis::literal_needle(opts.bytes, literal).as_slice()
                            == entry_needle
                )
            })
            .map(|literals| emit_required_literal_guard_unbounded(literals, rt))
            .unwrap_or_default()
    };
    if positional_span {
        entry_scan = TokenStream::new();
    }
    let required_pair_guard = required_pair.map_or_else(TokenStream::new, |[first, second]| {
        let first = Literal::u8_unsuffixed(first);
        let second = Literal::u8_unsuffixed(second);
        quote! {
            if #rt::scan_to(bytes, from, &[#first, #second]) == bytes.len() {
                return ::core::option::Option::None;
            }
        }
    });
    let exclusive_prefix_guard = exclusive_prefix
        .filter(|_| opts.heuristics && !opts.right_to_left)
        .map_or_else(TokenStream::new, |plan| {
            let byte = Literal::u8_unsuffixed(plan.marker);
            let required = plan.required.map_or_else(TokenStream::new, |required| {
                let required = Literal::u8_unsuffixed(required);
                quote! {
                    if !#rt::contains_byte(bytes, from, #required) {
                        return ::core::option::Option::None;
                    }
                }
            });
            let final_word = if plan.final_word {
                let end_z = plan.end_z;
                let terminator = Literal::u8_unsuffixed(opts.line_terminator);
                quote! {
                    let end = if #end_z && bytes.last() == Some(&#terminator) {
                        bytes.len() - 1
                    } else {
                        bytes.len()
                    };
                    let ::core::option::Option::Some(&last) = bytes.get(end.wrapping_sub(1)) else {
                        return ::core::option::Option::None;
                    };
                    if last.is_ascii() && !(last.is_ascii_alphanumeric() || last == b'_') {
                        return ::core::option::Option::None;
                    }
                }
            } else {
                TokenStream::new()
            };
            quote! {
                #final_word
                let ::core::option::Option::Some(from) =
                    #rt::last_byte_from(bytes, from, #byte)
                else {
                    return ::core::option::Option::None;
                };
                #required
            }
        });
    let run_from_body = if positional_span {
        quote! { positional_find_captures(bytes, from) }
    } else if opts.capture_count == 0 {
        if delimited_span.is_some() {
            quote! {
                delimited_find_span(bytes, from)
                    .map(|(s, e)| (s, e, [::core::option::Option::None; NCAPS]))
            }
        } else if class_entry_points.is_some() {
            quote! {
                class_find_span(bytes, from)
                    .map(|(s, e)| (s, e, [::core::option::Option::None; NCAPS]))
            }
        } else if direct_erased {
            quote! {
                direct_find_span(bytes, from)
                    .map(|(s, e)| (s, e, [::core::option::Option::None; NCAPS]))
            }
        } else {
            quote! {
                compact_find_span(bytes, from)
                    .map(|(s, e)| (s, e, [::core::option::Option::None; NCAPS]))
            }
        }
    } else {
        let capture_layout = CaptureLayout::new(opts.capture_count as usize + 1);
        let whole_slot = capture_layout
            .user_slot(0)
            .expect("every published capture layout contains the whole match");
        let find = if direct_tagged {
            quote! { direct_find_span_captures(bytes, from, &mut slots) }
        } else {
            quote! { compact_find_span_captures(bytes, from, &mut slots) }
        };
        let cap_assignments = (1..=opts.capture_count).map(|group| {
            let group_slot = capture_layout
                .user_slot(group)
                .expect("tagged Pike groups belong to the published capture layout");
            let start_slot = Literal::u32_unsuffixed(2 * group);
            let end_slot = Literal::u32_unsuffixed(2 * group + 1);
            quote! {
                caps[#group_slot] = match (
                    slots[#start_slot as usize],
                    slots[#end_slot as usize],
                ) {
                    (::core::option::Option::Some(s), ::core::option::Option::Some(e)) => {
                        ::core::option::Option::Some((s, e))
                    }
                    _ => ::core::option::Option::None,
                };
            }
        });
        quote! {
            let mut slots: [::core::option::Option<usize>; NSLOTS] =
                [::core::option::Option::None; NSLOTS];
            let (start, end) = #find?;
            let mut caps: Caps = [::core::option::Option::None; NCAPS];
            caps[#whole_slot] = ::core::option::Option::Some((start, end));
            #(#cap_assignments)*
            ::core::option::Option::Some((start, end, caps))
        }
    };
    let find_span = if positional_span {
        quote! { positional_find_span(bytes, from) }
    } else if delimited_span.is_some() {
        quote! { delimited_find_span(bytes, from) }
    } else if class_entry_points.is_some() {
        quote! { class_find_span(bytes, from) }
    } else if direct_erased || direct_tagged {
        quote! { direct_find_span(bytes, from) }
    } else {
        quote! { compact_find_span(bytes, from) }
    };
    let utf8 = !opts.bytes;
    let min_len = crate::reduce::min_length(root);
    let min_len_lit = Literal::u32_unsuffixed(min_len);
    let minimum_guard = (min_len > 0 && program.insts.len() > LARGE_STATE_THRESHOLD).then(|| {
        quote! {
            assert!(from <= bytes.len(), "search start past the end of the haystack");
            if bytes.len() - from < MIN_LEN {
                return ::core::option::Option::None;
            }
        }
    });
    let terminal_guard = if opts.forced_backend == Some(PlanBackend::Nfa) {
        super::regex::end_terminal_class_guard
    } else {
        super::regex::long_end_terminal_class_guard
    };
    let terminal_span_guard =
        terminal_guard(root, opts, quote! { return ::core::option::Option::None; });
    let terminal_count_guard =
        positional_span.then(|| terminal_guard(root, opts, quote! { return 0; }));
    let emit_count_spans = |initial_from: TokenStream| {
        if class_entry_points.is_some() || direct_erased || direct_tagged || positional_span {
            quote! {
                #rt::count_spans(bytes, #utf8, MIN_LEN, |bytes, from| {
                    #initial_from
                    #exclusive_prefix_guard
                    #required_pair_guard
                    #required_guard
                    #entry_scan
                    #find_span
                })
            }
        } else {
            quote! {
                compact_count_spans(bytes, MIN_LEN, |bytes, from| {
                    #initial_from
                    #exclusive_prefix_guard
                    #required_pair_guard
                    #required_guard
                    #entry_scan
                    ::core::option::Option::Some(from)
                })
            }
        }
    };
    let count_spans = emit_count_spans(TokenStream::new());
    let minimum_count_guard = (min_len > 0
        && program.insts.len() > LARGE_STATE_THRESHOLD
        && !positional_span
        && class_entry_points.is_none()
        && !direct_erased
        && !direct_tagged)
        .then(|| quote! { if bytes.len() < MIN_LEN { return 0; } });
    let span_count = span_selected.then(|| {
        quote! {
            #[inline]
            pub fn count_span_from(bytes: &[u8]) -> usize {
                #count_spans
            }
        }
    });
    let span_runner = quote! {
            #[inline]
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                #minimum_guard
                #terminal_span_guard
                #exclusive_prefix_guard
                #required_pair_guard
                #required_guard
                #entry_scan
                #find_span
            }
    };
    let ascii_count = if specialized_count.is_none() && count.allows_ascii_count() {
        ascii_count_dfa(root, program, opts)
    } else {
        None
    };
    let ascii_lazy_count = if ascii_count.is_none()
        && specialized_count.is_none()
        && count.allows_ascii_count()
        && min_len > 0
    {
        ascii_lazy_count_program(root, program, opts)
    } else {
        None
    };
    let utf8_lazy_count =
        if specialized_count.is_none() && count.allows_ascii_count() && min_len > 0 {
            utf8_lazy_count_program(root, program, opts)
        } else {
            None
        };
    let ascii_lazy_count_mod = ascii_lazy_count.map(|lazy| {
        let forward = super::lazydfa::emit_lazy_native_program(&lazy.program, &lazy.classes, rt);
        quote! {
            mod ascii_lazy_count_f {
                #forward
            }
        }
    });
    let utf8_lazy_count_mod = utf8_lazy_count.map(|lazy| {
        let forward = super::lazydfa::emit_lazy_native_program(&lazy.program, &lazy.classes, rt);
        quote! {
            #[allow(dead_code)]
            mod utf8_lazy_count_f {
                #forward
            }
        }
    });
    // The scalar and accelerated ASCII counters assume every match advances.
    let nullable_ascii_count = ascii_count.filter(|_| min_len == 0);
    let ascii_count = ascii_count.filter(|_| min_len > 0);
    let scalar_count = ascii_count.and_then(|_| {
        super::count::segmented_scalar::SegmentedScalarCount::analyze(root, opts)
            .map(|plan| plan.emit(opts, quote!(from)))
            .or_else(|| {
                super::count::fixed_scalar::FixedScalarCount::analyze(root, opts)
                    .map(|plan| plan.emit(opts, quote!(from)))
            })
    });
    let ascii_count_tables = ascii_count
        .filter(|_| scalar_count.is_none())
        .or(nullable_ascii_count)
        .map(|dfa| {
            super::dfa::emit_table(
                &dfa.forward,
                "ASCII_COUNT_F",
                false,
                dfa.start_literals.as_ref(),
                rt,
                &quote! {},
            )
        });
    let count_body = if let Some(dfa) = nullable_ascii_count {
        let terminator = Literal::u8_unsuffixed(dfa.terminator);
        let short_direct_gate = (program.insts.len() <= DIRECT_STATE_THRESHOLD).then(|| {
            quote! {
                if bytes.len() <= 64 {
                    return #count_spans;
                }
            }
        });
        let nullable_ascii_body = quote! {
            #count_guard
            #short_direct_gate
            #rt::count_match_ends(bytes, false, |from| {
                let scan_from = (|| {
                    #entry_scan
                    ::core::option::Option::Some(from)
                })()?;
                match ascii_count_f_find_end_ascii(bytes, scan_from, #terminator) {
                    #rt::DfaOutcome::Found(end) => ::core::option::Option::Some(end),
                    #rt::DfaOutcome::NoMatch => ::core::option::Option::None,
                    #rt::DfaOutcome::Quit => unreachable!("ASCII Count table cannot quit"),
                }
            })
        };
        quote! {
            #[inline]
            #[allow(dead_code)]
            pub(super) fn count_known_ascii(bytes: &[u8]) -> usize {
                #nullable_ascii_body
            }
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #count_guard
                #short_direct_gate
                if !#rt::is_ascii(bytes) {
                    return #count_spans;
                }
                #rt::count_match_ends(bytes, false, |from| {
                    let scan_from = (|| {
                        #entry_scan
                        ::core::option::Option::Some(from)
                    })()?;
                    match ascii_count_f_find_end_ascii(bytes, scan_from, #terminator) {
                        #rt::DfaOutcome::Found(end) => ::core::option::Option::Some(end),
                        #rt::DfaOutcome::NoMatch => ::core::option::Option::None,
                        #rt::DfaOutcome::Quit => unreachable!("ASCII Count table cannot quit"),
                    }
                })
            }
        }
    } else if let Some(scalar_count) = scalar_count {
        quote! {
            #[inline]
            #[allow(dead_code)]
            pub(super) fn count_known_ascii(bytes: &[u8]) -> usize {
                count(bytes)
            }
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #minimum_count_guard
                #count_guard
                let from = 0usize;
                let ::core::option::Option::Some(from) = (|| {
                    #entry_scan
                    ::core::option::Option::Some(from)
                })() else {
                    return 0;
                };
                #scalar_count
            }
        }
    } else if let Some(dfa) = ascii_count {
        let terminator = Literal::u8_unsuffixed(dfa.terminator);
        let ascii_loop = quote! {
            let mut count = 0usize;
            let mut from = 0usize;
            while bytes.len() - from >= MIN_LEN {
                let ::core::option::Option::Some(scan_from) = (|| {
                    #entry_scan
                    ::core::option::Option::Some(from)
                })() else {
                    break;
                };
                match ascii_count_f_find_end_ascii(bytes, scan_from, #terminator) {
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
        };
        let acceleration = CountAcceleration::analyze(&dfa.forward);
        let long_prefix = (acceleration.is_none() && !literal_entry)
            .then(|| long_boundary_count_prefix(root, program, opts))
            .flatten()
            .and_then(|lower| {
                emit_initial_prefix_scan(program, rt, &quote! { start }, false, true)
                    .filter(|(_, _, max_len)| *max_len < usize::MAX)
                    .map(|scan| (lower, scan))
            });
        let direct_prefix_dispatch = long_prefix.as_ref().map(|(lower, _)| {
            let starts = [*lower, lower.to_ascii_uppercase()]
                .into_iter()
                .map(Literal::u8_unsuffixed)
                .collect::<Vec<_>>();
            quote! {
                if bytes.first().is_some_and(|&byte| matches!(byte, #(#starts)|*)) {
                    return count_direct_prefix(bytes);
                }
            }
        });
        let prefix_helper = long_prefix.as_ref().map(|(_, (definitions, scan, max_len))| {
            let max_len = Literal::usize_unsuffixed(*max_len);
            let counter = |refinement: TokenStream| {
                quote! {
                    let mut count = 0usize;
                    loop {
                        #refinement
                        match ascii_count_f_find_end_ascii(bytes, scan_from, #terminator) {
                            #rt::DfaOutcome::Found(end) => {
                                debug_assert!(end > scan_from);
                                count += 1;
                                if bytes.len() - end < MIN_LEN {
                                    break;
                                }
                                let from = end;
                                let ::core::option::Option::Some(next) = (|| {
                                    #entry_scan
                                    ::core::option::Option::Some(from)
                                })() else {
                                    break;
                                };
                                scan_from = next;
                            }
                            #rt::DfaOutcome::NoMatch => break,
                            #rt::DfaOutcome::Quit => unreachable!("ASCII Count table cannot quit"),
                        }
                    }
                    count
                }
            };
            let direct_counter = counter(TokenStream::new());
            let filtered_counter = counter(quote! {
                let ::core::option::Option::Some(start) =
                    count_long_prefix_start(bytes, scan_from)
                else {
                    break;
                };
                scan_from = start;
            });
            let unicode_probe = seed_scan.map(|seed| {
                quote! {
                    #seed
                    let ::core::option::Option::Some(first) = seed_candidate(bytes, 0) else {
                        return 0;
                    };
                }
            });
            let unicode_spans = emit_count_spans(seed_scan.map_or_else(TokenStream::new, |_| {
                quote! { let from = from.max(first); }
            }));
            quote! {
                #[inline(never)]
                fn count_long_prefix_start(
                    bytes: &[u8],
                    mut start: usize,
                ) -> ::core::option::Option<usize> {
                    #definitions
                    loop {
                        let ::core::option::Option::Some(candidate) = (|| { #scan })() else {
                            return ::core::option::Option::None;
                        };
                        if #rt::is_boundary_ascii(bytes, candidate) {
                            return ::core::option::Option::Some(candidate);
                        }
                        start = candidate + 1;
                    }
                }
                #[inline(never)]
                fn count_direct_prefix(bytes: &[u8]) -> usize {
                    let mut scan_from = if bytes.len() > #max_len {
                        0usize
                    } else {
                        let from = 0usize;
                        let ::core::option::Option::Some(first) = (|| {
                            #entry_scan
                            ::core::option::Option::Some(from)
                        })() else {
                            return 0;
                        };
                        first
                    };
                    #direct_counter
                }
                #[inline]
                pub(super) fn count_baseline(bytes: &[u8]) -> usize {
                    #minimum_count_guard
                    #count_guard
                    if !#rt::is_ascii(bytes) {
                        return #count_spans;
                    }
                    #ascii_loop
                }
                #[inline(never)]
                fn count_unicode_prefix(bytes: &[u8]) -> usize {
                    #unicode_probe
                    #unicode_spans
                }
                #[inline(never)]
                fn count_long_prefix_ascii(bytes: &[u8], mut scan_from: usize) -> usize {
                    #filtered_counter
                }
            }
        });
        let prefix_dispatch = long_prefix.map(|(_, (_, _, max_len))| {
            let max_len = Literal::usize_unsuffixed(max_len);
            quote! {
                if bytes.len() > #max_len {
                    let from = 0usize;
                    let ::core::option::Option::Some(scan_from) = (|| {
                        #entry_scan
                        ::core::option::Option::Some(from)
                    })() else {
                        return 0;
                    };
                    return count_long_prefix_ascii(bytes, scan_from);
                }
            }
        });
        let short_runs = acceleration.as_ref().and_then(|_| {
            super::count::ascii_row::emit(
                &dfa.forward,
                quote!(ascii_count_f_tables()),
                opts,
                &entry_scan,
                quote!(#terminator),
            )
        });
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        let short_runs_min = if literal_entry {
            Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN)
        } else {
            Literal::u64_unsuffixed(64)
        };
        let short_runs_dispatch = short_runs.as_ref().map(|_| {
            quote! {
                if bytes.len() >= #short_runs_min {
                    return count_short_runs(bytes);
                }
            }
        });
        let projection = acceleration.as_ref().and_then(|_| {
            super::count::unicode_projection::UnicodeCountProjection::analyze(root, opts)
        });
        let projection_helper = projection
            .as_ref()
            .map_or_else(TokenStream::new, |plan| plan.emit(opts));
        let projection_dispatch = projection.map_or_else(TokenStream::new, |_| {
            quote! {
                if bytes.len() > #short_max {
                    if let ::core::option::Option::Some(projected) = project_unicode_count(bytes) {
                        return count_long_ascii(&projected);
                    }
                }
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
                        fn count_long_ascii(bytes: &[u8]) -> usize {
                            let tables = ascii_count_f_tables();
                            let mut count = 0usize;
                            let mut from = 0usize;
                            while bytes.len() - from >= MIN_LEN {
                                let ::core::option::Option::Some(scan_from) = (|| {
                                    #entry_scan
                                    ::core::option::Option::Some(from)
                                })() else {
                                    break;
                                };
                                let outcome = {
                                    let from = scan_from;
                                    #walk
                                };
                                match outcome {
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
                        if bytes.len() > #short_max && #probe {
                            return count_long_ascii(bytes);
                        }
                    },
                )
            },
        );
        let required_pair_count_guard =
            required_pair.map_or_else(TokenStream::new, |[first, second]| {
                let first = Literal::u8_unsuffixed(first);
                let second = Literal::u8_unsuffixed(second);
                quote! {
                    if bytes.len() >= 128 && #rt::scan_to(bytes, 0, &[#first, #second]) == bytes.len() {
                        return 0;
                    }
                }
            });
        let pre_ascii_prefix = prefix_entry.then(|| {
            quote! {
                let ::core::option::Option::Some(first_prefix_start) = prefix_entry_start(bytes, 0) else {
                    return 0;
                };
            }
        });
        let ascii_loop_direct = if prefix_entry {
            quote! {
                let mut count = 0usize;
                let mut from = first_prefix_start;
                let mut first_ready = true;
                while bytes.len() - from >= MIN_LEN {
                    let scan_from = if first_ready {
                        first_ready = false;
                        from
                    } else {
                        let ::core::option::Option::Some(scan_from) = (|| {
                            #entry_scan
                            ::core::option::Option::Some(from)
                        })() else {
                            break;
                        };
                        scan_from
                    };
                    match ascii_count_f_find_end_ascii(bytes, scan_from, #terminator) {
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
        } else {
            ascii_loop.clone()
        };
        let short_direct_gate = (direct_tagged
            && program.insts.len() <= DIRECT_STATE_THRESHOLD
            && scalar_count.is_none()
            && program.positional_look
            && emit_acyclic_span_walk(program, opts, seed_scan).is_some())
        .then(|| {
            quote! {
                if bytes.len() < 128 {
                    return #count_spans;
                }
            }
        });
        let utf8_lazy_fallback = utf8_lazy_count.map(|_| {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                if bytes.len() >= 128 {
                    return #rt::helpers::native_lazy_count_nonempty(
                        &utf8_lazy_count_f::dir(),
                        bytes,
                        MIN_LEN,
                        #terminator,
                    );
                }
            }
        });
        let non_ascii_entry_gate = (!entry_scan.is_empty() && !prefix_entry).then(|| {
            quote! {
                let from = 0usize;
                if (|| -> ::core::option::Option<usize> {
                    #entry_scan
                    ::core::option::Option::Some(from)
                })()
                .is_none()
                {
                    return 0;
                }
            }
        });
        let count_body = quote! {
                #minimum_count_guard
                #count_guard
                #short_direct_gate
                #pre_ascii_prefix
                if !#rt::is_ascii(bytes) {
                    #non_ascii_entry_gate
                    #projection_dispatch
                    #utf8_lazy_fallback
                    return #count_spans;
                }
                #required_pair_count_guard
                #long_dispatch
                #short_runs_dispatch
                #prefix_dispatch
                #ascii_loop_direct
        };
        let count_known_ascii_body = quote! {
                #minimum_count_guard
                #count_guard
                #short_direct_gate
                #pre_ascii_prefix
                #required_pair_count_guard
                #long_dispatch
                #short_runs_dispatch
                #prefix_dispatch
                #ascii_loop_direct
        };
        let count_entry = if direct_prefix_dispatch.is_some() {
            quote! {
                #[inline(never)]
                fn count_filtered_prefix(bytes: &[u8]) -> usize {
                    #prefix_dispatch
                    #ascii_loop
                }
                #[inline]
                #[allow(dead_code)]
                pub(super) fn count_known_ascii(bytes: &[u8]) -> usize {
                    #minimum_count_guard
                    #count_guard
                    #short_direct_gate
                    #direct_prefix_dispatch
                    count_filtered_prefix(bytes)
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #minimum_count_guard
                    #count_guard
                    #short_direct_gate
                    if !#rt::is_ascii(bytes) {
                        return count_unicode_prefix(bytes);
                    }
                    #direct_prefix_dispatch
                    count_filtered_prefix(bytes)
                }
            }
        } else {
            quote! {
                #[inline]
                #[allow(dead_code)]
                pub(super) fn count_known_ascii(bytes: &[u8]) -> usize {
                    #count_known_ascii_body
                }
                #[inline]
                pub fn count(bytes: &[u8]) -> usize {
                    #count_body
                }
            }
        };
        quote! {
            #long_helper
            #short_runs
            #projection_helper
            #prefix_helper
            #count_entry
        }
    } else if ascii_lazy_count.is_some() {
        let terminator = Literal::u8_unsuffixed(opts.line_terminator);
        let lazy_required_byte_guard = count_guard.is_none().then(|| {
            opts.required_facts
                .ascii_bytes
                .iter()
                .copied()
                .min_by_key(|&byte| crate::emit::byte_rank(byte))
                .map(|byte| {
                    let byte_lit = Literal::u8_suffixed(byte);
                    quote! {
                        if #rt::find_byte_set(bytes, 0, &[#byte_lit]).is_none() {
                            return 0;
                        }
                    }
                })
        });
        let non_ascii_fallback = if utf8_lazy_count.is_some() {
            quote! {
                if bytes.len() >= 128 {
                    return #rt::helpers::native_lazy_count_nonempty(
                        &utf8_lazy_count_f::dir(),
                        bytes,
                        MIN_LEN,
                        #terminator,
                    );
                }
                return #count_spans;
            }
        } else {
            quote! { return #count_spans; }
        };
        quote! {
            #[inline]
            #[allow(dead_code)]
            pub(super) fn count_known_ascii(bytes: &[u8]) -> usize {
                #minimum_count_guard
                #count_guard
                #lazy_required_byte_guard
                #rt::helpers::native_lazy_count_nonempty(
                    &ascii_lazy_count_f::dir(),
                    bytes,
                    MIN_LEN,
                    #terminator,
                )
            }
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #minimum_count_guard
                #count_guard
                #lazy_required_byte_guard
                if bytes.len() < 128 {
                    return #count_spans;
                }
                if !#rt::is_ascii(bytes) {
                    #non_ascii_fallback
                }
                #rt::helpers::native_lazy_count_nonempty(
                    &ascii_lazy_count_f::dir(),
                    bytes,
                    MIN_LEN,
                    #terminator,
                )
            }
        }
    } else if utf8_lazy_count.is_some() {
        let terminator = Literal::u8_unsuffixed(opts.line_terminator);
        let lazy_required_byte_guard = count_guard.is_none().then(|| {
            opts.required_facts
                .ascii_bytes
                .iter()
                .copied()
                .min_by_key(|&byte| crate::emit::byte_rank(byte))
                .map(|byte| {
                    let byte_lit = Literal::u8_suffixed(byte);
                    quote! {
                        if #rt::find_byte_set(bytes, 0, &[#byte_lit]).is_none() {
                            return 0;
                        }
                    }
                })
        });
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #minimum_count_guard
                #count_guard
                #lazy_required_byte_guard
                if bytes.len() < 128 {
                    return #count_spans;
                }
                #rt::helpers::native_lazy_count_nonempty(
                    &utf8_lazy_count_f::dir(),
                    bytes,
                    MIN_LEN,
                    #terminator,
                )
            }
        }
    } else if positional_span {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #terminal_count_guard
                #count_guard
                positional_count(bytes)
            }
        }
    } else if let Some(count) = specialized_count {
        count.clone()
    } else if erased_count || class_entry_points.is_some() {
        // Pike accepts only regular constructs, so no \K-specific cursor
        // exception is needed when reusing the whole-span counting helper.
        quote! {
            pub fn count(bytes: &[u8]) -> usize {
                #minimum_count_guard
                #erased_count_guard
                #count_spans
            }
        }
    } else {
        TokenStream::new()
    };
    let has_count_fn = specialized_count.is_some()
        || erased_count
        || ascii_lazy_count.is_some()
        || utf8_lazy_count.is_some();
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        if class_entry_points.is_some() || (operation_entries.is_some() && has_count_fn) {
            RegexImplShape::ForwardOperationsCount
        } else if operation_entries.is_some() {
            RegexImplShape::ForwardOperations
        } else if has_count_fn {
            RegexImplShape::ForwardSpanMemo
        } else {
            RegexImplShape::ForwardSpan
        },
        opts.bytes,
        !opts.capture_names.is_empty(),
    );
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = #ncaps as usize;
            pub const NGROUPS: usize = NCAPS;
            pub const MIN_LEN: usize = #min_len_lit as usize;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #[allow(dead_code, reason = "unused by the capture-erased lowering")]
            const NSLOTS: usize = #nslots_lit as usize;

            #name_index_fn

            #program_defs
            #ascii_count_tables
            #ascii_lazy_count_mod
            #utf8_lazy_count_mod
            #delimited_span
            #class_entry_points
            #operation_entries

            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #minimum_guard
                #terminal_span_guard
                #exclusive_prefix_guard
                #required_pair_guard
                #required_guard
                #entry_scan
                #empty_span_guard
                #run_from_body
            }

            #span_runner
            #span_count
            #count_body
        }

        #regex_impl
        #push_type
    }
}

fn slot_count(program: &PikeProgram, opts: &EmitContext) -> usize {
    2 * (program.group_count.max(opts.capture_count) + 1) as usize
}

fn direct_look_holds(look: Look, rt: &TokenStream) -> TokenStream {
    let word = |byte: TokenStream| {
        quote! {
            (#byte).is_ascii_alphanumeric() || (#byte) == b'_'
        }
    };
    let prev_word = word(quote!(bytes[pos - 1]));
    let next_word = word(quote!(bytes[pos]));
    match look {
        Look::Start => quote!(pos == 0),
        Look::End => quote!(pos == bytes.len()),
        Look::StartLine(terminator) => {
            let terminator = Literal::u8_unsuffixed(terminator);
            quote!(pos == 0 || bytes[pos - 1] == #terminator)
        }
        Look::EndLine(terminator) => {
            let terminator = Literal::u8_unsuffixed(terminator);
            quote!(pos == bytes.len() || bytes[pos] == #terminator)
        }
        Look::WordBoundary => quote! {
            (pos > 0 && (#prev_word)) != (pos < bytes.len() && (#next_word))
        },
        Look::UnicodeWordBoundary => quote! { #rt::is_boundary(bytes, pos) },
        Look::PythonWordBoundary => quote! { #rt::is_boundary_python(bytes, pos) },
        Look::DotNetWordBoundary => quote! { #rt::is_boundary_dotnet(bytes, pos) },
        Look::JavaWordBoundary => quote! { #rt::is_boundary_java(bytes, pos) },
        Look::NotWordBoundary => quote! {
            (pos > 0 && (#prev_word)) == (pos < bytes.len() && (#next_word))
        },
        Look::NotUnicodeWordBoundary => quote! { !#rt::is_boundary(bytes, pos) },
        Look::NotPythonWordBoundary => {
            quote! { !bytes.is_empty() && !#rt::is_boundary_python(bytes, pos) }
        }
        Look::NotPythonAsciiWordBoundary => {
            quote! { !bytes.is_empty() && !#rt::is_boundary_ascii(bytes, pos) }
        }
        Look::NotDotNetWordBoundary => quote! { !#rt::is_boundary_dotnet(bytes, pos) },
        Look::NotJavaWordBoundary => quote! { !#rt::is_boundary_java(bytes, pos) },
        Look::WordStart => quote! {
            !(pos > 0 && (#prev_word)) && pos < bytes.len() && (#next_word)
        },
        Look::UnicodeWordStart => quote! { #rt::is_word_start(bytes, pos) },
        Look::WordEnd => quote! {
            pos > 0 && (#prev_word) && !(pos < bytes.len() && (#next_word))
        },
        Look::UnicodeWordEnd => quote! { #rt::is_word_end(bytes, pos) },
        Look::StartLineCrlf => quote! {
            #rt::is_bol_crlf(bytes, pos)
        },
        Look::EndLineCrlf => quote! {
            #rt::is_eol_crlf(bytes, pos)
        },
        Look::StartLineAny { .. } | Look::EndLineAny { .. } | Look::EndZ | Look::EndZAny(_) => {
            unreachable!("position-dependent looks require native positional predicates")
        }
    }
}

fn native_look_holds(look: Look, opts: &EmitContext, reverse: bool) -> TokenStream {
    let rt = &opts.runtime_path;
    let terminators = |mask: u8| {
        ['\n', '\r', '\u{85}', '\u{2028}', '\u{2029}']
            .into_iter()
            .enumerate()
            .filter(|(bit, _)| mask & (1 << bit) != 0)
            .map(|(_, character)| Literal::character(character))
            .collect::<Vec<_>>()
    };
    match look {
        Look::Start if reverse => quote! { pos == bytes.len() },
        Look::End if reverse => quote! { pos == 0 },
        Look::StartLine(terminator) if reverse => {
            let terminator = Literal::u8_unsuffixed(terminator);
            quote! { pos == bytes.len() || bytes[pos] == #terminator }
        }
        Look::EndLine(terminator) if reverse => {
            let terminator = Literal::u8_unsuffixed(terminator);
            quote! { pos == 0 || bytes[pos - 1] == #terminator }
        }
        Look::WordStart if reverse => direct_look_holds(Look::WordEnd, rt),
        Look::WordEnd if reverse => direct_look_holds(Look::WordStart, rt),
        Look::StartLineCrlf if reverse => quote! { #rt::is_eol_crlf(bytes, pos) },
        Look::EndLineCrlf if reverse => quote! { #rt::is_bol_crlf(bytes, pos) },
        Look::StartLineAny {
            mask,
            pair_crlf,
            at_end,
        } => {
            let characters = terminators(mask);
            let predicate = if pair_crlf {
                quote! { #rt::is_bol_any_paired }
            } else {
                quote! { #rt::is_bol_any }
            };
            quote! {
                (#at_end || pos != bytes.len())
                    && #predicate(bytes, pos, &[#(#characters),*])
            }
        }
        Look::EndLineAny { mask, pair_crlf } => {
            let characters = terminators(mask);
            let predicate = if pair_crlf {
                quote! { #rt::is_eol_any_paired }
            } else {
                quote! { #rt::is_eol_any }
            };
            let valid = if opts.bytes {
                quote! { ::core::str::from_utf8(&bytes[pos..]).is_ok() }
            } else {
                quote! { true }
            };
            quote! { #valid && #predicate(bytes, pos, &[#(#characters),*]) }
        }
        Look::EndZ => {
            let terminator = Literal::u8_unsuffixed(opts.line_terminator);
            quote! {
                pos == bytes.len()
                    || (pos + 1 == bytes.len() && bytes[pos] == #terminator)
            }
        }
        Look::EndZAny(mask) => {
            let characters = terminators(mask);
            let valid = if opts.bytes {
                quote! { ::core::str::from_utf8(&bytes[pos..]).is_ok() }
            } else {
                quote! { true }
            };
            quote! { #valid && #rt::is_end_z_any(bytes, pos, &[#(#characters),*]) }
        }
        _ => direct_look_holds(look, rt),
    }
}

fn native_work_buffer(
    initial: TokenStream,
    len: usize,
    heap: bool,
    rt: &TokenStream,
) -> TokenStream {
    let len = Literal::usize_unsuffixed(len);
    if heap {
        quote! { #rt::filled_vec(#initial, #len) }
    } else {
        quote! { [#initial; #len] }
    }
}

/// Maximum state count that uses a 1-byte visited epoch before switching to `u16`.
const BYTE_EPOCH_MAX_STATES: usize = 2_048;

/// The visited-epoch type for a program of `states` states, and its zero.
/// A byte epoch keeps the array small and is cleared every 255 steps, which
/// costs little up to [`BYTE_EPOCH_MAX_STATES`] states.
fn native_epoch_type(states: usize) -> (TokenStream, Literal) {
    if states <= BYTE_EPOCH_MAX_STATES {
        (quote! { u8 }, Literal::u8_suffixed(0))
    } else {
        (quote! { u16 }, Literal::u16_suffixed(0))
    }
}

/// The shared runtime workspace type and `with_reused` arguments for a heap
/// native Pike span walk.
fn native_span_workspace_spec(
    program: &PikeProgram,
    rt: &TokenStream,
) -> (TokenStream, TokenStream) {
    let n = program.insts.len();
    let seeds_capacity = (n + 1).min(HEAP_LIST_RESERVE);
    let stack_capacity = (n
        + 1
        + program
            .insts
            .iter()
            .map(|inst| match inst {
                PikeInst::Split { len, .. } => *len as usize,
                PikeInst::Look { .. } | PikeInst::Save { .. } => 1,
                PikeInst::Byte { .. } | PikeInst::Match => 0,
            })
            .sum::<usize>())
    .min(HEAP_LIST_RESERVE);
    let ty = if n <= BYTE_EPOCH_MAX_STATES {
        quote! { #rt::NativeSpanWorkspace }
    } else {
        quote! { #rt::NativeSpanWorkspaceWide }
    };
    let n = Literal::usize_unsuffixed(n);
    let seeds_capacity = Literal::usize_unsuffixed(seeds_capacity);
    let stack_capacity = Literal::usize_unsuffixed(stack_capacity);
    let args = quote! { #n, #seeds_capacity, #stack_capacity };
    (ty, args)
}

/// Prove epsilon acceptance separately from any live consuming transition.
/// Only the latter's absence lets a span operation ignore greedy continuations.
fn initial_epsilon_conditions(
    program: &PikeProgram,
    rt: &TokenStream,
) -> Option<(TokenStream, TokenStream)> {
    fn visit(
        program: &PikeProgram,
        rt: &TokenStream,
        state: u32,
        path: &mut [bool],
        budget: &mut usize,
    ) -> Option<(TokenStream, TokenStream, bool)> {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        let index = state as usize;
        if path[index] {
            return Some((quote! { false }, quote! { false }, false));
        }
        path[index] = true;
        let result = match &program.insts[index] {
            PikeInst::Match => Some((quote! { true }, quote! { false }, true)),
            PikeInst::Byte { lo, hi, .. } => {
                let lo = Literal::u8_unsuffixed(*lo);
                let hi = Literal::u8_unsuffixed(*hi);
                Some((
                    quote! { false },
                    quote! { bytes.get(pos).is_some_and(|&byte| #lo <= byte && byte <= #hi) },
                    false,
                ))
            }
            PikeInst::Save { next, .. } => visit(program, rt, *next, path, budget),
            PikeInst::Look { look, next } => {
                if matches!(
                    look,
                    Look::StartLineAny { .. }
                        | Look::EndLineAny { .. }
                        | Look::EndZ
                        | Look::EndZAny(_)
                ) {
                    return None;
                }
                let condition = direct_look_holds(*look, rt);
                let (accept, consuming, nullable) = visit(program, rt, *next, path, budget)?;
                Some((
                    quote! { (#condition) && (#accept) },
                    quote! { (#condition) && (#consuming) },
                    nullable,
                ))
            }
            PikeInst::Split { off, len, .. } => {
                let mut accepts = Vec::new();
                let mut consuming = Vec::new();
                let mut nullable = false;
                for &next in &program.splits[*off as usize..(*off + *len) as usize] {
                    let (accept, consume, accepts_empty) = visit(program, rt, next, path, budget)?;
                    accepts.push(accept);
                    consuming.push(consume);
                    nullable |= accepts_empty;
                }
                Some((
                    quote! { false #(|| (#accepts))* },
                    quote! { false #(|| (#consuming))* },
                    nullable,
                ))
            }
        };
        path[index] = false;
        result
    }
    if program.insts.len() > 32 {
        return None;
    }
    let (accept, consuming, nullable) = visit(
        program,
        rt,
        program.start,
        &mut vec![false; program.insts.len()],
        &mut 64,
    )?;
    nullable.then_some((accept, consuming))
}

pub(super) fn initial_prefix_byte_masks(program: &PikeProgram, max_depth: usize) -> Vec<[u64; 4]> {
    prefix_byte_masks(program, max_depth, true)
}

fn prefix_byte_transitions(
    program: &PikeProgram,
    mut pending: Vec<u32>,
    allow_beginning: bool,
) -> (Vec<(u8, u8, u32)>, bool) {
    let mut visited = vec![false; program.insts.len()];
    let mut transitions = Vec::new();
    while let Some(state) = pending.pop() {
        let state = state as usize;
        if visited[state] {
            continue;
        }
        visited[state] = true;
        match program.insts[state] {
            PikeInst::Byte { lo, hi, next } => transitions.push((lo, hi, next)),
            PikeInst::Split {
                off,
                len,
                zero_progress_exit,
            } => {
                pending.extend_from_slice(&program.splits[off as usize..(off + len) as usize]);
                pending.extend(zero_progress_exit);
            }
            PikeInst::Look {
                look: Look::Start, ..
            } if !allow_beginning => {}
            // Ignoring other assertions only adds possible prefixes.
            PikeInst::Look { next, .. } | PikeInst::Save { next, .. } => pending.push(next),
            PikeInst::Match => return (transitions, true),
        }
    }
    (transitions, false)
}

fn prefix_byte_masks(
    program: &PikeProgram,
    max_depth: usize,
    allow_beginning: bool,
) -> Vec<[u64; 4]> {
    let mut masks = Vec::new();
    let mut frontier = vec![program.start];
    for _ in 0..max_depth {
        let (transitions, nullable) =
            prefix_byte_transitions(program, mem::take(&mut frontier), allow_beginning);
        if nullable {
            break;
        }
        let mut mask = [0; 4];
        for (lo, hi, next) in transitions {
            for byte in lo..=hi {
                mask[usize::from(byte >> 6)] |= 1 << (byte & 63);
            }
            frontier.push(next);
        }
        if mask == [0; 4] {
            break;
        }
        masks.push(mask);
    }
    masks
}

pub(super) fn conditional_third_byte_masks(program: &PikeProgram) -> Vec<([u64; 4], [u64; 4])> {
    if program.insts.len() > 512 {
        return Vec::new();
    }
    let next_states = |transitions: &[(u8, u8, u32)], byte| {
        let mut next = transitions
            .iter()
            .filter_map(|&(lo, hi, next)| (lo <= byte && byte <= hi).then_some(next))
            .collect::<Vec<_>>();
        next.sort_unstable();
        next.dedup();
        next
    };
    let (first, nullable) = prefix_byte_transitions(program, vec![program.start], true);
    if nullable {
        return Vec::new();
    }
    let mut common = None;
    for byte in 0..128u8 {
        let next = next_states(&first, byte);
        if next.is_empty() {
            continue;
        }
        if let Some(common) = &common {
            if common != &next {
                return Vec::new();
            }
        } else {
            common = Some(next);
        }
    }
    let Some(common) = common else {
        return Vec::new();
    };
    let (second, nullable) = prefix_byte_transitions(program, common, true);
    if nullable {
        return Vec::new();
    }
    let mut groups: Vec<([u64; 4], [u64; 4])> = Vec::new();
    for byte in 0..128u8 {
        let next = next_states(&second, byte);
        if next.is_empty() {
            continue;
        }
        let (third, nullable) = prefix_byte_transitions(program, next, true);
        if nullable {
            continue;
        }
        let mut mask = [0u64; 4];
        for (lo, hi, _) in third {
            for byte in lo..=hi {
                mask[usize::from(byte >> 6)] |= 1 << (byte & 63);
            }
        }
        if mask == [u64::MAX; 4] {
            continue;
        }
        let group = if let Some(index) = groups.iter().position(|(_, third)| *third == mask) {
            index
        } else {
            if groups.len() == 4 {
                return Vec::new();
            }
            groups.push(([0; 4], mask));
            groups.len() - 1
        };
        groups[group].0[usize::from(byte >> 6)] |= 1 << (byte & 63);
    }
    groups
}

pub(super) fn long_boundary_count_prefix(
    root: &Node,
    program: &PikeProgram,
    opts: &EmitContext,
) -> Option<u8> {
    if !opts.heuristics
        || !opts.specialized_count
        || opts.bytes
        || opts.right_to_left
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.semantic_profile.dialect != Dialect::Rust
        || program.insts.len() <= 32
        || !matches!(root, Node::Concatenate(parts) if matches!(
            parts.as_slice(),
            [Node::Boundary(BoundaryKind::Boundary), Node::Alternate(_), ..]
        ))
    {
        return None;
    }
    let masks = initial_prefix_byte_masks(program, 8);
    if masks.len() < 4 || masks[0].iter().map(|word| word.count_ones()).sum::<u32>() > 4 {
        return None;
    }
    let mut folded = (b'a'..=b'z').filter(|&lower| {
        [lower, lower.to_ascii_uppercase()]
            .iter()
            .all(|&byte| masks[0][usize::from(byte >> 6)] & (1 << (byte & 63)) != 0)
    });
    let lower = folded.next()?;
    if folded.next().is_some() {
        return None;
    }
    if super::count::segmented_scalar::SegmentedScalarCount::analyze(root, opts).is_some()
        || super::count::fixed_scalar::FixedScalarCount::analyze(root, opts).is_some()
    {
        return None;
    }
    let seed_scan = emit_seed_candidate_scan(root, program, opts);
    if emit_literal_entry_start_scan(root, program, opts, seed_scan.as_ref(), &TokenStream::new())
        .is_some()
    {
        return None;
    }
    Some(lower)
}

pub(super) fn emit_initial_prefix_scan(
    program: &PikeProgram,
    rt: &TokenStream,
    from: &TokenStream,
    preserve_beginning: bool,
    adjacent: bool,
) -> Option<(TokenStream, TokenStream, usize)> {
    if program.insts.len() <= 32 {
        return None;
    }
    let masks = initial_prefix_byte_masks(program, 8);
    let first = *masks.first()?;
    if first.iter().map(|mask| mask.count_ones()).sum::<u32>() > 96 {
        return None;
    }
    let width = |mask: &[u64; 4]| mask.iter().map(|word| word.count_ones()).sum::<u32>();
    if masks.len() >= 2
        && masks[0][2] == 0
        && masks[0][3] == 0
        && masks[1][2] == 0
        && masks[1][3] == 0
        && width(&masks[0]) == 1
        && width(&masks[1]) == 1
    {
        let b0 = (0u8..128)
            .find(|&b| (masks[0][usize::from(b / 64)] >> (b % 64)) & 1 != 0)
            .expect("width 1 guarantees one ASCII byte");
        let b1 = (0u8..128)
            .find(|&b| (masks[1][usize::from(b / 64)] >> (b % 64)) & 1 != 0)
            .expect("width 1 guarantees one ASCII byte");
        let b0_lit = Literal::u8_suffixed(b0);
        let b1_lit = Literal::u8_suffixed(b1);
        let needle = Literal::byte_string(&[b0, b1]);
        let mut tail_defs = Vec::new();
        let mut tail_checks = Vec::new();
        for (offset, mask) in masks.iter().enumerate().skip(2) {
            let name = Ident::new(&format!("PREFIX_TAIL_{offset}"), Span::call_site());
            let low = Literal::u128_suffixed(u128::from(mask[0]) | (u128::from(mask[1]) << 64));
            let high = Literal::u128_suffixed(u128::from(mask[2]) | (u128::from(mask[3]) << 64));
            let offset_lit = Literal::usize_unsuffixed(offset);
            tail_defs.push(quote! {
                const #name: #rt::ByteClass = #rt::ByteClass::new(#low, #high);
            });
            tail_checks.push(quote! {
                bytes.get(pos + #offset_lit).is_some_and(|&byte| #name.contains(byte))
            });
        }
        let tail_ok = if tail_checks.is_empty() {
            quote! { true }
        } else {
            quote! { #(#tail_checks)&&* }
        };
        let defs = quote! {
            static PREFIX_SUBSTRING: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
            #(#tail_defs)*
        };
        let scan = quote! {
            if bytes.len().saturating_sub(#from) < 128 {
                let mut prefix_at = #from;
                let mut found = ::core::option::Option::None;
                while let ::core::option::Option::Some(pos) =
                    #rt::find_byte_set(bytes, prefix_at, &[#b0_lit])
                {
                    if bytes.get(pos + 1) == ::core::option::Option::Some(&#b1_lit) && (#tail_ok) {
                        found = ::core::option::Option::Some(pos);
                        break;
                    }
                    prefix_at = pos + 1;
                }
                found
            } else {
                let finder = PREFIX_SUBSTRING.get_or_init(|| #rt::Substring::new(#needle));
                let mut prefix_at = #from;
                let mut found = ::core::option::Option::None;
                while let ::core::option::Option::Some(pos) = finder.find(bytes, prefix_at) {
                    if #tail_ok {
                        found = ::core::option::Option::Some(pos);
                        break;
                    }
                    prefix_at = pos + 1;
                }
                found
            }
        };
        return Some((defs, scan, usize::MAX));
    }
    if masks.len() >= 2
        && masks[0][2] == 0
        && masks[0][3] == 0
        && masks[1][2] == 0
        && masks[1][3] == 0
        && (!preserve_beginning || conditional_third_byte_masks(program).is_empty())
    {
        let w0 = width(&masks[0]);
        let w1 = width(&masks[1]);
        if (2..=5).contains(&(w0 * w1)) {
            // Compute exact reachable 2-byte prefixes rather than the Cartesian
            // product masks[0] × masks[1], which includes impossible pairs.
            let mut needles = Vec::with_capacity((w0 * w1) as usize);
            let (t0, matched0) =
                prefix_byte_transitions(program, vec![program.start], preserve_beginning);
            let mut exact_ok = !matched0;
            if exact_ok {
                for b0 in 0u8..128 {
                    if (masks[0][usize::from(b0 / 64)] >> (b0 % 64)) & 1 == 0 {
                        continue;
                    }
                    let next_states: Vec<u32> = t0
                        .iter()
                        .filter(|&&(lo, hi, _)| lo <= b0 && b0 <= hi)
                        .map(|&(_, _, next)| next)
                        .collect();
                    let (t1, matched1) = prefix_byte_transitions(program, next_states, false);
                    if matched1 {
                        exact_ok = false;
                        break;
                    }
                    let mut second_mask = 0u128;
                    for (lo, hi, _) in t1 {
                        for byte in lo..=hi.min(127) {
                            second_mask |= 1u128 << byte;
                        }
                    }
                    for b1 in 0u8..128 {
                        if (second_mask >> b1) & 1 == 0 {
                            continue;
                        }
                        let text = [b0, b1];
                        if let Ok(s) = core::str::from_utf8(&text) {
                            needles.push(Literal::string(s));
                        }
                    }
                }
            }
            if exact_ok && (2..=5).contains(&needles.len()) {
                let mut first_bytes = Vec::with_capacity(w0 as usize);
                for b0 in 0u8..128 {
                    if (masks[0][usize::from(b0 / 64)] >> (b0 % 64)) & 1 != 0 {
                        first_bytes.push(Literal::u8_suffixed(b0));
                    }
                }
                let second_low = Literal::u128_suffixed(
                    u128::from(masks[1][0]) | (u128::from(masks[1][1]) << 64),
                );
                let mut tail_defs = Vec::new();
                let mut tail_checks = Vec::new();
                for (offset, mask) in masks.iter().enumerate().skip(2) {
                    let name = Ident::new(&format!("PREFIX_TAIL_{offset}"), Span::call_site());
                    let low =
                        Literal::u128_suffixed(u128::from(mask[0]) | (u128::from(mask[1]) << 64));
                    let high =
                        Literal::u128_suffixed(u128::from(mask[2]) | (u128::from(mask[3]) << 64));
                    let offset_lit = Literal::usize_unsuffixed(offset);
                    tail_defs.push(quote! {
                        const #name: #rt::ByteClass = #rt::ByteClass::new(#low, #high);
                    });
                    tail_checks.push(quote! {
                        bytes.get(pos + #offset_lit).is_some_and(|&byte| #name.contains(byte))
                    });
                }
                let tail_ok = if tail_checks.is_empty() {
                    quote! { true }
                } else {
                    quote! { #(#tail_checks)&&* }
                };
                let defs = quote! {
                    static PREFIX_LITERALS: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
                    #(#tail_defs)*
                };
                let long_scan = if tail_checks.is_empty() {
                    quote! {
                        PREFIX_LITERALS
                            .get_or_init(|| #rt::LiteralSet::new(&[#(#needles),*], false))
                            .find(bytes, #from)
                            .map(|(start, _)| start)
                    }
                } else {
                    quote! {
                        let finder = PREFIX_LITERALS
                            .get_or_init(|| #rt::LiteralSet::new(&[#(#needles),*], false));
                        let mut prefix_at = #from;
                        let mut found = ::core::option::Option::None;
                        while let ::core::option::Option::Some((pos, _)) =
                            finder.find(bytes, prefix_at)
                        {
                            if #tail_ok {
                                found = ::core::option::Option::Some(pos);
                                break;
                            }
                            prefix_at = pos + 1;
                        }
                        found
                    }
                };
                let scan = if first_bytes.len() <= 3 {
                    quote! {
                        if bytes.len().saturating_sub(#from) < 128 {
                            let mut prefix_at = #from;
                            let mut found = ::core::option::Option::None;
                            while let ::core::option::Option::Some(pos) =
                                #rt::find_byte_set(bytes, prefix_at, &[#(#first_bytes),*])
                            {
                                if bytes
                                    .get(pos + 1)
                                    .is_some_and(|&second| second < 128 && (#second_low >> second) & 1 != 0)
                                    && (#tail_ok)
                                {
                                    found = ::core::option::Option::Some(pos);
                                    break;
                                }
                                prefix_at = pos + 1;
                            }
                            found
                        } else {
                            #long_scan
                        }
                    }
                } else if tail_checks.is_empty() {
                    long_scan
                } else {
                    quote! { { #long_scan } }
                };
                return Some((defs, scan, usize::MAX));
            }
        }
    }
    if masks.len() >= 2
        && width(&masks[0]) == 1
        && width(&masks[1]) == 1
        && (!preserve_beginning || conditional_third_byte_masks(program).is_empty())
    {
        let single_byte = |mask: &[u64; 4]| -> u8 {
            (0usize..256)
                .find(|&b| (mask[b / 64] >> (b % 64)) & 1 != 0)
                .expect("width == 1") as u8
        };
        let b0 = single_byte(&masks[0]);
        let b1 = single_byte(&masks[1]);
        let b0_lit = Literal::u8_suffixed(b0);
        let b1_lit = Literal::u8_suffixed(b1);
        let mut tail_defs = Vec::new();
        let mut tail_checks = Vec::new();
        for (offset, mask) in masks.iter().enumerate().skip(2) {
            let name = Ident::new(&format!("PREFIX_TAIL_{offset}"), Span::call_site());
            let low = Literal::u128_suffixed(u128::from(mask[0]) | (u128::from(mask[1]) << 64));
            let high = Literal::u128_suffixed(u128::from(mask[2]) | (u128::from(mask[3]) << 64));
            let offset_lit = Literal::usize_unsuffixed(offset);
            tail_defs.push(quote! {
                const #name: #rt::ByteClass = #rt::ByteClass::new(#low, #high);
            });
            tail_checks.push(quote! {
                bytes.get(pos + #offset_lit).is_some_and(|&byte| #name.contains(byte))
            });
        }
        let defs = quote! {
            const PREFIX_PAIR_PROBE: #rt::ProbeScanner =
                #rt::ProbeScanner::new(&[(0, #b0_lit), (1, #b1_lit)]);
            #(#tail_defs)*
        };
        let scan = if tail_checks.is_empty() {
            quote! { PREFIX_PAIR_PROBE.find(bytes, #from) }
        } else {
            let tail_ok = quote! { #(#tail_checks)&&* };
            quote! {{
                let mut prefix_at = #from;
                let mut found = ::core::option::Option::None;
                while let ::core::option::Option::Some(pos) =
                    PREFIX_PAIR_PROBE.find(bytes, prefix_at)
                {
                    if #tail_ok {
                        found = ::core::option::Option::Some(pos);
                        break;
                    }
                    prefix_at = pos + 1;
                }
                found
            }}
        };
        return Some((defs, scan, usize::MAX));
    }
    if masks.len() >= 2
        && masks[0][2] == 0
        && masks[0][3] == 0
        && width(&masks[0]) == 1
        && (!preserve_beginning || conditional_third_byte_masks(program).is_empty())
    {
        let second_ascii = u128::from(masks[1][0]) | (u128::from(masks[1][1]) << 64);
        let second_high = masks[1][2] != 0 || masks[1][3] != 0;
        if second_ascii != 0 && second_ascii.count_ones() <= 64 {
            let b0 = (0u8..128)
                .find(|&b| (masks[0][usize::from(b / 64)] >> (b % 64)) & 1 != 0)
                .expect("width == 1");
            let b0_lit = Literal::u8_suffixed(b0);
            let second_ascii_lit = Literal::u128_suffixed(second_ascii);
            let mut tail_defs = Vec::new();
            let mut tail_checks = Vec::new();
            if second_high && (masks[1][2] != u64::MAX || masks[1][3] != u64::MAX) {
                let high = Literal::u128_suffixed(
                    u128::from(masks[1][2]) | (u128::from(masks[1][3]) << 64),
                );
                tail_defs.push(quote! {
                    const PREFIX_SECOND: #rt::ByteClass = #rt::ByteClass::new(#second_ascii_lit, #high);
                });
                tail_checks.push(quote! {
                    bytes.get(pos + 1).is_some_and(|&byte| PREFIX_SECOND.contains(byte))
                });
            }
            for (offset, mask) in masks.iter().enumerate().skip(2) {
                let name = Ident::new(&format!("PREFIX_TAIL_{offset}"), Span::call_site());
                let low = Literal::u128_suffixed(u128::from(mask[0]) | (u128::from(mask[1]) << 64));
                let high =
                    Literal::u128_suffixed(u128::from(mask[2]) | (u128::from(mask[3]) << 64));
                let offset_lit = Literal::usize_unsuffixed(offset);
                tail_defs.push(quote! {
                    const #name: #rt::ByteClass = #rt::ByteClass::new(#low, #high);
                });
                tail_checks.push(quote! {
                    bytes.get(pos + #offset_lit).is_some_and(|&byte| #name.contains(byte))
                });
            }
            let tail_ok = if tail_checks.is_empty() {
                quote! { true }
            } else {
                quote! { #(#tail_checks)&&* }
            };
            let short_second_ok = if second_high {
                quote! {
                    bytes.get(pos + 1).is_some_and(|&second| {
                        second >= 128 || (#second_ascii_lit >> second) & 1 != 0
                    })
                }
            } else {
                quote! {
                    bytes.get(pos + 1).is_some_and(|&second| {
                        second < 128 && (#second_ascii_lit >> second) & 1 != 0
                    })
                }
            };
            let defs = quote! {
                const PREFIX_CLASS_PROBE: #rt::ClassProbeScanner = #rt::ClassProbeScanner::new(
                    [(0, #b0_lit), (0, #b0_lit)],
                    1,
                    #second_ascii_lit,
                    #second_high,
                    ::core::option::Option::None,
                );
                #(#tail_defs)*
            };
            let long_scan = if tail_checks.is_empty() {
                quote! { PREFIX_CLASS_PROBE.find(bytes, #from) }
            } else {
                quote! {
                    let mut prefix_at = #from;
                    let mut found = ::core::option::Option::None;
                    while let ::core::option::Option::Some(pos) =
                        PREFIX_CLASS_PROBE.find(bytes, prefix_at)
                    {
                        if #tail_ok {
                            found = ::core::option::Option::Some(pos);
                            break;
                        }
                        prefix_at = pos + 1;
                    }
                    found
                }
            };
            let scan = quote! {
                if bytes.len().saturating_sub(#from) < 128 {
                    let mut prefix_at = #from;
                    let mut found = ::core::option::Option::None;
                    while let ::core::option::Option::Some(pos) =
                        #rt::find_byte_set(bytes, prefix_at, &[#b0_lit])
                    {
                        if #short_second_ok && (#tail_ok) {
                            found = ::core::option::Option::Some(pos);
                            break;
                        }
                        prefix_at = pos + 1;
                    }
                    found
                } else {
                    #long_scan
                }
            };
            return Some((defs, scan, usize::MAX));
        }
    }
    let anchor = masks
        .iter()
        .enumerate()
        .min_by_key(|(offset, mask)| (width(mask), *offset))
        .filter(|(_, mask)| width(mask) * 4 <= width(&first))
        .map_or(0, |(offset, _)| offset);
    let byte_class = |mask: [u64; 4]| {
        let low = Literal::u128_suffixed(u128::from(mask[0]) | (u128::from(mask[1]) << 64));
        let high = Literal::u128_suffixed(u128::from(mask[2]) | (u128::from(mask[3]) << 64));
        quote! { #rt::ByteClass::new(#low, #high) }
    };
    let first = byte_class(masks[anchor]);
    let ascii_width = |mask: &[u64; 4]| mask[0].count_ones() + mask[1].count_ones();
    let mut constrained = masks
        .iter()
        .enumerate()
        .filter(|(offset, mask)| *offset != anchor && (*offset == 0 || ascii_width(mask) <= 112))
        .collect::<Vec<_>>();
    constrained.sort_by_key(|(_, mask)| ascii_width(mask));
    let mut classes = Vec::new();
    let mut checks = Vec::new();
    let mut adjacent_checks = Vec::new();
    for (offset, &mask) in constrained {
        let name = Ident::new(&format!("PREFIX_BYTE_{offset}"), Span::call_site());
        let offset_lit = Literal::usize_unsuffixed(offset);
        let class = byte_class(mask);
        classes.push(quote! { const #name: #rt::ByteClass = #class; });
        let check = quote! {
            bytes.get(prefix_at + #offset_lit)
                .is_some_and(|&byte| #name.contains(byte))
        };
        if offset != 1 {
            adjacent_checks.push(check.clone());
        }
        checks.push(check);
    }
    if preserve_beginning && masks.len() == 2 {
        for (index, (second, third)) in conditional_third_byte_masks(program)
            .into_iter()
            .enumerate()
        {
            let second_name = Ident::new(&format!("PREFIX_SECOND_{index}"), Span::call_site());
            let third_name = Ident::new(&format!("PREFIX_THIRD_{index}"), Span::call_site());
            let second_class = byte_class(second);
            let third_class = byte_class(third);
            classes.push(quote! {
                const #second_name: #rt::ByteClass = #second_class;
                const #third_name: #rt::ByteClass = #third_class;
            });
            let check = quote! {
                (bytes[prefix_at] >= 0x80
                    || bytes.get(prefix_at + 1).is_some_and(|&second| {
                        second >= 0x80 || !#second_name.contains(second)
                            || bytes.get(prefix_at + 2)
                                .is_some_and(|&third| #third_name.contains(third))
                    }))
            };
            adjacent_checks.push(check.clone());
            checks.push(check);
        }
    }
    if checks.is_empty() {
        return None;
    }
    let checks = &checks;
    let adjacent_checks = &adjacent_checks;
    // A fixed-offset anchor preserves start order while rejecting more candidates.
    let scan_with = |name: &Ident, from: &TokenStream, offset: usize, extra: &TokenStream| {
        if offset == 0 {
            if adjacent && masks.get(1).is_some_and(|mask| ascii_width(mask) <= 112) {
                let accept = if extra.is_empty() && adjacent_checks.is_empty() {
                    quote! { |_| true }
                } else if adjacent_checks.is_empty() {
                    quote! { |prefix_at| { #extra true } }
                } else {
                    quote! {
                        |prefix_at| {
                            #extra
                            #(#adjacent_checks)&&*
                        }
                    }
                };
                return quote! {
                    #name.find_adjacent_where(&PREFIX_BYTE_1, bytes, #from, #accept)
                };
            }
            quote! {
                #name.find_where::<false, 1>(bytes, #from, |prefix_at| {
                    #extra
                    #(#checks)&&*
                })
            }
        } else {
            let anchor = Literal::usize_unsuffixed(offset);
            quote! {
                {
                    let prefix_from: usize = #from;
                    #name
                        .find_where::<false, 1>(bytes, prefix_from.saturating_add(#anchor), |anchor_at| {
                            let prefix_at = anchor_at - #anchor;
                            #extra
                            #(#checks)&&*
                        })
                        .map(|anchor_at| anchor_at - #anchor)
                }
            }
        }
    };
    let after_beginning = (preserve_beginning
        && program.insts.iter().any(|inst| {
            matches!(
                inst,
                PikeInst::Look {
                    look: Look::Start,
                    ..
                }
            )
        }))
    .then(|| prefix_byte_masks(program, masks.len(), false))
    .filter(|later| later.get(anchor).copied().unwrap_or([0; 4]) != masks[anchor]);
    let (beginning_class, scan) = if let Some(later_masks) = after_beginning {
        let mask = later_masks.get(anchor).copied().unwrap_or([0; 4]);
        let name = Ident::new("PREFIX_AFTER_BEGINNING", Span::call_site());
        let class = byte_class(mask);
        let selective = later_masks
            .iter()
            .enumerate()
            .filter(|(offset, candidate)| {
                *offset != anchor
                    && width(candidate) == 1
                    && width(candidate) * 2 <= width(&mask)
                    && candidate[2] == 0
                    && candidate[3] == 0
                    && (0u8..128).any(|byte| {
                        byte.is_ascii_punctuation()
                            && candidate[usize::from(byte >> 6)] & (1 << (byte & 63)) != 0
                    })
            })
            .min_by_key(|(offset, _)| *offset);
        let (anchor_class, later) = if let Some((offset, &anchor_mask)) = selective {
            let anchor_name = Ident::new("PREFIX_AFTER_BEGINNING_ANCHOR", Span::call_site());
            let anchor_class = byte_class(anchor_mask);
            let original_offset = Literal::usize_unsuffixed(anchor);
            let extra = quote! {
                bytes.get(prefix_at + #original_offset)
                    .is_some_and(|&byte| #name.contains(byte)) &&
            };
            (
                quote! { const #anchor_name: #rt::ByteClass = #anchor_class; },
                scan_with(&anchor_name, &quote! { prefix_from.max(1) }, offset, &extra),
            )
        } else {
            (
                TokenStream::new(),
                scan_with(
                    &name,
                    &quote! { prefix_from.max(1) },
                    anchor,
                    &TokenStream::new(),
                ),
            )
        };
        let anchor = Literal::usize_unsuffixed(anchor);
        (
            quote! {
                const #name: #rt::ByteClass = #class;
                #anchor_class
            },
            quote! {
                {
                    let prefix_from: usize = #from;
                    if prefix_from == 0
                        && bytes.get(#anchor).is_some_and(|&byte| PREFIX_FIRST.contains(byte))
                        && {
                            let prefix_at = 0usize;
                            #(#checks)&&*
                        }
                    {
                        ::core::option::Option::Some(0usize)
                    } else {
                        #later
                    }
                }
            },
        )
    } else {
        (
            TokenStream::new(),
            scan_with(
                &Ident::new("PREFIX_FIRST", Span::call_site()),
                from,
                anchor,
                &TokenStream::new(),
            ),
        )
    };
    // Bound the extra scan by the size of the program it can avoid entering.
    let max_len = program.insts.len().saturating_mul(2).clamp(256, 4_096);
    Some((
        quote! {
            const PREFIX_FIRST: #rt::ByteClass = #first;
            #beginning_class
            #(#classes)*
        },
        scan,
        max_len,
    ))
}

fn initial_start_bytes(program: &PikeProgram) -> Option<Vec<u8>> {
    let mask = initial_prefix_byte_masks(program, 1).into_iter().next()?;
    if mask == [u64::MAX; 4] {
        return None;
    }
    Some(
        (0..=u8::MAX)
            .filter(|&byte| mask[usize::from(byte >> 6)] >> (byte & 63) & 1 != 0)
            .collect(),
    )
}

fn start_byte_scan(
    program: &PikeProgram,
    rt: &TokenStream,
    from: &TokenStream,
    hoist_cache: bool,
) -> Option<(TokenStream, TokenStream, TokenStream)> {
    let bytes = initial_start_bytes(program)?;
    if bytes.len() <= 3 {
        let stops: Vec<_> = bytes.into_iter().map(Literal::u8_unsuffixed).collect();
        return Some((
            TokenStream::new(),
            quote! { [#(#stops),*].contains(byte) },
            quote! { #rt::scan_to(bytes, #from, &[#(#stops),*]) },
        ));
    }
    let mut bitmap = [0u64; 4];
    let mut ranges: Vec<(u8, u8)> = Vec::new();
    for byte in bytes {
        bitmap[usize::from(byte >> 6)] |= 1 << (byte & 63);
        if let Some((_, hi)) = ranges.last_mut()
            && hi.checked_add(1) == Some(byte)
        {
            *hi = byte;
        } else {
            ranges.push((byte, byte));
        }
    }
    let bitmap = bitmap.map(Literal::u64_suffixed);
    let ranges = ranges.iter().map(|&(lo, hi)| {
        let lo = Literal::u8_unsuffixed(lo);
        let hi = Literal::u8_unsuffixed(hi);
        quote! { (#lo, #hi) }
    });
    let (setup, scan) = if hoist_cache {
        (
            quote! {
                let mut start_scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                    ::core::option::Option::None;
            },
            quote! {
                {
                    static START_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    let scanner = *start_scanner.get_or_insert_with(|| {
                        START_SCANNER
                            .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false))
                    });
                    scanner.find(bytes, #from).unwrap_or(bytes.len())
                }
            },
        )
    } else {
        (
            TokenStream::new(),
            quote! {
                {
                    static START_SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    START_SCANNER
                        .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], false))
                        .find(bytes, #from)
                        .unwrap_or(bytes.len())
                }
            },
        )
    };
    Some((
        setup,
        quote! {
            {
                static STARTS: [u64; 4] = [#(#bitmap),*];
                (STARTS[usize::from(*byte >> 6)] >> (*byte & 63)) & 1 != 0
            }
        },
        scan,
    ))
}

/// Find an anchor cut between the entry and every consuming or accepting state.
/// Ignoring other assertions widens the candidates; an unanchored path declines.
pub(super) fn initial_anchor_frontier(program: &PikeProgram) -> Option<Vec<Look>> {
    let mut visited = vec![false; program.insts.len()];
    let mut pending = vec![program.start];
    let mut anchors = Vec::new();
    while let Some(state) = pending.pop() {
        let state = state as usize;
        if visited[state] {
            continue;
        }
        visited[state] = true;
        match program.insts[state] {
            PikeInst::Look {
                look:
                    look @ (Look::Start
                    | Look::End
                    | Look::StartLine(_)
                    | Look::EndLine(_)
                    | Look::StartLineCrlf
                    | Look::EndLineCrlf),
                ..
            } => {
                if !anchors.contains(&look) {
                    anchors.push(look);
                }
            }
            PikeInst::Split {
                off,
                len,
                zero_progress_exit,
            } => {
                pending.extend_from_slice(&program.splits[off as usize..(off + len) as usize]);
                pending.extend(zero_progress_exit);
            }
            PikeInst::Look { next, .. } | PikeInst::Save { next, .. } => pending.push(next),
            PikeInst::Byte { .. } | PikeInst::Match => return None,
        }
    }
    (!anchors.is_empty()).then_some(anchors)
}

/// Whether every entry path asserts `\A` or `\z` before it consumes, so the
/// anchor admits at most two start positions and outranks any byte scan.
fn string_anchored(program: &PikeProgram) -> bool {
    initial_anchor_frontier(program).is_some_and(|anchors| {
        anchors
            .iter()
            .all(|look| matches!(look, Look::Start | Look::End))
    })
}

/// The seeding condition: a program whose every entry path asserts `\A` can
/// only start a match at offset zero, so a seed anywhere else is dead on
/// arrival and costs a closure step at every position a live thread visits.
fn seed_gate(program: &PikeProgram) -> TokenStream {
    if initial_anchor_frontier(program)
        .is_some_and(|anchors| anchors.iter().all(|look| matches!(look, Look::Start)))
    {
        quote! { pos == 0 }
    } else {
        quote! { true }
    }
}

pub(super) fn anchor_start_candidate(
    program: &PikeProgram,
    rt: &TokenStream,
    start: &TokenStream,
) -> Option<TokenStream> {
    let anchors = initial_anchor_frontier(program)
        .map(|anchors| anchors.into_iter().map(|look| (look, 0usize)).collect())
        .or_else(|| fixed_offset_anchor_frontier(program))?;
    let candidates = anchors
        .into_iter()
        .map(|(look, offset)| {
            let original_start = start;
            let shifted_start = quote! { anchor_from };
            let start = if offset == 0 { start } else { &shifted_start };
            let candidate = match look {
                Look::Start => quote! { (#start == 0).then_some(0usize) },
                Look::End => quote! { ::core::option::Option::Some(bytes.len()) },
                Look::StartLine(terminator) => {
                    let terminator = Literal::u8_unsuffixed(terminator);
                    quote! {{
                        if #start == 0 {
                            ::core::option::Option::Some(0usize)
                        } else {
                            let line_end = #rt::scan_to(bytes, #start - 1, &[#terminator]);
                            (line_end < bytes.len()).then_some(line_end + 1)
                        }
                    }}
                }
                Look::EndLine(terminator) => {
                    let terminator = Literal::u8_unsuffixed(terminator);
                    quote! { ::core::option::Option::Some(
                        #rt::scan_to(bytes, #start, &[#terminator])
                    ) }
                }
                Look::StartLineCrlf => quote! {{
                    if #start == 0 {
                        ::core::option::Option::Some(0usize)
                    } else {
                        let line_end = #rt::scan_to(bytes, #start - 1, &[b'\r', b'\n']);
                        (line_end < bytes.len()).then_some(line_end + 1)
                    }
                }},
                Look::EndLineCrlf => quote! {
                    ::core::option::Option::Some(#rt::scan_to(bytes, #start, &[b'\r', b'\n']))
                },
                _ => unreachable!("the anchor frontier contains only searchable anchors"),
            };
            if offset == 0 {
                candidate
            } else {
                let width = Literal::usize_unsuffixed(offset);
                quote! {
                    (#original_start).checked_add(#width)
                        .filter(|&anchor_from| anchor_from <= bytes.len())
                        .and_then(|anchor_from| (#candidate).map(|end| end - #width))
                }
            }
        })
        .collect::<Vec<_>>();
    let candidate = if let [candidate] = candidates.as_slice() {
        candidate.clone()
    } else {
        quote! { [#(#candidates),*].into_iter().flatten().min() }
    };
    Some(quote! {
        if #start > bytes.len() {
            ::core::option::Option::None
        } else {
            #candidate
        }
    })
}

fn fixed_offset_anchor_frontier(program: &PikeProgram) -> Option<Vec<(Look, usize)>> {
    let mut seen = vec![None; program.insts.len()];
    let mut pending = vec![(program.start, 0usize)];
    let mut anchors = Vec::new();
    while let Some((state, offset)) = pending.pop() {
        if let Some(previous) = seen[state as usize] {
            if previous != offset {
                return None;
            }
            continue;
        }
        seen[state as usize] = Some(offset);
        match program.insts[state as usize] {
            PikeInst::Look {
                look:
                    look @ (Look::Start
                    | Look::End
                    | Look::StartLine(_)
                    | Look::EndLine(_)
                    | Look::StartLineCrlf
                    | Look::EndLineCrlf),
                ..
            } => anchors.push((look, offset)),
            PikeInst::Byte { next, .. } => pending.push((next, offset.checked_add(1)?)),
            PikeInst::Save { next, .. } | PikeInst::Look { next, .. } => {
                pending.push((next, offset));
            }
            PikeInst::Split {
                off,
                len,
                zero_progress_exit,
            } => {
                pending.extend(
                    program.splits[off as usize..(off + len) as usize]
                        .iter()
                        .map(|&next| (next, offset)),
                );
                pending.extend(zero_progress_exit.map(|next| (next, offset)));
            }
            PikeInst::Match => return None,
        }
    }
    (!anchors.is_empty()).then_some(anchors)
}

fn emit_idle_start_scan(
    program: &PikeProgram,
    rt: &TokenStream,
    seeds_len: &TokenStream,
) -> (TokenStream, TokenStream) {
    let byte_scan = (!string_anchored(program))
        .then(|| start_byte_scan(program, rt, &quote! { pos }, true))
        .flatten();
    let Some((setup, member, scan)) = byte_scan else {
        return (
            TokenStream::new(),
            anchor_start_candidate(program, rt, &quote! { pos }).map_or_else(
                TokenStream::new,
                |candidate| {
                    quote! {
                        // Live threads must consume every intervening byte.
                        if #seeds_len == 0 && best.is_none() {
                            match #candidate {
                                ::core::option::Option::Some(next) => pos = next,
                                ::core::option::Option::None => break,
                            }
                        }
                    }
                },
            ),
        );
    };
    (
        setup,
        quote! {
            if #seeds_len == 0 && best.is_none()
                && bytes.get(pos).is_none_or(|byte| !(#member))
            {
                pos = #scan;
                if pos == bytes.len() {
                    break;
                }
            }
        },
    )
}

/// Refine compact-VM preparation, without changing its unanchored candidate walk.
fn emit_prefix_entry_start_scan(
    program: &PikeProgram,
    opts: &EmitContext,
    fallback: &TokenStream,
) -> Option<(TokenStream, TokenStream)> {
    if !opts.heuristics
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.right_to_left
    {
        return None;
    }
    let (definitions, scan, max_len) =
        emit_initial_prefix_scan(program, &opts.runtime_path, &quote! { start }, false, false)?;
    let body = if max_len == usize::MAX {
        quote! {
            #definitions
            #scan
        }
    } else {
        let short_max = Literal::usize_unsuffixed(max_len);
        quote! {
            if bytes.len() <= #short_max {
                #definitions
                #scan
            } else {
                let from = start;
                #fallback
                ::core::option::Option::Some(from)
            }
        }
    };
    Some((
        quote! {
            #[inline]
            fn prefix_entry_start(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                #body
            }
        },
        quote! {
            assert!(from <= bytes.len(), "search start past the end of the haystack");
            let from = prefix_entry_start(bytes, from)?;
        },
    ))
}

/// Whether `emit_nfa` for `(root, program, opts)` installs a literal entry scan
/// that already covers any leading required-literal guard.
pub(super) fn has_literal_entry_scan(
    root: &Node,
    program: &PikeProgram,
    opts: &EmitContext,
) -> bool {
    let empty = TokenStream::new();
    let seed_scan = emit_seed_candidate_scan(root, program, opts);
    emit_literal_entry_start_scan(root, program, opts, seed_scan.as_ref(), &empty).is_some()
}

fn emit_literal_entry_start_scan(
    root: &Node,
    program: &PikeProgram,
    opts: &EmitContext,
    seed_scan: Option<&TokenStream>,
    fallback: &TokenStream,
) -> Option<(TokenStream, TokenStream)> {
    use super::analysis::{StartOpt, compute_start_opt, literal_needle, node_nullable};
    use super::plan::{RequiredContent, RequiredFact, RequiredPosition};

    if !opts.heuristics
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.right_to_left
        || node_nullable(root)
    {
        return None;
    }
    let start = compute_start_opt(root, opts.bytes);
    let literal_set = matches!(&start, StartOpt::Literals { .. });
    let needle_len = match &start {
        StartOpt::Literal(literal) => {
            literal_needle(opts.bytes, &literal.iter().collect::<String>()).len()
        }
        StartOpt::Literals { literals, .. } => literals
            .iter()
            .map(|literal| literal_needle(opts.bytes, literal).len())
            .min()?,
        _ => return None,
    };
    // A single byte alone is already covered by the program's entry scan.
    if needle_len <= 1 && (!literal_set || seed_scan.is_none()) {
        return None;
    }
    let required = RequiredFact {
        position: RequiredPosition::FixedOffset(0),
        content: RequiredContent::Literal {
            bytes: u32::try_from(needle_len).ok()?,
        },
        ..RequiredFact::UNFILTERED
    };
    let rt = &opts.runtime_path;
    let mut emitter = super::Emitter::new(rt.clone(), super::Dir::Forward, 0);
    emitter.bytes = opts.bytes;
    emitter.line_terminator = opts.line_terminator;
    let scan = super::next_start::build_next_start_selected(&emitter, root, rt, start, required);
    let (defs, prep, body) = (scan.defs, scan.prep, scan.body);
    let (defs, prep, body) = if literal_set {
        let seed_scan = seed_scan?;
        let short_max = Literal::u64_unsuffixed(SHORT_BAND_MAX_LEN);
        (
            seed_scan.clone(),
            quote! {
                let start = if bytes.len() > #short_max {
                    let from = start;
                    #fallback
                    from
                } else {
                    start
                };
            },
            quote! { seed_candidate(bytes, start) },
        )
    } else {
        (defs, prep, body)
    };
    let mut conditions = Vec::new();
    let mut state = program.start;
    for _ in 0..program.insts.len() {
        match program.insts[state as usize] {
            PikeInst::Save { next, .. } => state = next,
            PikeInst::Look { look, next } => {
                conditions.push(native_look_holds(look, opts, false));
                state = next;
            }
            _ => break,
        }
    }
    let body = if conditions.is_empty() {
        body
    } else {
        quote! {
            let mut start = start;
            loop {
                let pos = { #body }?;
                if #((#conditions))&&* {
                    break ::core::option::Option::Some(pos);
                }
                start = pos + 1;
            }
        }
    };
    Some((
        quote! {
            #[inline(always)]
            fn literal_entry_start(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                #defs
                #prep
                #body
            }
        },
        quote! {
            assert!(from <= bytes.len(), "search start past the end of the haystack");
            // Every match starts with this exact prefix. Keep the whole haystack
            // and let the same unanchored VM recover after a false prefix hit.
            let from = literal_entry_start(bytes, from)?;
        },
    ))
}

/// Emit `seed_candidate(bytes, start)`, the next position at or after `start`
/// where a prefix literal of every match begins.
///
/// A Pike walk seeds a thread only at those positions. A start where no match
/// begins cannot change the leftmost-first result, because any thread it adds
/// has the same future as the higher-priority thread that holds its state.
fn emit_seed_candidate_scan(
    root: &Node,
    program: &PikeProgram,
    opts: &EmitContext,
) -> Option<TokenStream> {
    use super::analysis::{StartOpt, compute_start_opt, literal_needle, node_nullable};
    use super::plan::{RequiredContent, RequiredFact, RequiredPosition};

    if !opts.heuristics
        || opts.forced_backend.is_some()
        || opts.forced_operation.is_some()
        || opts.right_to_left
        || node_nullable(root)
    {
        return None;
    }
    let start = compute_start_opt(root, opts.bytes);
    // Case-insensitive literals match variants of these bytes, so only an
    // exact literal can say which bytes follow it.
    let (needles, exact) = match &start {
        StartOpt::Literal(literal) => (
            vec![literal_needle(
                opts.bytes,
                &literal.iter().collect::<String>(),
            )],
            true,
        ),
        StartOpt::Literals { literals, ci } => (
            literals
                .iter()
                .map(|literal| literal_needle(opts.bytes, literal))
                .collect::<Vec<_>>(),
            !ci,
        ),
        _ => return None,
    };
    let shortest = needles.iter().map(Vec::len).min()?;
    if shortest == 0 {
        return None;
    }
    let required = RequiredFact {
        position: RequiredPosition::FixedOffset(0),
        content: RequiredContent::Literal {
            bytes: u32::try_from(shortest).ok()?,
        },
        ..RequiredFact::UNFILTERED
    };
    let rt = &opts.runtime_path;
    let mut emitter = super::Emitter::new(rt.clone(), super::Dir::Forward, 0);
    emitter.bytes = opts.bytes;
    emitter.line_terminator = opts.line_terminator;
    let scan = super::next_start::build_next_start_selected(&emitter, root, rt, start, required);
    let (defs, prep, body) = (scan.defs, scan.prep, scan.body);
    let follows: Vec<Option<[u64; 4]>> = if exact {
        needles
            .iter()
            .map(|needle| literal_follow_bytes(program, needle))
            .collect()
    } else {
        Vec::new()
    };
    let mut look_conditions = Vec::new();
    let mut state = program.start;
    for _ in 0..program.insts.len() {
        match program.insts[state as usize] {
            PikeInst::Save { next, .. } => state = next,
            PikeInst::Look { look, next } => {
                look_conditions.push(native_look_holds(look, opts, false));
                state = next;
            }
            _ => break,
        }
    }
    let no_follows = follows.iter().all(Option::is_none);
    if shortest == 1 && no_follows {
        return None;
    }
    if no_follows {
        if look_conditions.is_empty() {
            return Some(quote! {
                #[inline]
                fn seed_candidate(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                    #defs
                    #prep
                    #body
                }
            });
        }
        return Some(quote! {
            #[inline]
            fn seed_candidate(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                #defs
                let mut start = start;
                loop {
                    let pos = {
                        #prep
                        #body
                    }?;
                    if #((#look_conditions))&&* {
                        return ::core::option::Option::Some(pos);
                    }
                    start = pos + 1;
                }
            }
        });
    }
    // A literal hit whose next byte no match can take there seeds a thread
    // that dies one byte later. Skipping it spares the walk's start closure.
    let mut firsts: Vec<u8> = needles.iter().map(|needle| needle[0]).collect();
    firsts.sort_unstable();
    firsts.dedup();
    let arms = firsts.into_iter().map(|first| {
        let tests = needles
            .iter()
            .zip(&follows)
            .filter(|(needle, _)| needle[0] == first)
            .map(|(needle, follow)| {
                let len = Literal::usize_unsuffixed(needle.len());
                let literal = Literal::byte_string(needle);
                let Some(set) = follow else {
                    return quote! {
                        if rest.starts_with(#literal) {
                            return (0, true);
                        }
                    };
                };
                let set = set.map(Literal::u64_suffixed);
                let skip = Literal::usize_unsuffixed(literal_skip(needle, &needles));
                quote! {
                    if rest.starts_with(#literal) {
                        if rest.get(#len).is_none_or(|byte| {
                            static FOLLOW: [u64; 4] = [#(#set),*];
                            (FOLLOW[usize::from(*byte >> 6)] >> (*byte & 63)) & 1 != 0
                        }) {
                            return (0, true);
                        }
                        skip = skip.max(#skip);
                        hit = true;
                    }
                }
            });
        let first = Literal::u8_unsuffixed(first);
        quote! { ::core::option::Option::Some(#first) => { #(#tests)* } }
    });
    let look_check = if look_conditions.is_empty() {
        quote! { true }
    } else {
        quote! { #((#look_conditions))&&* }
    };
    let dense_gap = Literal::usize_unsuffixed(SEED_DENSE_GAP);
    Some(quote! {
        #[inline]
        fn seed_candidate(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
            #[inline]
            fn literal_candidate(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                #defs
                #prep
                #body
            }
            #[inline(always)]
            fn leading_looks_hold(bytes: &[u8], pos: usize) -> bool {
                let _ = (bytes, pos);
                #look_check
            }
            // Zero when a seed starts at `at`, or else how far the next one
            // starts at least, and whether a literal starts at `at`. Inlined
            // into the dense walk, it keeps the walk's state in registers.
            #[inline(always)]
            fn seed_step(bytes: &[u8], at: usize) -> (usize, bool) {
                let rest = &bytes[at..];
                let mut skip = 1;
                let mut hit = false;
                match rest.first().copied() {
                    #(#arms)*
                    _ => {}
                }
                (skip, hit)
            }
            let mut start = start;
            let mut last_hit = usize::MAX;
            loop {
                let at = literal_candidate(bytes, start)?;
                let (step, hit) = seed_step(bytes, at);
                if step == 0 && leading_looks_hold(bytes, at) {
                    return ::core::option::Option::Some(at);
                }
                let mut next = at + step.max(1);
                if hit {
                    let mut last = at;
                    if last_hit != usize::MAX && at - last_hit < #dense_gap {
                        // While the literal hits come dense, testing each
                        // byte costs less than restarting the scan after
                        // every hit. A prefilter candidate that is no
                        // literal does not count.
                        while next < bytes.len() && next - last < #dense_gap {
                            let (step, hit) = seed_step(bytes, next);
                            if step == 0 && leading_looks_hold(bytes, next) {
                                return ::core::option::Option::Some(next);
                            }
                            if hit {
                                last = next;
                            }
                            next += step.max(1);
                        }
                    }
                    last_hit = last;
                }
                start = next;
            }
        }
    })
}

/// The bytes a seed scan tests in place after a rejected literal hit, when
/// the hit came this close to the previous rejected hit.
const SEED_DENSE_GAP: usize = 16;

/// The least shift after a hit of `needle` at which any of `needles` can
/// start, given the bytes of `needle`.
fn literal_skip(needle: &[u8], needles: &[Vec<u8>]) -> usize {
    (1..needle.len())
        .find(|&shift| {
            let tail = &needle[shift..];
            needles
                .iter()
                .any(|other| other.starts_with(tail) || tail.starts_with(other))
        })
        .unwrap_or(needle.len())
}

/// The bytes that can follow `needle` in a match that begins with it, or
/// `None` when that is not known.
///
/// It is not known when a match can end inside `needle`, when an assertion
/// decides what follows, or when `program` cannot take `needle` at all. The
/// set over-approximates, because it keeps every state the closure reaches.
fn literal_follow_bytes(program: &PikeProgram, needle: &[u8]) -> Option<[u64; 4]> {
    fn edges(program: &PikeProgram, mut stack: Vec<u32>) -> Option<Vec<(u8, u8, u32)>> {
        let mut seen = vec![false; program.insts.len()];
        let mut edges = Vec::new();
        while let Some(state) = stack.pop() {
            let index = state as usize;
            if core::mem::replace(&mut seen[index], true) {
                continue;
            }
            match &program.insts[index] {
                PikeInst::Byte { lo, hi, next } => edges.push((*lo, *hi, *next)),
                PikeInst::Split {
                    off,
                    len,
                    zero_progress_exit,
                } => {
                    let off = *off as usize;
                    stack.extend_from_slice(&program.splits[off..off + *len as usize]);
                    stack.extend(*zero_progress_exit);
                }
                PikeInst::Save { next, .. } => stack.push(*next),
                PikeInst::Look { .. } | PikeInst::Match => return None,
            }
        }
        Some(edges)
    }

    let mut live = edges(program, vec![program.start])?;
    for &byte in needle {
        let next: Vec<u32> = live
            .iter()
            .filter(|&&(lo, hi, _)| (lo..=hi).contains(&byte))
            .map(|&(_, _, next)| next)
            .collect();
        if next.is_empty() {
            return None;
        }
        live = edges(program, next)?;
    }
    let mut set = [0u64; 4];
    for (lo, hi, _) in live {
        for byte in lo..=hi {
            set[usize::from(byte >> 6)] |= 1 << (byte & 63);
        }
    }
    (set != [u64::MAX; 4]).then_some(set)
}

/// Return the candidate setup, the idle skip, and the seed condition of a
/// Pike walk.
fn seed_schedule(
    program: &PikeProgram,
    rt: &TokenStream,
    seeds_len: &TokenStream,
    seed_scan: Option<&TokenStream>,
) -> (TokenStream, TokenStream, TokenStream) {
    let gate = seed_gate(program);
    let Some(scan) = seed_scan else {
        let (setup, idle) = emit_idle_start_scan(program, rt, seeds_len);
        return (setup, idle, gate);
    };
    (
        quote! {
            #scan
            let mut next_candidate = seed_candidate(bytes, at).unwrap_or(usize::MAX);
        },
        quote! {
            if best.is_none() {
                if next_candidate < pos {
                    next_candidate = seed_candidate(bytes, pos).unwrap_or(usize::MAX);
                }
                if #seeds_len == 0 {
                    if next_candidate == usize::MAX {
                        break;
                    }
                    pos = next_candidate;
                }
            }
        },
        quote! { pos == next_candidate && #gate },
    )
}

fn emit_entry_start_scan(program: &PikeProgram, rt: &TokenStream) -> TokenStream {
    let byte_scan = (!string_anchored(program))
        .then(|| start_byte_scan(program, rt, &quote! { from }, false))
        .flatten();
    let Some((_, member, scan)) = byte_scan else {
        return anchor_start_candidate(program, rt, &quote! { from }).map_or_else(
            TokenStream::new,
            |candidate| {
                quote! {
                    assert!(from <= bytes.len(), "search start past the end of the haystack");
                    let from = (#candidate)?;
                }
            },
        );
    };
    quote! {
        assert!(from <= bytes.len(), "search start past the end of the haystack");
        let scan_from = if bytes.get(from).is_some_and(|byte| #member) {
            from
        } else {
            #scan
        };
        if scan_from == bytes.len() {
            return ::core::option::Option::None;
        }
        let from = scan_from;
    }
}

/// Emit a `BYTE_EDGES` table of `(lo, hi, next)` byte edges indexed by state.
///
/// Wide walks read byte edges as data. Inline per-state comparisons depend
/// only on the current byte, so LLVM hoists every one of them out of the
/// closure loop and each position pays for the whole program instead of the
/// live states. Entries for non-byte states hold an empty range.
fn byte_edge_table(program: &PikeProgram) -> TokenStream {
    let n = Literal::usize_unsuffixed(program.insts.len());
    let entries = program.insts.iter().map(|inst| {
        if let PikeInst::Byte { lo, hi, next } = inst {
            let lo = Literal::u8_unsuffixed(*lo);
            let hi = Literal::u8_unsuffixed(*hi);
            let next = Literal::u32_unsuffixed(*next);
            quote! { (#lo, #hi, #next) }
        } else {
            quote! { (1, 0, 0) }
        }
    });
    quote! {
        static BYTE_EDGES: [(u8, u8, u32); #n] = [#(#entries),*];
    }
}

/// Emit the capture-erased Pike walk with every program instruction embedded
/// directly in the generated control flow.
///
/// The algorithm follows the reference `find_span` loop. Small programs use
/// stack arrays, and wide programs reuse heap-backed work buffers. The stack
/// capacity is a compile-time upper bound: all initial seeds, plus every
/// epsilon edge that can be pushed while each state is expanded at most once
/// in an epoch.
fn emit_pike_direct_walk(
    program: &PikeProgram,
    opts: &EmitContext,
    seed_scan: Option<&TokenStream>,
) -> TokenStream {
    if program.insts.len() <= DIRECT_STATE_THRESHOLD
        && program.positional_look
        && let Some(walk) = emit_acyclic_span_walk(program, opts, seed_scan)
    {
        return walk;
    }
    let rt = &opts.runtime_path;
    let n = program.insts.len();
    let seeds_capacity = n + 1;
    let stack_capacity = seeds_capacity
        + program
            .insts
            .iter()
            .map(|inst| match inst {
                PikeInst::Split { len, .. } => *len as usize,
                PikeInst::Look { .. } | PikeInst::Save { .. } => 1,
                PikeInst::Byte { .. } | PikeInst::Match => 0,
            })
            .sum::<usize>();
    let heap = n > DIRECT_STATE_THRESHOLD;
    let (_, epoch_zero) = native_epoch_type(n);
    let (workspace_ty, workspace_new) = native_span_workspace_spec(program, rt);
    let (visited_buffer, seeds_buffer, stack_buffer) = if heap {
        (TokenStream::new(), TokenStream::new(), TokenStream::new())
    } else {
        (
            native_work_buffer(quote! { #epoch_zero }, n, false, rt),
            native_work_buffer(quote! { (0u32, 0usize) }, seeds_capacity, false, rt),
            native_work_buffer(quote! { (0u32, 0usize) }, stack_capacity, false, rt),
        )
    };
    let list = |name: &str| {
        let list = Ident::new(name, Span::call_site());
        let len = Ident::new(&format!("{name}_len"), Span::call_site());
        (list, len)
    };
    let push = |name: &str, value: TokenStream| {
        let (list, len) = list(name);
        if heap {
            quote! { #list.push(#value); }
        } else {
            quote! {
                #list[#len] = #value;
                #len += 1;
            }
        }
    };
    let reset = |name: &str| {
        let (list, len) = list(name);
        if heap {
            quote! { #list.clear(); }
        } else {
            quote! { let mut #len = 0usize; }
        }
    };
    let length = |name: &str| {
        let (list, len) = list(name);
        if heap {
            quote! { #list.len() }
        } else {
            quote! { #len }
        }
    };
    let stack_pop = if heap {
        quote! { stack.pop() }
    } else {
        quote! {
            if stack_len > 0 {
                stack_len -= 1;
                ::core::option::Option::Some(stack[stack_len])
            } else {
                ::core::option::Option::None
            }
        }
    };
    let workspace_defs = heap.then(|| {
        quote! {
            #[inline]
            fn direct_find_span(bytes: &[u8], at: usize) -> ::core::option::Option<(usize, usize)> {
                #workspace_ty::with_reused(#workspace_new, |workspace| {
                    direct_find_span_with_workspace(bytes, at, workspace)
                })
            }
        }
    });
    let (walk_name, workspace_arg, buffers) = if heap {
        (
            quote! { direct_find_span_with_workspace },
            quote! { workspace: &mut #workspace_ty, },
            quote! {
                let visited = &mut workspace.visited;
                let epoch = &mut workspace.epoch;
                let mut seeds = &mut workspace.seeds;
                let mut next_seeds = &mut workspace.next_seeds;
                let mut stack = &mut workspace.stack;
            },
        )
    } else {
        (
            quote! { direct_find_span },
            TokenStream::new(),
            quote! {
                let mut visited = #visited_buffer;
                let mut current_epoch = #epoch_zero;
                let epoch = &mut current_epoch;
                let mut seeds = #seeds_buffer;
                let mut next_seeds = #seeds_buffer;
                let mut stack = #stack_buffer;
            },
        )
    };
    let start = Literal::u32_unsuffixed(program.start);
    let utf8 = if opts.bytes {
        quote!(false)
    } else {
        quote!(true)
    };

    let closure_arms = program
        .insts
        .iter()
        .enumerate()
        .filter(|(_, inst)| !heap || !matches!(inst, PikeInst::Byte { .. }))
        .map(|(id, inst)| {
            let id = Literal::u32_unsuffixed(id as u32);
            let body = match inst {
                PikeInst::Byte { lo, hi, next } => {
                    let lo = Literal::u8_unsuffixed(*lo);
                    let hi = Literal::u8_unsuffixed(*hi);
                    let next = Literal::u32_unsuffixed(*next);
                    quote! {
                        byte.is_some_and(|byte| #lo <= byte && byte <= #hi)
                            .then_some((#next, start))
                    }
                }
                PikeInst::Split { off, len, .. } => {
                    let targets = program.splits[*off as usize..(*off + *len) as usize]
                        .iter()
                        .rev()
                        .map(|target| Literal::u32_unsuffixed(*target));
                    let pushes = targets.map(|target| push("stack", quote! { (#target, start) }));
                    quote! { #(#pushes)* }
                }
                PikeInst::Look { look, next } => {
                    let holds = native_look_holds(*look, opts, false);
                    let next = Literal::u32_unsuffixed(*next);
                    let push = push("stack", quote! { (#next, start) });
                    quote! {
                        if #holds {
                            #push
                        }
                    }
                }
                PikeInst::Save { next, .. } => {
                    let next = Literal::u32_unsuffixed(*next);
                    push("stack", quote! { (#next, start) })
                }
                PikeInst::Match => quote! {
                    best = ::core::option::Option::Some((start, pos));
                    break;
                },
            };
            let body = if matches!(inst, PikeInst::Byte { .. } | PikeInst::Match) {
                body
            } else {
                quote! { #body ::core::option::Option::None }
            };
            quote!(#id => { #body })
        });

    let reset_seeds = reset("seeds");
    let reset_next_seeds = reset("next_seeds");
    let reset_stack = reset("stack");
    let seeds_len = length("seeds");
    let (seed_init, start_scan, seed_gate) = seed_schedule(program, rt, &seeds_len, seed_scan);
    let push_seed = push("seeds", quote! { (#start, pos) });
    let push_next_seed = push("next_seeds", quote! { seed });
    let promote_next_seeds = if heap {
        TokenStream::new()
    } else {
        quote! { seeds_len = next_seeds_len; }
    };
    let (edge_table, default_arm) = if heap {
        (
            byte_edge_table(program),
            quote! {
                _ => {
                    let (lo, hi, next) = BYTE_EDGES[idx];
                    byte.is_some_and(|byte| lo <= byte && byte <= hi)
                        .then_some((next, start))
                }
            },
        )
    } else {
        (
            TokenStream::new(),
            quote! { _ => ::core::unreachable!("direct Pike program has no such state"), },
        )
    };

    quote! {
        #workspace_defs
        #[inline]
        fn #walk_name(
            bytes: &[u8],
            at: usize,
            #workspace_arg
        ) -> ::core::option::Option<(usize, usize)> {
            assert!(at <= bytes.len(), "search start past the end of the haystack");
            #edge_table
            #buffers
            #reset_seeds
            let mut best = ::core::option::Option::None;
            let mut pos = at;
            #seed_init

            loop {
                #start_scan
                let starts_here = !#utf8
                    || bytes.get(pos).is_none_or(|byte| byte & 0xC0 != 0x80);
                if best.is_none() && starts_here && #seed_gate {
                    #push_seed
                }
                if #seeds_len == 0 {
                    if best.is_some() || pos >= bytes.len() {
                        break;
                    }
                    pos += 1;
                    continue;
                }

                *epoch = epoch.wrapping_add(1);
                if *epoch == 0 {
                    visited.fill(0);
                    *epoch = 1;
                }
                let byte = bytes.get(pos).copied();
                #reset_next_seeds
                #reset_stack
                let mut seed_index = 0usize;
                loop {
                    // Finish each seed's descendants before the next seed so
                    // a match retains only higher-priority continuations.
                    let (state, start) = if let ::core::option::Option::Some(entry) = #stack_pop {
                        entry
                    } else if seed_index < #seeds_len {
                        let seed = seeds[seed_index];
                        seed_index += 1;
                        seed
                    } else {
                        break;
                    };
                    let idx = state as usize;
                    if visited[idx] == *epoch {
                        continue;
                    }
                    visited[idx] = *epoch;
                    let next_seed = match state {
                        #(#closure_arms,)*
                        #default_arm
                    };
                    if let ::core::option::Option::Some(seed) = next_seed {
                        #push_next_seed
                    }
                }

                if pos >= bytes.len() {
                    break;
                }
                ::core::mem::swap(&mut seeds, &mut next_seeds);
                #promote_next_seeds
                pos += 1;
            }
            best
        }
    }
}

/// A finite epsilon/byte DAG needs no thread arrays or visited epochs.
fn emit_acyclic_span_walk(
    program: &PikeProgram,
    opts: &EmitContext,
    seed_scan: Option<&TokenStream>,
) -> Option<TokenStream> {
    fn acyclic(program: &PikeProgram, state: u32, marks: &mut [u8]) -> bool {
        match marks[state as usize] {
            1 => return false,
            2 => return true,
            _ => {}
        }
        marks[state as usize] = 1;
        let valid = match program.insts[state as usize] {
            PikeInst::Byte { next, .. }
            | PikeInst::Look { next, .. }
            | PikeInst::Save { next, .. } => acyclic(program, next, marks),
            PikeInst::Split {
                off,
                len,
                zero_progress_exit,
            } => {
                zero_progress_exit.is_none()
                    && program.splits[off as usize..(off + len) as usize]
                        .iter()
                        .all(|&next| acyclic(program, next, marks))
            }
            PikeInst::Match => true,
        };
        marks[state as usize] = 2;
        valid
    }
    if !acyclic(program, program.start, &mut vec![0; program.insts.len()]) {
        return None;
    }
    let rt = &opts.runtime_path;
    let state_fn = |state: u32| Ident::new(&format!("span_state_{state}"), Span::call_site());
    let functions = program.insts.iter().enumerate().map(|(state, inst)| {
        let name = state_fn(state as u32);
        let body = match inst {
            PikeInst::Match => quote! { ::core::option::Option::Some(pos) },
            PikeInst::Save { next, .. } => {
                let next = state_fn(*next);
                quote! { #next(bytes, pos) }
            }
            PikeInst::Byte { lo, hi, next } => {
                let lo = Literal::u8_unsuffixed(*lo);
                let hi = Literal::u8_unsuffixed(*hi);
                let next = state_fn(*next);
                quote! {
                    if bytes.get(pos).is_some_and(|&byte| #lo <= byte && byte <= #hi) {
                        #next(bytes, pos + 1)
                    } else {
                        ::core::option::Option::None
                    }
                }
            }
            PikeInst::Look { look, next } => {
                let condition = native_look_holds(*look, opts, false);
                let next = state_fn(*next);
                quote! {
                    if #condition { #next(bytes, pos) }
                    else { ::core::option::Option::None }
                }
            }
            PikeInst::Split { off, len, .. } => {
                let targets = program.splits[*off as usize..(*off + *len) as usize]
                    .iter()
                    .map(|&next| state_fn(next));
                quote! {
                    #(
                        if let ::core::option::Option::Some(end) = #targets(bytes, pos) {
                            return ::core::option::Option::Some(end);
                        }
                    )*
                    ::core::option::Option::None
                }
            }
        };
        quote! {
            #[inline]
            fn #name(bytes: &[u8], pos: usize) -> ::core::option::Option<usize> {
                #body
            }
        }
    });
    let entry = state_fn(program.start);
    let anchor_candidate = anchor_start_candidate(program, rt, &quote! { from });
    let (candidate_defs, candidate_setup, next_pos) = if let Some(candidate) = anchor_candidate {
        (
            TokenStream::new(),
            TokenStream::new(),
            quote! { let pos = (#candidate)?; },
        )
    } else if !string_anchored(program)
        && let Some(seed_scan) = seed_scan
    {
        (
            seed_scan.clone(),
            TokenStream::new(),
            quote! { let pos = seed_candidate(bytes, from)?; },
        )
    } else if !string_anchored(program)
        && let Some((setup, member, scan)) = start_byte_scan(program, rt, &quote! { from }, true)
    {
        (
            TokenStream::new(),
            setup,
            quote! {
                let pos = if bytes.get(from).is_some_and(|byte| #member) {
                    from
                } else {
                    let next = #scan;
                    if next == bytes.len() {
                        return ::core::option::Option::None;
                    }
                    next
                };
            },
        )
    } else {
        (
            TokenStream::new(),
            TokenStream::new(),
            quote! { let pos = from; },
        )
    };
    let utf8 = !opts.bytes;
    Some(quote! {
        #(#functions)*
        #candidate_defs
        #[inline]
        fn direct_find_span(
            bytes: &[u8],
            at: usize,
        ) -> ::core::option::Option<(usize, usize)> {
            assert!(at <= bytes.len(), "search start past the end of the haystack");
            #candidate_setup
            let mut from = at;
            loop {
                #next_pos
                if let ::core::option::Option::Some(end) = #entry(bytes, pos) {
                    return ::core::option::Option::Some((pos, end));
                }
                if pos == bytes.len() {
                    return ::core::option::Option::None;
                }
                from = #rt::onepass_next_start(bytes, pos, #utf8);
            }
        }
    })
}

/// Emit the tagged Pike walk as direct state dispatch with bounded capture
/// history storage.
///
/// This is the runtime helper's `find_span_captures` and `close_tagged`
/// algorithm with program fields embedded in branches. The two stamp arrays,
/// restore frames, and replay walk are retained verbatim: direct lowering
/// changes representation, not branch priority or capture semantics.
fn emit_pike_direct_tagged_walk(
    program: &PikeProgram,
    opts: &EmitContext,
    nslots: usize,
    seed_scan: Option<&TokenStream>,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let state_count = program.insts.len();
    let heap = state_count > DIRECT_TAGGED_STATE_THRESHOLD;
    let seeds_len = if heap {
        quote! { seeds_states.len() }
    } else {
        quote! { seeds_len }
    };
    let (seed_init, start_scan, seed_gate) = seed_schedule(program, rt, &seeds_len, seed_scan);
    let thread_capacity = state_count + 1;
    let frame_pushes = program
        .insts
        .iter()
        .map(|inst| match inst {
            PikeInst::Split { len, .. } => *len as usize + 1,
            PikeInst::Look { .. } => 1,
            PikeInst::Save { .. } => 2,
            PikeInst::Byte { .. } | PikeInst::Match => 0,
        })
        .sum::<usize>();
    // Each state can be expanded once by the ordinary walk and once by the
    // bounded replay walk. Counting every frame either expansion can push is
    // a conservative compile-time bound on simultaneous stack occupancy.
    let frame_capacity = 1 + 2 * (frame_pushes + state_count);

    let (_, epoch_zero) = native_epoch_type(state_count);
    let visited_buffer = native_work_buffer(quote! { #epoch_zero }, state_count, heap, rt);
    let closed_indices_buffer = native_work_buffer(quote! { 0u32 }, state_count, heap, rt);
    let nslots_lit = Literal::usize_unsuffixed(nslots);
    // Heap work lists start empty with a small reservation and grow with the
    // live threads, so a call pays for the threads it reaches rather than for
    // the program's worst case.
    let list_buffer = |initial: TokenStream, capacity: usize, width: usize| {
        if heap {
            let reserve = Literal::usize_unsuffixed(capacity.min(HEAP_LIST_RESERVE) * width);
            quote! { #rt::Vec::with_capacity(#reserve) }
        } else {
            native_work_buffer(initial, capacity * width, false, rt)
        }
    };
    let frame_buffer = list_buffer(quote! { #rt::DirectFrame::Visit(0) }, frame_capacity, 1);
    let states_buffer = list_buffer(quote! { 0u32 }, thread_capacity, 1);
    let closed_states_buffer = list_buffer(quote! { 0u32 }, state_count, 1);
    let none = quote! { ::core::option::Option::<usize>::None };
    let slots_buffer = list_buffer(none.clone(), thread_capacity, nslots);
    let closed_slots_buffer = list_buffer(none, state_count, nslots);
    let push_frame = |frame: TokenStream| {
        if heap {
            quote! { stack.push(#frame); }
        } else {
            quote! {
                stack[stack_len] = #frame;
                stack_len += 1;
            }
        }
    };
    let closed_len = if heap {
        quote! { closed_states.len() }
    } else {
        quote! { closed_len }
    };
    let start = Literal::u32_unsuffixed(program.start);
    let (_, _, _, flat_arg_c) = program.flat_arrays();
    let utf8 = if opts.bytes {
        quote!(false)
    } else {
        quote!(true)
    };

    let duplicate_arms = program.insts.iter().enumerate().filter_map(|(id, inst)| {
        let replay = flat_arg_c[id] & (1 << 31) != 0;
        let id = Literal::u32_unsuffixed(id as u32);
        let action = if replay {
            let push = push_frame(quote! { #rt::DirectFrame::Revisit(state) });
            quote! {
                if !revisit {
                    #push
                }
            }
        } else if let PikeInst::Split {
            zero_progress_exit: Some(exit),
            ..
        } = inst
        {
            let exit = Literal::u32_unsuffixed(*exit);
            let push = push_frame(quote! { #rt::DirectFrame::Visit(#exit) });
            quote! {
                if !revisit {
                    #push
                }
            }
        } else {
            TokenStream::new()
        };
        (!action.is_empty()).then(|| quote!(#id => { #action }))
    });

    let follow = |next: u32| {
        let next = Literal::u32_unsuffixed(next);
        quote! {
            if revisit {
                #rt::DirectFrame::Revisit(#next)
            } else {
                #rt::DirectFrame::Visit(#next)
            }
        }
    };
    let byte_ids: Vec<_> = program
        .insts
        .iter()
        .enumerate()
        .filter(|(_, inst)| matches!(inst, PikeInst::Byte { .. }))
        .map(|(id, _)| Literal::u32_unsuffixed(id as u32))
        .collect();
    let first_byte = program
        .insts
        .iter()
        .position(|inst| matches!(inst, PikeInst::Byte { .. }));
    let closure_arms = program
        .insts
        .iter()
        .enumerate()
        .filter(|(id, inst)| !matches!(inst, PikeInst::Byte { .. }) || Some(*id) == first_byte)
        .map(|(id, inst)| {
            let id_lit = Literal::u32_unsuffixed(id as u32);
            let replay = flat_arg_c[id] & (1 << 31) != 0;
            let body = match inst {
                PikeInst::Byte { .. } => {
                    let push_closed = if heap {
                        quote! {
                            closed_indices[state as usize] = closed_states.len() as u32;
                            closed_states.push(state);
                            closed_slots.extend_from_slice(&work);
                        }
                    } else {
                        quote! {
                            closed_states[closed_len] = state;
                            closed_indices[state as usize] = closed_len as u32;
                            let base = closed_len * #nslots_lit;
                            closed_slots[base..base + #nslots_lit].copy_from_slice(&work);
                            closed_len += 1;
                        }
                    };
                    quote! {
                        let previous = closed_indices[state as usize] as usize;
                        if revisit && previous < #closed_len && closed_states[previous] == state {
                            let base = previous * #nslots_lit;
                            closed_slots[base..base + #nslots_lit].copy_from_slice(&work);
                        } else {
                            #push_closed
                        }
                    }
                }
                PikeInst::Split {
                    off,
                    len,
                    zero_progress_exit,
                } => {
                    let zero_progress = if replay {
                        None
                    } else {
                        zero_progress_exit.map(|exit| {
                            let exit = Literal::u32_unsuffixed(exit);
                            let push = push_frame(quote! { #rt::DirectFrame::Revisit(#exit) });
                            quote! {
                                if revisit {
                                    #push
                                    continue 'closure;
                                }
                            }
                        })
                    };
                    let pushes = program.splits[*off as usize..(*off + *len) as usize]
                        .iter()
                        .rev()
                        .map(|target| push_frame(follow(*target)));
                    quote! {
                        #zero_progress
                        #(#pushes)*
                    }
                }
                PikeInst::Look { look, next } => {
                    let holds = native_look_holds(*look, opts, false);
                    let push = push_frame(follow(*next));
                    quote! {
                        if #holds {
                            #push
                        }
                    }
                }
                PikeInst::Save { slot, next } => {
                    let slot = Literal::usize_unsuffixed(*slot as usize);
                    let restore =
                        push_frame(quote! { #rt::DirectFrame::Restore(#slot, work[#slot]) });
                    let push = push_frame(follow(*next));
                    quote! {
                        #restore
                        work[#slot] = ::core::option::Option::Some(pos);
                        #push
                    }
                }
                PikeInst::Match => quote! {
                    matched = true;
                    break 'closure;
                },
            };
            let pattern = if matches!(inst, PikeInst::Byte { .. }) {
                quote!(#(#byte_ids)|*)
            } else {
                quote!(#id_lit)
            };
            quote!(#pattern => { #body })
        });

    let transition_arms = program
        .insts
        .iter()
        .enumerate()
        .filter(|_| !heap)
        .filter_map(|(id, inst)| {
            let PikeInst::Byte { lo, hi, next } = inst else {
                return None;
            };
            let id = Literal::u32_unsuffixed(id as u32);
            let lo = Literal::u8_unsuffixed(*lo);
            let hi = Literal::u8_unsuffixed(*hi);
            let next = Literal::u32_unsuffixed(*next);
            Some(quote! {
                #id => (#lo <= byte && byte <= #hi).then_some(#next)
            })
        });
    let (edge_table, transition_default) = if heap {
        (
            byte_edge_table(program),
            quote! {
                state => {
                    let (lo, hi, next) = BYTE_EDGES[state as usize];
                    (lo <= byte && byte <= hi).then_some(next)
                }
            },
        )
    } else {
        (
            TokenStream::new(),
            quote! {
                _ => ::core::unreachable!(
                    "direct tagged Pike closure contains a non-byte state"
                ),
            },
        )
    };

    let start_frame = quote! { #rt::DirectFrame::Visit(seeds_states[seed_index]) };
    let (seeds_len_decl, push_seed, reset_closed, reset_stack, stack_pop) = if heap {
        (
            TokenStream::new(),
            quote! {
                seeds_states.push(#start);
                seeds_slots.push(::core::option::Option::Some(pos));
                seeds_slots.extend_from_slice(
                    &[::core::option::Option::None; #nslots_lit - 1],
                );
            },
            quote! {
                closed_states.clear();
                closed_slots.clear();
            },
            quote! {
                stack.clear();
                stack.push(#start_frame);
            },
            quote! { stack.pop() },
        )
    } else {
        (
            quote! { let mut seeds_len = 0usize; },
            quote! {
                seeds_states[seeds_len] = #start;
                let base = seeds_len * #nslots_lit;
                seeds_slots[base..base + #nslots_lit].fill(::core::option::Option::None);
                seeds_slots[base] = ::core::option::Option::Some(pos);
                seeds_len += 1;
            },
            quote! { let mut closed_len = 0usize; },
            quote! {
                let mut stack_len = 1usize;
                stack[0] = #start_frame;
            },
            quote! {
                if stack_len > 0 {
                    stack_len -= 1;
                    ::core::option::Option::Some(stack[stack_len])
                } else {
                    ::core::option::Option::None
                }
            },
        )
    };
    let (reset_stepped, push_stepped, promote_stepped) = if heap {
        (
            quote! {
                stepped_states.clear();
                stepped_slots.clear();
            },
            quote! {
                stepped_states.push(next);
                stepped_slots.extend_from_slice(&closed_slots[source..source + #nslots_lit]);
            },
            TokenStream::new(),
        )
    } else {
        (
            quote! { let mut stepped_len = 0usize; },
            quote! {
                stepped_states[stepped_len] = next;
                let target = stepped_len * #nslots_lit;
                stepped_slots[target..target + #nslots_lit]
                    .copy_from_slice(&closed_slots[source..source + #nslots_lit]);
                stepped_len += 1;
            },
            quote! { seeds_len = stepped_len; },
        )
    };

    quote! {
        fn direct_find_span_captures(
            bytes: &[u8],
            at: usize,
            slots: &mut [::core::option::Option<usize>; #nslots_lit],
        ) -> ::core::option::Option<(usize, usize)> {
            assert!(at <= bytes.len(), "search start past the end of the haystack");
            #edge_table
            slots.fill(::core::option::Option::None);

            let mut visited = #visited_buffer;
            let mut revisited = #visited_buffer;
            let mut epoch = #epoch_zero;
            let mut stack = #frame_buffer;
            let mut work = [::core::option::Option::None; #nslots_lit];
            let mut seeds_states = #states_buffer;
            let mut seeds_slots = #slots_buffer;
            #seeds_len_decl
            let mut closed_states = #closed_states_buffer;
            let mut closed_indices = #closed_indices_buffer;
            let mut closed_slots = #closed_slots_buffer;
            let mut stepped_states = #states_buffer;
            let mut stepped_slots = #slots_buffer;
            let mut best = ::core::option::Option::None;
            let mut pos = at;
            #seed_init

            loop {
                #start_scan
                let starts_here = !#utf8
                    || bytes.get(pos).is_none_or(|byte| byte & 0xC0 != 0x80);
                if best.is_none() && starts_here && #seed_gate {
                    #push_seed
                }
                if #seeds_len == 0 {
                    if best.is_some() || pos >= bytes.len() {
                        break;
                    }
                    pos += 1;
                    continue;
                }

                epoch = epoch.wrapping_add(1);
                if epoch == 0 {
                    visited.fill(0);
                    revisited.fill(0);
                    epoch = 1;
                }
                #reset_closed
                let mut seed_index = 0usize;
                while seed_index < #seeds_len {
                    let seed_base = seed_index * #nslots_lit;
                    work.copy_from_slice(
                        &seeds_slots[seed_base..seed_base + #nslots_lit],
                    );
                    #reset_stack
                    let mut matched = false;
                    'closure: while let ::core::option::Option::Some(frame) = #stack_pop {
                        let (state, revisit) = match frame {
                            #rt::DirectFrame::Restore(slot, previous) => {
                                work[slot] = previous;
                                continue;
                            }
                            #rt::DirectFrame::Visit(state) => (state, false),
                            #rt::DirectFrame::Revisit(state) => (state, true),
                        };
                        let idx = state as usize;
                        let seen = if revisit {
                            revisited[idx] == epoch
                        } else {
                            visited[idx] == epoch
                        };
                        if seen {
                            match state {
                                #(#duplicate_arms,)*
                                _ => {}
                            }
                            continue;
                        }
                        if revisit {
                            revisited[idx] = epoch;
                        } else {
                            visited[idx] = epoch;
                        }
                        match state {
                            #(#closure_arms,)*
                            _ => ::core::unreachable!(
                                "direct tagged Pike program has no such state"
                            ),
                        }
                    }
                    if matched {
                        work[1] = ::core::option::Option::Some(pos);
                        slots.copy_from_slice(&work);
                        best = ::core::option::Option::Some((
                            work[0].unwrap_or(at),
                            pos,
                        ));
                        break;
                    }
                    seed_index += 1;
                }

                if pos >= bytes.len() {
                    break;
                }
                let byte = bytes[pos];
                #reset_stepped
                let mut i = 0usize;
                while i < #closed_len {
                    let next = match closed_states[i] {
                        #(#transition_arms,)*
                        #transition_default
                    };
                    if let ::core::option::Option::Some(next) = next {
                        let source = i * #nslots_lit;
                        #push_stepped
                    }
                    i += 1;
                }
                ::core::mem::swap(&mut seeds_states, &mut stepped_states);
                ::core::mem::swap(&mut seeds_slots, &mut stepped_slots);
                #promote_stepped
                pos += 1;
            }
            best
        }
    }
}

/// Native forward, capture, reverse, and Count entry points for a Pike program.
pub(super) fn emit_native_pike(
    program: &PikeProgram,
    opts: &EmitContext,
    count_shortcut: Option<&TokenStream>,
    seed_scan: Option<&TokenStream>,
) -> TokenStream {
    emit_native_pike_program(program, opts, count_shortcut, None, true, seed_scan)
}

pub(super) fn emit_native_pike_captures(program: &PikeProgram, opts: &EmitContext) -> TokenStream {
    emit_native_pike_program(program, opts, None, None, false, None)
}

fn emit_native_pike_with_span(
    program: &PikeProgram,
    opts: &EmitContext,
    span_shortcut: Option<&TokenStream>,
    seed_scan: Option<&TokenStream>,
) -> TokenStream {
    emit_native_pike_program(program, opts, None, span_shortcut, true, seed_scan)
}

fn emit_native_pike_program(
    program: &PikeProgram,
    opts: &EmitContext,
    count_shortcut: Option<&TokenStream>,
    span_shortcut: Option<&TokenStream>,
    span_and_count: bool,
    seed_scan: Option<&TokenStream>,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let compact = program.compact_reachable();
    let program = compact.as_ref().unwrap_or(program);
    let nslots = slot_count(program, opts);
    let nslots_lit = Literal::usize_unsuffixed(nslots);
    let tagged = program
        .insts
        .iter()
        .any(|inst| matches!(inst, PikeInst::Save { .. }));
    let span_walk =
        (span_and_count || !tagged).then(|| emit_pike_direct_walk(program, opts, seed_scan));
    let capture_walk =
        tagged.then(|| emit_pike_direct_tagged_walk(program, opts, nslots, seed_scan));
    let capture_body = if tagged {
        quote! {
            let mut captured = [::core::option::Option::None; #nslots_lit];
            let result = direct_find_span_captures(bytes, from, &mut captured)?;
            slots[..#nslots_lit].copy_from_slice(&captured);
            ::core::option::Option::Some(result)
        }
    } else {
        quote! {
            let (start, end) = direct_find_span(bytes, from)?;
            slots[0] = ::core::option::Option::Some(start);
            slots[1] = ::core::option::Option::Some(end);
            ::core::option::Option::Some((start, end))
        }
    };
    let span_body = span_shortcut.map_or_else(
        || quote! { direct_find_span(bytes, from) },
        |shortcut| quote! { (#shortcut)(bytes, from) },
    );
    let count_prepare = count_shortcut.map(|shortcut| quote! { let mut shortcut = #shortcut; });
    let count_probe = count_shortcut.map(|_| quote! {
        if let ::core::option::Option::Some(probe) = shortcut(bytes, from) {
            match probe {
                #rt::helpers::IndexedSpanShortcut::Match { start, end } => {
                    assert!(from <= start && start <= end && end <= bytes.len(),
                        "shortcut span outside the prepared search");
                    return ::core::option::Option::Some((start, end));
                }
                #rt::helpers::IndexedSpanShortcut::NoMatch => return ::core::option::Option::None,
                #rt::helpers::IndexedSpanShortcut::Prefix { start, at } => {
                    assert!(from <= start && start <= at && at < bytes.len(),
                        "shortcut prefix outside the prepared search");
                    let found = compact_find_span(bytes, at);
                    assert!(found.is_some_and(|(begin, end)| begin == at && end > at),
                        "shortcut prefix did not retain its promised nonempty match");
                    return found.map(|(_, end)| (start, end));
                }
            }
        }
    });
    let utf8 = !opts.bytes;
    let use_count_workspace =
        program.insts.len() > DIRECT_STATE_THRESHOLD && span_shortcut.is_none();
    let span_entry = span_and_count.then(|| quote! {
        #[inline]
        pub fn compact_find_span(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize)> {
            #span_body
        }
    });
    let count_entry = span_and_count.then(|| {
        if use_count_workspace {
            let (workspace_ty, workspace_args) = native_span_workspace_spec(program, rt);
            quote! {
                #[inline]
                pub fn compact_count_spans<F>(bytes: &[u8], min_len: usize, mut prepare: F) -> usize
                where F: ::core::ops::FnMut(&[u8], usize) -> ::core::option::Option<usize> {
                    if bytes.len() < min_len {
                        return 0;
                    }
                    #count_prepare
                    let first = match prepare(bytes, 0) {
                        ::core::option::Option::Some(from) => from,
                        ::core::option::Option::None => return 0,
                    };
                    #workspace_ty::with_reused(#workspace_args, |workspace| {
                        let mut first = ::core::option::Option::Some(first);
                        let mut compact_find_span = |bytes: &[u8], from: usize| {
                            direct_find_span_with_workspace(bytes, from, workspace)
                        };
                        #rt::count_spans(bytes, #utf8, min_len, |bytes, from| {
                            let from = match first.take() {
                                ::core::option::Option::Some(from) => from,
                                ::core::option::Option::None => prepare(bytes, from)?,
                            };
                            #count_probe
                            compact_find_span(bytes, from)
                        })
                    })
                }
            }
        } else {
            quote! {
                #[inline]
                pub fn compact_count_spans<F>(bytes: &[u8], min_len: usize, mut prepare: F) -> usize
                where F: ::core::ops::FnMut(&[u8], usize) -> ::core::option::Option<usize> {
                    #count_prepare
                    #rt::count_spans(bytes, #utf8, min_len, |bytes, from| {
                        let from = prepare(bytes, from)?;
                        #count_probe
                        compact_find_span(bytes, from)
                    })
                }
            }
        }
    });
    quote! {
        #span_walk
        #capture_walk
        #span_entry
        #[inline]
        pub fn compact_find_span_captures(
            bytes: &[u8], from: usize, slots: &mut [::core::option::Option<usize>],
        ) -> ::core::option::Option<(usize, usize)> {
            assert!(slots.len() >= #nslots_lit, "capture buffer is too short");
            slots.fill(::core::option::Option::None);
            #capture_body
        }
        #count_entry
    }
}

pub(super) fn emit_native_reverse_walk(program: &PikeProgram, opts: &EmitContext) -> TokenStream {
    let rt = &opts.runtime_path;
    let n = program.insts.len();
    let capacity = n
        + 1
        + program
            .insts
            .iter()
            .map(|inst| match inst {
                PikeInst::Split { len, .. } => *len as usize,
                _ => 1,
            })
            .sum::<usize>();
    let heap = n > DIRECT_STATE_THRESHOLD;
    let (_, epoch_zero) = native_epoch_type(n);
    let visited = native_work_buffer(quote! { #epoch_zero }, n, heap, rt);
    let list = |capacity: usize| {
        if heap {
            let reserve = Literal::usize_unsuffixed(capacity.min(HEAP_LIST_RESERVE));
            quote! { #rt::Vec::with_capacity(#reserve) }
        } else {
            native_work_buffer(quote! { 0u32 }, capacity, false, rt)
        }
    };
    let seeds = list(n + 1);
    let stack = list(capacity);
    let push = |list: &str, len: &str, value: TokenStream| {
        let list = Ident::new(list, Span::call_site());
        if heap {
            quote! { #list.push(#value); }
        } else {
            let len = Ident::new(len, Span::call_site());
            quote! {
                #list[#len] = #value;
                #len += 1;
            }
        }
    };
    let push_next = |value: TokenStream| push("next_seeds", "next_len", value);
    let push_stack = |value: TokenStream| push("stack", "stack_len", value);
    let start = Literal::u32_unsuffixed(program.start);
    let arms = program
        .insts
        .iter()
        .enumerate()
        .filter(|(_, inst)| !heap || !matches!(inst, PikeInst::Byte { .. }))
        .map(|(state, inst)| {
            let state = Literal::u32_unsuffixed(state as u32);
            let body = match inst {
                PikeInst::Byte { lo, hi, next } => {
                    let lo = Literal::u8_unsuffixed(*lo);
                    let hi = Literal::u8_unsuffixed(*hi);
                    let next = Literal::u32_unsuffixed(*next);
                    let push = push_next(quote! { #next });
                    quote! {
                        if byte.is_some_and(|byte| #lo <= byte && byte <= #hi) {
                            #push
                        }
                    }
                }
                PikeInst::Split { off, len, .. } => {
                    let pushes = program.splits[*off as usize..(*off + *len) as usize]
                        .iter()
                        .rev()
                        .map(|target| push_stack(quote! { #target }));
                    quote! { #(#pushes)* }
                }
                PikeInst::Look { look, next } => {
                    let holds = native_look_holds(*look, opts, true);
                    let push = push_stack(quote! { #next });
                    quote! { if #holds { #push } }
                }
                PikeInst::Save { next, .. } => push_stack(quote! { #next }),
                PikeInst::Match => quote! { best = ::core::option::Option::Some(pos); },
            };
            quote! { #state => { #body } }
        });
    let (edge_table, default_arm) = if heap {
        (
            byte_edge_table(program),
            quote! {
                _ => {
                    let (lo, hi, next) = BYTE_EDGES[index];
                    if byte.is_some_and(|byte| lo <= byte && byte <= hi) {
                        next_seeds.push(next);
                    }
                }
            },
        )
    } else {
        (
            TokenStream::new(),
            quote! { _ => ::core::unreachable!("native reverse program has no such state"), },
        )
    };
    let (init_seeds, load_stack, stack_pop, next_len, promote) = if heap {
        (
            quote! { seeds.push(#start); },
            quote! {
                stack.clear();
                stack.extend(seeds.iter().rev());
                next_seeds.clear();
            },
            quote! { stack.pop() },
            quote! { next_seeds.len() },
            TokenStream::new(),
        )
    } else {
        (
            quote! {
                seeds[0] = #start;
                let mut seeds_len = 1usize;
            },
            quote! {
                let mut stack_len = 0usize;
                for index in (0..seeds_len).rev() {
                    stack[stack_len] = seeds[index];
                    stack_len += 1;
                }
                let mut next_len = 0usize;
            },
            quote! {
                if stack_len != 0 {
                    stack_len -= 1;
                    ::core::option::Option::Some(stack[stack_len])
                } else {
                    ::core::option::Option::None
                }
            },
            quote! { next_len },
            quote! { seeds_len = next_len; },
        )
    };
    quote! {
        #[inline]
        pub fn compact_find_start(
            bytes: &[u8], end: usize, floor: usize,
        ) -> ::core::option::Option<usize> {
            assert!(end <= bytes.len(), "reverse search end past the end of the haystack");
            if floor > end { return ::core::option::Option::None; }
            #edge_table
            let mut visited = #visited;
            let mut epoch = #epoch_zero;
            let mut seeds = #seeds;
            let mut next_seeds = #seeds;
            let mut stack = #stack;
            #init_seeds
            let mut pos = end;
            let mut best = ::core::option::Option::None;
            loop {
                epoch = epoch.wrapping_add(1);
                if epoch == 0 { visited.fill(0); epoch = 1; }
                let byte = pos.checked_sub(1).and_then(|at| bytes.get(at)).copied();
                #load_stack
                while let ::core::option::Option::Some(state) = #stack_pop {
                    let index = state as usize;
                    if visited[index] == epoch { continue; }
                    visited[index] = epoch;
                    match state {
                        #(#arms,)*
                        #default_arm
                    }
                }
                if pos == floor || pos == 0 || #next_len == 0 { return best; }
                ::core::mem::swap(&mut seeds, &mut next_seeds);
                #promote
                pos -= 1;
            }
        }
    }
}

fn compact_byte_prefixes(program: &PikeProgram) -> Option<PikeProgram> {
    let mut incoming = vec![0usize; program.insts.len()];
    for inst in &program.insts {
        match *inst {
            PikeInst::Byte { next, .. }
            | PikeInst::Look { next, .. }
            | PikeInst::Save { next, .. } => {
                incoming[next as usize] += 1;
            }
            PikeInst::Split { off, len, .. } => {
                for &target in &program.splits[off as usize..(off + len) as usize] {
                    incoming[target as usize] += 1;
                }
            }
            PikeInst::Match => {}
        }
    }
    incoming[program.start as usize] += 1;
    let (_, _, _, arg_c) = program.flat_arrays();
    for (index, inst) in program.insts.iter().enumerate() {
        if matches!(inst, PikeInst::Split { .. } | PikeInst::Save { .. }) {
            let exit = arg_c[index] & !(1 << 31);
            if exit != 0 {
                incoming[(exit - 1) as usize] += 1;
            }
        }
    }
    let roots: Vec<_> = program
        .insts
        .iter()
        .enumerate()
        .filter_map(|(index, inst)| {
            matches!(inst, PikeInst::Split { len, zero_progress_exit: None, .. } if *len > 128)
                .then_some(index)
        })
        .collect();
    if roots.is_empty() {
        return None;
    }
    let mut compact = program.clone();
    let mut changed = false;
    let mut pending: Vec<_> = roots.into_iter().map(|index| (index, 0)).collect();
    while let Some((index, depth)) = pending.pop() {
        let PikeInst::Split {
            off,
            len,
            zero_progress_exit: None,
        } = compact.insts[index]
        else {
            continue;
        };
        let targets = compact.splits[off as usize..(off + len) as usize].to_vec();
        if !targets
            .iter()
            .all(|&target| matches!(compact.insts[target as usize], PikeInst::Byte { .. }))
        {
            continue;
        }
        let mut merged = Vec::new();
        let mut begin = 0;
        while begin < targets.len() {
            let first = targets[begin] as usize;
            let PikeInst::Byte { lo, hi, .. } = compact.insts[first] else {
                unreachable!()
            };
            let mut end = begin + 1;
            while end < targets.len()
                && matches!(compact.insts[targets[end] as usize], PikeInst::Byte { lo: other_lo, hi: other_hi, .. } if lo == other_lo && hi == other_hi)
            {
                end += 1;
            }
            if end - begin > 1
                && depth < 4
                && targets[begin..end]
                    .iter()
                    .all(|&target| incoming[target as usize] == 1)
            {
                // Reuse exclusively owned byte slots, leaving the planner's state bound intact.
                let split = targets[begin + 1] as usize;
                let off = u32::try_from(compact.splits.len()).expect("Pike split offset fits u32");
                for &target in &targets[begin..end] {
                    let PikeInst::Byte { next, .. } = compact.insts[target as usize] else {
                        unreachable!()
                    };
                    compact.splits.push(next);
                }
                compact.insts[split] = PikeInst::Split {
                    off,
                    len: u32::try_from(end - begin).expect("Pike split length fits u32"),
                    zero_progress_exit: None,
                };
                compact.insts[first] = PikeInst::Byte {
                    lo,
                    hi,
                    next: split as u32,
                };
                merged.push(first as u32);
                pending.push((split, depth + 1));
                changed = true;
            } else {
                merged.extend_from_slice(&targets[begin..end]);
            }
            begin = end;
        }
        if merged.len() != targets.len() {
            let off = u32::try_from(compact.splits.len()).expect("Pike split offset fits u32");
            let len = u32::try_from(merged.len()).expect("Pike split length fits u32");
            compact.splits.extend(merged);
            compact.insts[index] = PikeInst::Split {
                off,
                len,
                zero_progress_exit: None,
            };
        }
    }
    changed.then_some(compact)
}

#[cfg(test)]
mod prefix_tests {
    use super::*;
    use crate::char_class::CharClass;
    use crate::dfa::pike;

    #[test]
    fn conditional_prefixes_keep_short_accepts_and_distinct_first_byte_paths() {
        let cases: [(&str, &[&str]); 2] = [
            ("([A-H])(?:[2-8]|-[2-8])", &["A2", "A-2", "B8", "B-8"]),
            (
                "(?:A(?:[2-8]|-[2-8])|B(?:[c-h]|-[c-h]))",
                &["A2", "A-2", "Bc", "B-c", "Bh", "B-h"],
            ),
        ];
        for (index, (pattern, accepted)) in cases.into_iter().enumerate() {
            let root =
                crate::parser::parse(pattern, crate::builder::regex_options::RegexOptions::NONE)
                    .unwrap()
                    .root;
            for tagged in [false, true] {
                let program = if tagged {
                    pike::compile_tagged(&root, b'\n', false)
                } else {
                    pike::compile(&root, b'\n', false)
                }
                .unwrap();
                let groups = conditional_third_byte_masks(&program);
                let contains = |mask: &[u64; 4], byte: u8| {
                    mask[usize::from(byte >> 6)] >> (byte & 63) & 1 != 0
                };
                let allows = |text: &[u8]| {
                    groups.iter().all(|(second, third)| {
                        text.get(1).is_some_and(|&byte| {
                            !contains(second, byte)
                                || text.get(2).is_some_and(|&byte| contains(third, byte))
                        })
                    })
                };
                for text in accepted {
                    assert!(
                        allows(text.as_bytes()),
                        "{pattern}, tagged={tagged}, {text}"
                    );
                }
                if index == 0 {
                    assert!(!groups.is_empty());
                    assert!(!allows(b"A-H"));
                    assert!(!allows(b"A-"));
                }
            }
        }
    }

    #[test]
    fn confirmation_emits_only_the_capture_walk_dependency_closure() {
        let opts = EmitContext::for_test("Confirmation", "");
        let captured = Node::Capture {
            number: 1,
            name: None,
            child: Box::new(Node::One('a')),
        };
        for (root, tagged) in [(captured, true), (Node::One('a'), false)] {
            let program = if tagged {
                pike::compile_tagged(&root, b'\n', false)
            } else {
                pike::compile(&root, b'\n', false)
            }
            .unwrap();
            assert_eq!(
                program
                    .insts
                    .iter()
                    .any(|inst| matches!(inst, PikeInst::Save { .. })),
                tagged,
            );
            let confirmation = emit_native_pike_captures(&program, &opts).to_string();
            assert!(confirmation.contains("fn compact_find_span_captures"));
            assert!(!confirmation.contains("fn compact_find_span ("));
            assert!(!confirmation.contains("fn compact_count_spans"));
            assert_eq!(
                confirmation.contains("fn direct_find_span_captures"),
                tagged
            );
            assert_eq!(confirmation.contains("fn direct_find_span ("), !tagged);
        }
        crate::builder::regex_builder::native_tests::assert_parity(
            r"((a|aa)+)(a?)\z",
            &["", "a", "aa", "baaaa", "aaab", "éaaa"],
            crate::PlanBackend::Reverse,
        );
    }

    #[test]
    fn byte_prefix_compaction_preserves_planning_program_and_state_bound() {
        let mut class = CharClass::empty();
        for scalar in (0x1000..=0x1100).step_by(2) {
            let ch = char::from_u32(scalar).unwrap();
            class.push_range(ch, ch);
        }
        let original = pike::compile(&Node::Set(class.clone()), b'\n', false).unwrap();
        let unchanged = original.clone();
        let compact = compact_byte_prefixes(&original).unwrap();
        assert_eq!(original, unchanged);
        assert_eq!(compact.insts.len(), original.insts.len());
        let compact = compact.compact_reachable().unwrap();
        assert!(compact.insts.len() < original.insts.len());
        let members: String = (0x1000..=0x1100)
            .step_by(2)
            .map(|scalar| char::from_u32(scalar).unwrap())
            .collect();
        let pattern = format!("[{members}]");
        let haystacks: Vec<_> = (0xfff..=0x1101)
            .map(|scalar| char::from_u32(scalar).unwrap().to_string())
            .collect();
        let haystacks: Vec<_> = haystacks.iter().map(String::as_str).collect();
        crate::builder::regex_builder::native_tests::assert_parity(
            &pattern,
            &haystacks,
            crate::PlanBackend::Nfa,
        );
    }

    #[test]
    fn start_frontier_keeps_wide_and_unicode_bytes_and_declines_nullable_paths() {
        let mut class = CharClass::empty();
        class.push_range('0', '9');
        let wide = pike::compile(&Node::Set(class), b'\n', false).unwrap();
        assert_eq!(initial_start_bytes(&wide), Some((b'0'..=b'9').collect()));
        let unicode = pike::compile(&Node::One('\u{0661}'), b'\n', false).unwrap();
        assert_eq!(initial_start_bytes(&unicode), Some(vec![0xd9]));
        let nullable = pike::compile(
            &Node::Alternate(vec![Node::Empty, Node::One('x')]),
            b'\n',
            false,
        )
        .unwrap();
        assert_eq!(initial_start_bytes(&nullable), None);
    }

    #[test]
    fn prefix_masks_union_paths_and_stop_before_shorter_matches() {
        use crate::builder::regex_options::RegexOptions;
        use crate::parser::parse;

        for (pattern, expected) in [
            (
                "[xy]ab|[zw]cd",
                vec![b"wxyz".to_vec(), b"ac".to_vec(), b"bd".to_vec()],
            ),
            ("a|ab", vec![b"a".to_vec()]),
            ("(a?)*bc", vec![b"ab".to_vec(), b"abc".to_vec()]),
            (r"^([xy])\b[zw]", vec![b"xy".to_vec(), b"wz".to_vec()]),
            (
                "Жx|βy",
                vec![vec![0xce, 0xd0], vec![0x96, 0xb2], b"xy".to_vec()],
            ),
            ("a?", Vec::new()),
        ] {
            let root = parse(pattern, RegexOptions::NONE).unwrap().root;
            let program = pike::compile(&root, b'\n', false).unwrap();
            let actual: Vec<Vec<u8>> = initial_prefix_byte_masks(&program, 4)
                .into_iter()
                .map(|mask| {
                    (0..=u8::MAX)
                        .filter(|&byte| mask[usize::from(byte >> 6)] >> (byte & 63) & 1 != 0)
                        .collect()
                })
                .collect();
            assert_eq!(actual, expected, "{pattern}");
        }

        let root = parse(r"\x96[ab]", RegexOptions::NONE).unwrap().root;
        let raw = pike::compile(&root, b'\n', true).unwrap();
        assert_eq!(initial_start_bytes(&raw), Some(vec![0x96]));
        assert_eq!(initial_prefix_byte_masks(&raw, 4).len(), 2);

        let mut program = pike::compile(&Node::One('x'), b'\n', false).unwrap();
        let exit = program
            .insts
            .iter()
            .position(|inst| matches!(inst, PikeInst::Match))
            .unwrap() as u32;
        let start = program.insts.len() as u32;
        let off = program.splits.len() as u32;
        program.splits.push(program.start);
        program.insts.push(PikeInst::Split {
            off,
            len: 1,
            zero_progress_exit: Some(exit),
        });
        program.start = start;
        assert!(initial_prefix_byte_masks(&program, 4).is_empty());
        assert!(conditional_third_byte_masks(&program).is_empty());
    }

    #[test]
    fn wide_pike_program_emits_native_states_instead_of_runtime_instructions() {
        let mut class = CharClass::empty();
        for scalar in (0x1000..=0x1100).step_by(2) {
            let ch = char::from_u32(scalar).unwrap();
            class.push_range(ch, ch);
        }
        let program = pike::compile(&Node::Set(class), b'\n', false).unwrap();
        let unchanged = program.clone();
        let opts = EmitContext::for_test("Native", "");
        let wide = emit_native_pike(&program, &opts, None, None).to_string();
        let reverse = emit_native_reverse_walk(&program, &opts).to_string();
        assert!(wide.contains("match state"));
        assert!(reverse.contains("match state"));
        assert!(wide.contains("NativeSpanWorkspace :: with_reused"));
        for forbidden in [
            "static TAGS",
            "static ARG_",
            "PikeTables",
            "pike_find",
            "decode_u32s",
        ] {
            assert!(!wide.contains(forbidden), "{forbidden}");
            assert!(!reverse.contains(forbidden), "{forbidden}");
        }
        assert_eq!(program, unchanged);
        let small = pike::compile(&Node::One('a'), b'\n', false).unwrap();
        let small = emit_native_pike(&small, &opts, None, None).to_string();
        assert!(!small.contains("collect ::"));
    }
}
