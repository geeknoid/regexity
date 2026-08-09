//! Emitting a reverse-search matcher for a wholly end-constrained pattern
//! (P10).
//!
//! An exact `\z` anchor every accepting path passes through fixes the match's
//! end at a position the haystack alone determines. Searching forward for that
//! position the way the ordinary DFA tier's `find_end` does is exact but wasted
//! work: the answer is already known before a single byte of the haystack is
//! read. This module instead walks the *mirrored* pattern's automaton backward
//! from that known position directly.
//!
//! # Three backward engines, one driver
//!
//! Which automaton does the walking is [`crate::dfa::reverse`]'s decision, not
//! this module's, and all three answer the identical question -- "where does
//! the match ending here begin, searching no earlier than `from`" -- so the
//! code around the call is written once:
//!
//! - the eager tier's mirrored transition table, through
//!   `regexity::helpers::dfa::find_start`, when determinization succeeded;
//! - generated native transitions behind a bounded per-search cache;
//! - generated native state branches without a cache.
//!
//! The second and third are what make this backend *total* over wholly
//! end-constrained regular expressions rather than available only where eager
//! determinization happened to fit: before they existed, a declined table took
//! the whole reverse candidate with it and the pattern fell back to scanning
//! forward from byte zero.
//!
//! # Forward confirmation
//!
//! Reversal establishes the span and nothing else. With the end pinned by the
//! anchor and the start pinned by leftmost, greedy and lazy quantifiers cannot
//! disagree about that span -- but they can and do disagree about which
//! *capture history* produced it, and the backward walk visited the pattern's
//! alternatives in mirror order rather than in priority order. So whenever the
//! pattern declares groups, a forward ordered confirmation runs inside the
//! span reversal already reduced to: a one-pass machine where the pattern
//! affords one, and the tagged Pike walk otherwise. That confirmation reads
//! only the span, so the candidate stays linear in the haystack; it is priced
//! as part of this candidate rather than treated as free (see
//! `crate::emit::regex`'s `reverse_plan_candidate`).

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::Dir;
use super::dfa::emit_table;
use super::emitter::Emitter;
use super::generated_attr::{default_derives, default_doc, describe_pattern, generated_code_attr};
use super::lazydfa::emit_lazy_native_program;
use super::nfa::emit_native_pike_captures;
use super::onepass::emit_onepass_confirmation;
use super::regex::{
    EmitContext, RegexImplShape, capture_names_array, char_slice, emit_name_index, emit_push_type,
    emit_regex_impl, end_class_guard, end_literal_guard,
};
use crate::ast::{AnchorKind, Node};
use crate::dfa::{ReverseConfirm, ReverseDriver, ReverseEngine, ReversePlan};

/// Emit a matcher whose search walks `plan`'s mirrored automaton backward from
/// the fixed end position `plan.anchor` implies, rather than forward from
/// `from`.
pub(super) fn emit_reverse(
    plan: &ReversePlan,
    opts: &EmitContext,
    root: &Node,
    specialized_count: Option<&TokenStream>,
) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;

    let terminator_lit = Literal::u8_suffixed(plan.terminator);
    let (engine_defs, find_start) = emit_backward_engine(plan, opts, false);
    let (confirm_defs, confirm) = emit_forward_confirmation(plan, opts);

    // `\z` fixes the end at the haystack's own length; `\Z`/`$`-outside-
    // multiline (and a dialect's `EndZAny`) additionally admit the position
    // before a trailing line terminator, and the primary attempt above
    // already tried the longer extent first, matching a leftmost-first
    // engine reaching the end anchor there when the pattern's own body can.
    let endz_fallback = end_anchor_fallback(plan, rt, |start, end, view| {
        quote! { return finish(#view, #start, #end); }
    });
    let endz_span_fallback = end_anchor_fallback(plan, rt, |start, end, _view| {
        quote! { return ::core::option::Option::Some((#start, #end)); }
    });

    // A required trailing literal must occur immediately before the anchor. Its absence
    // rejects the haystack before either the reverse automaton or the endz fallback runs.
    let reverse_literal_guard =
        end_literal_guard(root, opts, quote! { return ::core::option::Option::None; });
    let mut guard_emitter = Emitter::new(rt.clone(), Dir::Forward, 0);
    guard_emitter.bytes = opts.bytes;
    let reverse_class_guard = end_class_guard(
        root,
        opts,
        &guard_emitter,
        quote! { return ::core::option::Option::None; },
    );
    let has_confirm = plan.confirm.is_some();
    let has_specialized_count = specialized_count.is_some() && plan.anchor == AnchorKind::End;
    let run_span_from = has_confirm.then(|| {
        quote! {
            pub fn run_span_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize)> {
                let len = bytes.len();
                if from > len {
                    return ::core::option::Option::None;
                }
                #reverse_literal_guard
                #reverse_class_guard
                if let ::core::option::Option::Some(start) = find_start(bytes, len, from) {
                    return ::core::option::Option::Some((start, len));
                }
                #endz_span_fallback
                ::core::option::Option::None
            }
        }
    });
    let name_index_fn = emit_name_index(&opts.capture_names);
    let shape = match (has_confirm, has_specialized_count) {
        (true, true) => RegexImplShape::ForwardSpanMemo,
        (true, false) => RegexImplShape::ForwardSpan,
        (false, true) => RegexImplShape::ForwardCount,
        (false, false) => RegexImplShape::Forward,
    };
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        shape,
        opts.bytes,
        !opts.capture_names.is_empty(),
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let ncaps = Literal::u32_unsuffixed(opts.capture_count + 1);
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = #ncaps as usize;
            pub const NGROUPS: usize = NCAPS;
            // The reverse walk itself finds the shortest bound; there is
            // nothing for the outer length gate to add. See
            // `super::dfa::emit_dfa`'s identical `MIN_LEN`.
            pub const MIN_LEN: usize = 0;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(NGROUPS);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            const TERMINATOR: u8 = #terminator_lit;
            #name_index_fn
            #engine_defs
            #confirm_defs

            #find_start
            #confirm

            #run_span_from

            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                let len = bytes.len();
                if from > len {
                    return ::core::option::Option::None;
                }
                #reverse_literal_guard
                #reverse_class_guard
                if let ::core::option::Option::Some(start) = find_start(bytes, len, from) {
                    return finish(bytes, start, len);
                }
                #endz_fallback
                ::core::option::Option::None
            }

            #specialized_count
        }

        #regex_impl
        #push_type
    }
}

/// Emit a `count`-only reverse module: `plan`'s backward-walking automaton
/// (see [`emit_backward_engine`]) plus a minimal `is_match(bytes) -> bool`,
/// with no forward confirmation.
///
/// `count` never publishes a span or captures, and reversal alone establishes
/// whether an accepting path reaches the fixed end. Its lazy driver can stop
/// at the first such path without recovering the leftmost start. So this is
/// [`emit_reverse`] with the confirmation half and the outer `struct`/`impl`
/// scaffolding both dropped, leaving only the walk a caller needs to answer
/// "does *any* match reach the fixed end this pattern requires".
///
/// Named `module` by the caller, which also decides where the returned
/// tokens are spliced in -- see `crate::emit::regex`'s `RegexCountBody`.
pub(super) fn emit_reverse_count(
    plan: &ReversePlan,
    opts: &EmitContext,
    module: &Ident,
    out_of_line: bool,
) -> TokenStream {
    emit_reverse_count_module(plan, opts, module, out_of_line, TokenStream::new())
}

/// [`emit_reverse_count`] plus a `probe(bytes, budget) -> Option<bool>` that
/// answers `is_match` when the backward walk settles within `budget` bytes of
/// each admissible end, or `None` when it cannot.
///
/// Only an eager table with a plain `End` or `EndZ` anchor gets one, because
/// only its walk can tell a dead state from an unfinished one.
pub(super) fn emit_reverse_count_with_probe(
    plan: &ReversePlan,
    opts: &EmitContext,
    module: &Ident,
    out_of_line: bool,
) -> Option<TokenStream> {
    let probe = reverse_probe_fn(plan, opts)?;
    Some(emit_reverse_count_module(
        plan,
        opts,
        module,
        out_of_line,
        probe,
    ))
}

/// A module holding only `plan`'s tables and the `probe` of
/// [`emit_reverse_count_with_probe`].
pub(super) fn emit_reverse_probe_module(
    plan: &ReversePlan,
    opts: &EmitContext,
    module: &Ident,
) -> Option<TokenStream> {
    let probe = reverse_probe_fn(plan, opts)?;
    let ReverseEngine::Dfa(dfa) = &plan.engine else {
        return None;
    };
    let terminator = Literal::u8_suffixed(plan.terminator);
    let table = emit_table(
        &dfa.reverse,
        "R",
        dfa.quit_non_ascii,
        None,
        &opts.runtime_path,
        &TokenStream::new(),
    );
    Some(quote! {
        mod #module {
            const TERMINATOR: u8 = #terminator;
            #table
            #probe
        }
    })
}

fn reverse_probe_fn(plan: &ReversePlan, opts: &EmitContext) -> Option<TokenStream> {
    let ReverseEngine::Dfa(dfa) = &plan.engine else {
        return None;
    };
    if dfa.quit_non_ascii {
        return None;
    }
    let rt = &opts.runtime_path;
    let probe_at = |bytes: TokenStream, end: TokenStream| {
        quote! { #rt::dfa_probe_any_start(&r_tables(), #bytes, #end, budget, TERMINATOR) }
    };
    let body = match plan.anchor {
        AnchorKind::End => probe_at(quote! { bytes }, quote! { bytes.len() }),
        AnchorKind::EndZ => {
            let at_len = probe_at(quote! { bytes }, quote! { len });
            let before_terminator = probe_at(quote! { &bytes[..len - 1] }, quote! { len - 1 });
            quote! {
                let len = bytes.len();
                let decided = #at_len;
                if decided != ::core::option::Option::Some(false) {
                    return decided;
                }
                if len > 0 && bytes[len - 1] == TERMINATOR {
                    return #before_terminator;
                }
                ::core::option::Option::Some(false)
            }
        }
        _ => return None,
    };
    // One out-of-line copy of the specialized walk serves every entry point.
    Some(quote! {
        #[inline(never)]
        pub fn probe(bytes: &[u8], budget: usize) -> ::core::option::Option<bool> {
            #body
        }
    })
}

fn emit_reverse_count_module(
    plan: &ReversePlan,
    opts: &EmitContext,
    module: &Ident,
    out_of_line: bool,
    probe: TokenStream,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let terminator_lit = Literal::u8_suffixed(plan.terminator);
    let (engine_defs, find_start) = emit_backward_engine(plan, opts, true);
    let endz_fallback = end_anchor_fallback(plan, rt, |_, _, _| quote! { return true; });
    // Keep terminal bytes out of registers live across a content-presence scan.
    let inline_attribute = out_of_line.then(|| quote! { #[inline(never)] });
    quote! {
        mod #module {
            const TERMINATOR: u8 = #terminator_lit;
            #engine_defs
            #find_start
            #probe

            #inline_attribute
            pub fn is_match(bytes: &[u8]) -> bool {
                let len = bytes.len();
                let from = 0;
                if find_start(bytes, len, from).is_some() {
                    return true;
                }
                #endz_fallback
                false
            }
        }
    }
}

pub(super) fn reverse_program_guard(
    plan: &ReversePlan,
    rt: &TokenStream,
    on_miss: TokenStream,
) -> TokenStream {
    let Some(probe) = plan.probe.as_ref() else {
        return TokenStream::new();
    };
    let offset = Literal::usize_unsuffixed(probe.offset as usize);
    let ranges = probe.ranges.iter().map(|&(lo, hi)| {
        let lo = Literal::u8_unsuffixed(lo);
        let hi = Literal::u8_unsuffixed(hi);
        quote! { (#lo..=#hi).contains(&probe_byte) }
    });
    let probe_at = quote! {
        |candidate_end: usize| {
            candidate_end.checked_sub(#offset).is_some_and(|probe_at| {
                let probe_byte = bytes[probe_at];
                false #(|| #ranges)*
            })
        }
    };
    let possible = match plan.anchor {
        AnchorKind::End => quote! { probe_at(bytes.len()) },
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(plan.terminator);
            quote! {
                probe_at(bytes.len())
                    || (bytes.last() == ::core::option::Option::Some(&#terminator)
                        && probe_at(bytes.len() - 1))
            }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            quote! {
                {
                    let mut found = probe_at(bytes.len());
                    let mut width = 1usize;
                    while !found && width <= 3 {
                        if let ::core::option::Option::Some(candidate_end) =
                            bytes.len().checked_sub(width)
                        {
                            found = #rt::is_end_z_any(bytes, candidate_end, #set)
                                && probe_at(candidate_end);
                        }
                        width += 1;
                    }
                    found
                }
            }
        }
        _ => return TokenStream::new(),
    };
    quote! {
        {
            let probe_at = #probe_at;
            if !(#possible) {
                #on_miss
            }
        }
    }
}

/// Every admissible end position beyond the primary `bytes.len()` a
/// `\Z`/`$`-outside-multiline or dialect `EndZAny` tail anchor allows, tried
/// from the longest candidate down -- the same "prefer the larger extent
/// first" rule the primary attempt already encodes, since a leftmost-first
/// engine reaches the end anchor at the larger extent first whenever the
/// pattern's own body can reach it there.
///
/// Both anchors admit `bytes.len()` unconditionally (the primary attempt
/// already tried it) and one more position: `EndZ` before a single trailing
/// terminator byte, `EndZAny` before a terminator from the dialect's set --
/// up to three bytes wide, plus the paired `\r\n` case, which is why three
/// candidate widths are tried. Each is validated against the real haystack
/// with the same `regexity::helpers::anchor::is_end_z`/`is_end_z_any`
/// predicates a plain (non-automaton) anchor test already trusts, then handed
/// to `on_found` as a haystack slice truncated to it: every backward driver
/// derives "is this the true end" from the slice's own length, which is
/// exactly what the truncation proves for the rewritten `AnchorKind::End`
/// the automaton was actually compiled against (see
/// `crate::emit::end_anchor_to_end`).
///
/// `on_found` receives `(start, end, view)` token fragments already bound by
/// name in the emitted code and returns what to do with them; a `run_from`
/// caller returns the confirmed span, a `count`-only caller returns `true`.
fn end_anchor_fallback(
    plan: &ReversePlan,
    rt: &TokenStream,
    on_found: impl Fn(TokenStream, TokenStream, TokenStream) -> TokenStream,
) -> TokenStream {
    let start = quote! { start };
    let end = quote! { end };
    let view = quote! { view };
    match plan.anchor {
        AnchorKind::End => TokenStream::new(),
        AnchorKind::EndZ => {
            let terminator = Literal::u8_unsuffixed(plan.terminator);
            let found = on_found(start, end, view);
            quote! {
                if len > from && bytes[len - 1] == #terminator {
                    let end = len - 1;
                    let view = &bytes[..end];
                    if let ::core::option::Option::Some(start) = find_start(view, end, from) {
                        #found
                    }
                }
            }
        }
        AnchorKind::EndZAny(set) => {
            let set = char_slice(set);
            let found = on_found(start, end, view);
            let candidates = (1u8..=3).map(|k| {
                let k = Literal::u8_unsuffixed(k);
                quote! {
                    if let ::core::option::Option::Some(end) = len.checked_sub(#k as usize)
                        && end >= from
                        && #rt::is_end_z_any(bytes, end, #set)
                    {
                        let view = &bytes[..end];
                        if let ::core::option::Option::Some(start) = find_start(view, end, from) {
                            #found
                        }
                    }
                }
            });
            quote! { #(#candidates)* }
        }
        // `ReversePlan::anchor` is populated only from the three arms above
        // (`backend_programs::BackendPrograms::reverse_attempt` filters to
        // exactly them); this exists only because the match is over the
        // whole `AnchorKind` enum rather than a purpose-built subset.
        _ => TokenStream::new(),
    }
}

/// The backward search: whatever tables the selected engine needs, plus one
/// `find_start(bytes, end, floor) -> Option<usize>` over them.
fn emit_backward_engine(
    plan: &ReversePlan,
    opts: &EmitContext,
    count_only: bool,
) -> (TokenStream, TokenStream) {
    let rt = &opts.runtime_path;
    let candidate_guard = plan.probe.as_ref().map(|probe| {
        let offset = Literal::u32_unsuffixed(probe.offset);
        let ranges = probe.ranges.iter().map(|&(lo, hi)| {
            let lo = Literal::u8_unsuffixed(lo);
            let hi = Literal::u8_unsuffixed(hi);
            quote! { (#lo..=#hi).contains(&probe_byte) }
        });
        quote! {
            // Each end must satisfy the proof before constructing its backward engine.
            let probe_at = end.checked_sub(#offset as usize)?;
            let probe_byte = bytes[probe_at];
            if !(false #(|| #ranges)*) {
                return ::core::option::Option::None;
            }
        }
    });
    match &plan.engine {
        ReverseEngine::Dfa(dfa) => {
            let find = if count_only {
                quote! { #rt::dfa_find_any_start }
            } else {
                quote! { #rt::find_start }
            };
            let table = emit_table(
                &dfa.reverse,
                "R",
                dfa.quit_non_ascii,
                None,
                rt,
                &TokenStream::new(),
            );
            (
                table,
                quote! {
                    #[inline]
                    fn find_start(
                        bytes: &[u8],
                        end: usize,
                        floor: usize,
                    ) -> ::core::option::Option<usize> {
                        #candidate_guard
                        match #find(&r_tables(), bytes, end, floor, TERMINATOR) {
                            #rt::DfaOutcome::Found(start) => ::core::option::Option::Some(start),
                            _ => ::core::option::Option::None,
                        }
                    }
                },
            )
        }
        ReverseEngine::Program(program) => match program.driver() {
            ReverseDriver::LazyDfa => {
                let table = emit_lazy_native_program(&program.program, &program.classes, rt);
                let find = if count_only {
                    quote! { #rt::helpers::native_lazy_find_any_start }
                } else {
                    quote! { #rt::helpers::native_lazy_find_start }
                };
                (
                    quote! {
                        mod backward {
                            #table
                        }
                    },
                    quote! {
                        #[inline]
                        fn find_start(
                            bytes: &[u8],
                            end: usize,
                            floor: usize,
                        ) -> ::core::option::Option<usize> {
                            #candidate_guard
                            match #find(
                                &backward::dir(),
                                bytes,
                                end,
                                floor,
                                TERMINATOR,
                            ) {
                                #rt::LazyOutcome::Found(start) => {
                                    ::core::option::Option::Some(start)
                                }
                                _ => ::core::option::Option::None,
                            }
                        }
                    },
                )
            }
            ReverseDriver::Pike => {
                let table = super::nfa::emit_native_reverse_walk(&program.program, opts);
                (
                    quote! {
                        mod backward {
                            #table
                        }
                    },
                    quote! {
                        #[inline]
                        fn find_start(
                            bytes: &[u8],
                            end: usize,
                            floor: usize,
                        ) -> ::core::option::Option<usize> {
                            #candidate_guard
                            backward::compact_find_start(bytes, end, floor)
                        }
                    },
                )
            }
        },
    }
}

/// The forward confirmation: whatever tables it needs, plus one
/// `finish(bytes, start, end) -> Option<(usize, usize, Caps)>`.
///
/// With no groups to publish there is nothing to confirm and `finish` simply
/// reports the span the backward walk established.
fn emit_forward_confirmation(plan: &ReversePlan, opts: &EmitContext) -> (TokenStream, TokenStream) {
    let Some(confirm) = plan.confirm.as_ref() else {
        return (
            TokenStream::new(),
            quote! {
                #[inline]
                fn finish(
                    bytes: &[u8],
                    start: usize,
                    end: usize,
                ) -> ::core::option::Option<(usize, usize, Caps)> {
                    let _ = bytes;
                    ::core::option::Option::Some((
                        start,
                        end,
                        [::core::option::Option::None; NCAPS],
                    ))
                }
            },
        );
    };
    let capture_layout = super::CaptureLayout::new(opts.capture_count as usize + 1);
    let whole_slot = capture_layout
        .user_slot(0)
        .expect("every published capture layout contains the whole match");
    let cap_assignments = (1..=opts.capture_count).map(|group| {
        let group_slot = capture_layout
            .user_slot(group)
            .expect("reverse confirmation groups belong to the published capture layout");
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
    // The confirmation runs from the start the backward walk proved, so it
    // reads only the span. A disagreement about the end is not possible for a
    // wholly end-constrained pattern -- every accepting path ends at the
    // anchor -- but reporting the confirmation's own end rather than asserting
    // on it costs nothing and keeps the two halves from having to be trusted
    // to agree.
    let (defs, walk, nslots) = match confirm {
        ReverseConfirm::OnePass(program) => {
            let nslots = 2 * (program.group_count.max(opts.capture_count) + 1);
            let tables = emit_onepass_confirmation(program, opts);
            (
                quote! {
                    mod confirm {
                        #tables
                    }
                },
                quote! {
                    let (_, confirmed_end) = confirm::find(bytes, start, &mut slots)?;
                },
                nslots,
            )
        }
        ReverseConfirm::Pike(program) => {
            let nslots = 2 * (program.group_count.max(opts.capture_count) + 1);
            let tables = emit_native_pike_captures(program, opts);
            (
                quote! {
                    mod confirm {
                        #tables
                    }
                },
                quote! {
                    let (_, confirmed_end) = confirm::compact_find_span_captures(
                        bytes,
                        start,
                        &mut slots,
                    )?;
                },
                nslots,
            )
        }
    };
    let nslots_lit = Literal::u32_unsuffixed(nslots);
    (
        defs,
        quote! {
            const NSLOTS: usize = #nslots_lit as usize;

            #[inline]
            fn finish(
                bytes: &[u8],
                start: usize,
                end: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                let _ = end;
                let mut slots: [::core::option::Option<usize>; NSLOTS] =
                    [::core::option::Option::None; NSLOTS];
                #walk
                let mut caps: Caps = [::core::option::Option::None; NCAPS];
                caps[#whole_slot] = ::core::option::Option::Some((start, confirmed_end));
                #(#cap_assignments)*
                ::core::option::Option::Some((start, confirmed_end, caps))
            }
        },
    )
}
