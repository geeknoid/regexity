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
//! fixed-size capture-history arenas; larger programs retain the compact
//! static tables and shared runtime interpreter. Both implement the same
//! ordered Pike walk; only their representation differs.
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
use super::generated_attr::{default_derives, default_doc, describe_pattern, generated_code_attr};
use super::regex::{
    EmitContext, RegexImplShape, capture_names_array, emit_name_index, emit_push_type,
    emit_regex_impl, emit_required_literal_guard, nfa_class_run_entry_points,
    nfa_class_run_span_shortcut, nfa_deterministic_repetition_span,
    nfa_nullable_prefix_count_shortcut,
};
use crate::ast::Node;
use crate::dfa::Look;
use crate::dfa::pike::{PikeInst, PikeProgram};

/// The largest capture-erased Pike program emitted as direct control flow.
///
/// `benches/pike_attribution` measures the same growing program family on
/// both sides of this boundary. Twelve states keeps the literal and two-way
/// alternation cases in the direct form while leaving the wider programs in
/// compact tables, where duplicating every instruction as branches loses its
/// code-size advantage.
const DIRECT_STATE_THRESHOLD: usize = 12;

/// The largest tagged Pike program emitted as direct control flow.
///
/// Tagged execution carries capture histories beside its states, so the
/// generated fixed-size arenas become expensive sooner. `pike_attribution`
/// keeps growing tagged families on both sides of this measured boundary.
const DIRECT_TAGGED_STATE_THRESHOLD: usize = 12;

/// Maximum flattened entries in compact static split-closure segments.
///
/// At four bytes per entry this caps the extra closure payload at 32 KiB;
/// offsets add at most four bytes per state. Programs beyond either this
/// ceiling or 256 states retain the generic bounded closure walk. Dynamic
/// `Save` and assertion actions terminate a segment and are evaluated by the
/// runtime in ordered context; zero-progress replay programs are excluded.
const COMPACT_CLOSURE_ENTRY_LIMIT: usize = 8_192;
const COMPACT_CLOSURE_STATE_LIMIT: usize = 256;

/// Count bodies selected independently, or the generic span counter's guard.
pub(super) enum NfaCount<'a> {
    Default,
    Guarded(&'a TokenStream),
    Selected(&'a TokenStream),
    SpanSelected(&'a TokenStream),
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
    let mut program_defs = if direct_erased {
        emit_pike_direct_walk(program, opts)
    } else if direct_tagged {
        emit_pike_direct_tagged_walk(program, opts, slot_count(program, opts))
    } else if let Some(span) = deterministic_span.as_ref() {
        emit_pike_tables_with_span(
            program,
            rt,
            opts.line_terminator,
            !opts.bytes,
            None,
            Some(span),
        )
    } else {
        emit_pike_tables(
            program,
            rt,
            opts.line_terminator,
            !opts.bytes,
            span_shortcut.as_ref(),
        )
    };
    program_defs.extend(positional_defs);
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
            && let Some((defs, scan)) = emit_literal_entry_start_scan(root, opts)
        {
            program_defs.extend(defs);
            entry_scan = scan;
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
    let count_guard = match count {
        NfaCount::Guarded(tokens) => Some(tokens),
        _ => None,
    };
    let erased_count = specialized_count.is_none()
        && (deterministic_span.is_some()
            || opts.capture_count != 0
            || count_guard.is_some()
            || positional_span);
    let span_selected = matches!(count, NfaCount::SpanSelected(_));
    if direct_tagged {
        program_defs.extend(emit_pike_direct_walk(program, opts));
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

                #[inline]
                pub fn run_captures_from(
                    bytes: &[u8],
                    from: usize,
                ) -> ::core::option::Option<(usize, usize, Caps)> {
                    run_from(bytes, from)
                }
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
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        if class_entry_points.is_some() {
            RegexImplShape::ForwardOperationsCount
        } else if operation_entries.is_some() && (specialized_count.is_some() || erased_count) {
            RegexImplShape::ForwardOperationsCount
        } else if operation_entries.is_some() {
            RegexImplShape::ForwardOperations
        } else if specialized_count.is_some() || erased_count {
            RegexImplShape::ForwardSpanMemo
        } else {
            RegexImplShape::ForwardSpan
        },
        opts.bytes,
        !opts.capture_names.is_empty(),
    );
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
            .map(|literals| emit_required_literal_guard(literals, rt))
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
    let count_spans =
        if class_entry_points.is_some() || direct_erased || direct_tagged || positional_span {
            quote! {
                #rt::count_spans(bytes, #utf8, MIN_LEN, |bytes, from| {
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
                    #exclusive_prefix_guard
                    #required_pair_guard
                    #required_guard
                    #entry_scan
                    ::core::option::Option::Some(from)
                })
            }
        };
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
                #exclusive_prefix_guard
                #required_pair_guard
                #required_guard
                #entry_scan
                #find_span
            }
    };
    let count_body = if positional_span {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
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
                #count_guard
                #count_spans
            }
        }
    } else {
        TokenStream::new()
    };
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = #ncaps as usize;
            pub const NGROUPS: usize = NCAPS;
            pub const MIN_LEN: usize = 0;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            #[allow(dead_code, reason = "unused by the capture-erased lowering")]
            const NSLOTS: usize = #nslots_lit as usize;

            #name_index_fn

            #program_defs
            #delimited_span
            #class_entry_points
            #operation_entries

            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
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
            unreachable!("position-dependent looks are emitted through the table driver")
        }
    }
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

fn initial_start_bytes(program: &PikeProgram) -> Option<Vec<u8>> {
    let mut visited = vec![false; program.insts.len()];
    let mut pending = vec![program.start];
    let mut starts = [false; 128];
    let mut count = 0;
    while let Some(state) = pending.pop() {
        let state = state as usize;
        if visited[state] {
            continue;
        }
        visited[state] = true;
        match program.insts[state] {
            PikeInst::Byte { lo, hi, .. } => {
                if hi >= 128 {
                    return None;
                }
                for byte in lo..=hi {
                    let found = &mut starts[usize::from(byte)];
                    if !*found {
                        *found = true;
                        count += 1;
                        if count > 3 {
                            return None;
                        }
                    }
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
            // Ignoring assertions over-approximates possible starts; the walk
            // still checks each assertion at the candidate's original position.
            PikeInst::Look { next, .. } | PikeInst::Save { next, .. } => pending.push(next),
            PikeInst::Match => return None,
        }
    }
    if count == 0 {
        return None;
    }
    Some(
        (0u8..128)
            .filter(|&byte| starts[usize::from(byte)])
            .collect(),
    )
}

fn start_byte_literals(program: &PikeProgram) -> Option<Vec<Literal>> {
    initial_start_bytes(program)
        .map(|bytes| bytes.into_iter().map(Literal::u8_unsuffixed).collect())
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

fn emit_idle_start_scan(program: &PikeProgram, rt: &TokenStream) -> TokenStream {
    let Some(stops) = start_byte_literals(program) else {
        return anchor_start_candidate(program, rt, &quote! { pos }).map_or_else(
            TokenStream::new,
            |candidate| {
                quote! {
                    // Live threads must consume every intervening byte.
                    if seeds_len == 0 && best.is_none() {
                        match #candidate {
                            ::core::option::Option::Some(next) => pos = next,
                            ::core::option::Option::None => break,
                        }
                    }
                }
            },
        );
    };
    quote! {
        if seeds_len == 0 && best.is_none()
            && bytes.get(pos).is_none_or(|byte| ![#(#stops),*].contains(byte))
        {
            pos = #rt::scan_to(bytes, pos, &[#(#stops),*]);
            if pos == bytes.len() {
                break;
            }
        }
    }
}

/// Refine compact-VM preparation, without changing its unanchored candidate walk.
fn emit_literal_entry_start_scan(
    root: &Node,
    opts: &EmitContext,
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
    let StartOpt::Literal(literal) = compute_start_opt(root, opts.bytes) else {
        return None;
    };
    let text: String = literal.iter().collect();
    let needle_len = literal_needle(opts.bytes, &text).len();
    // A single byte is already covered by the program's entry scan.
    if needle_len <= 1 {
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
    let scan = super::next_start::build_next_start_selected(
        &emitter,
        root,
        rt,
        StartOpt::Literal(literal),
        required,
    );
    let (defs, prep, body) = (scan.defs, scan.prep, scan.body);
    Some((
        quote! {
            #[inline]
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

fn emit_entry_start_scan(program: &PikeProgram, rt: &TokenStream) -> TokenStream {
    let Some(stops) = start_byte_literals(program) else {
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
        let scan_from = if bytes.get(from).is_some_and(|byte| [#(#stops),*].contains(byte)) {
            from
        } else {
            #rt::scan_to(bytes, from, &[#(#stops),*])
        };
        if scan_from == bytes.len() {
            return ::core::option::Option::None;
        }
        let from = scan_from;
    }
}

/// Emit the capture-erased Pike walk with every program instruction embedded
/// directly in the generated control flow.
///
/// The algorithm is the runtime helper's `regexity::helpers::nfa::find_span`
/// loop, with fixed-size arrays replacing its per-call `Vec`s. The stack
/// capacity is a compile-time upper bound: all initial seeds, plus every
/// epsilon edge that can be pushed while each state is expanded at most once
/// in an epoch.
fn emit_pike_direct_walk(program: &PikeProgram, opts: &EmitContext) -> TokenStream {
    if program.positional_look
        && let Some(walk) = emit_acyclic_span_walk(program, opts)
    {
        return walk;
    }
    let rt = &opts.runtime_path;
    let start_scan = emit_idle_start_scan(program, rt);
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
    let n = Literal::usize_unsuffixed(n);
    let seeds_capacity = Literal::usize_unsuffixed(seeds_capacity);
    let stack_capacity = Literal::usize_unsuffixed(stack_capacity);
    let start = Literal::u32_unsuffixed(program.start);
    let utf8 = if opts.bytes {
        quote!(false)
    } else {
        quote!(true)
    };

    let closure_arms = program.insts.iter().enumerate().map(|(id, inst)| {
        let id = Literal::u32_unsuffixed(id as u32);
        let body = match inst {
            PikeInst::Byte { lo, hi, next } => {
                let lo = Literal::u8_unsuffixed(*lo);
                let hi = Literal::u8_unsuffixed(*hi);
                let next = Literal::u32_unsuffixed(*next);
                quote! {
                    if byte.is_some_and(|byte| #lo <= byte && byte <= #hi) {
                        next_seeds[next_len] = (#next, start);
                        next_len += 1;
                    }
                }
            }
            PikeInst::Split { off, len, .. } => {
                let targets = program.splits[*off as usize..(*off + *len) as usize]
                    .iter()
                    .rev()
                    .map(|target| Literal::u32_unsuffixed(*target));
                quote! {
                    #(
                        stack[stack_len] = (#targets, start);
                        stack_len += 1;
                    )*
                }
            }
            PikeInst::Look { look, next } => {
                let holds = direct_look_holds(*look, rt);
                let next = Literal::u32_unsuffixed(*next);
                quote! {
                    if #holds {
                        stack[stack_len] = (#next, start);
                        stack_len += 1;
                    }
                }
            }
            PikeInst::Save { next, .. } => {
                let next = Literal::u32_unsuffixed(*next);
                quote! {
                    stack[stack_len] = (#next, start);
                    stack_len += 1;
                }
            }
            PikeInst::Match => quote! {
                best = ::core::option::Option::Some((start, pos));
                break;
            },
        };
        quote!(#id => { #body })
    });

    quote! {
        #[inline]
        fn direct_find_span(
            bytes: &[u8],
            at: usize,
        ) -> ::core::option::Option<(usize, usize)> {
            assert!(at <= bytes.len(), "search start past the end of the haystack");
            let mut visited = [0u32; #n];
            let mut epoch = 0u32;
            let mut seeds = [(0u32, 0usize); #seeds_capacity];
            let mut seeds_len = 0usize;
            let mut next_seeds = [(0u32, 0usize); #seeds_capacity];
            let mut stack = [(0u32, 0usize); #stack_capacity];
            let mut best = ::core::option::Option::None;
            let mut pos = at;

            loop {
                #start_scan
                let starts_here = !#utf8
                    || bytes.get(pos).is_none_or(|byte| byte & 0xC0 != 0x80);
                if best.is_none() && starts_here {
                    seeds[seeds_len] = (#start, pos);
                    seeds_len += 1;
                }
                if seeds_len == 0 {
                    if best.is_some() || pos >= bytes.len() {
                        break;
                    }
                    pos += 1;
                    continue;
                }

                epoch += 1;
                let byte = bytes.get(pos).copied();
                let mut next_len = 0usize;
                let mut stack_len = 0usize;
                let mut seed_index = 0usize;
                loop {
                    // Finish each seed's descendants before the next seed so
                    // a match retains only higher-priority continuations.
                    let (state, start) = if stack_len > 0 {
                        stack_len -= 1;
                        stack[stack_len]
                    } else if seed_index < seeds_len {
                        let seed = seeds[seed_index];
                        seed_index += 1;
                        seed
                    } else {
                        break;
                    };
                    let idx = state as usize;
                    if visited[idx] == epoch {
                        continue;
                    }
                    visited[idx] = epoch;
                    match state {
                        #(#closure_arms,)*
                        _ => ::core::unreachable!("direct Pike program has no such state"),
                    }
                }

                if pos >= bytes.len() {
                    break;
                }
                ::core::mem::swap(&mut seeds, &mut next_seeds);
                seeds_len = next_len;
                pos += 1;
            }
            best
        }
    }
}

/// A finite epsilon/byte DAG needs no thread arrays or visited epochs.
fn emit_acyclic_span_walk(program: &PikeProgram, opts: &EmitContext) -> Option<TokenStream> {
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
                let condition = direct_look_holds(*look, rt);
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
    let candidate = anchor_start_candidate(program, rt, &quote! { from })
        .unwrap_or_else(|| quote! { ::core::option::Option::Some(from) });
    let utf8 = !opts.bytes;
    Some(quote! {
        #(#functions)*
        #[inline]
        fn direct_find_span(
            bytes: &[u8],
            at: usize,
        ) -> ::core::option::Option<(usize, usize)> {
            assert!(at <= bytes.len(), "search start past the end of the haystack");
            let mut from = at;
            loop {
                let pos = (#candidate)?;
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

/// Emit the tagged Pike walk as direct state dispatch with fixed-size capture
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
) -> TokenStream {
    let rt = &opts.runtime_path;
    let start_scan = emit_idle_start_scan(program, rt);
    let state_count = program.insts.len();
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
    let thread_slots = thread_capacity * nslots;
    let closed_slots = state_count * nslots;

    let state_count_lit = Literal::usize_unsuffixed(state_count);
    let thread_capacity_lit = Literal::usize_unsuffixed(thread_capacity);
    let frame_capacity_lit = Literal::usize_unsuffixed(frame_capacity);
    let nslots_lit = Literal::usize_unsuffixed(nslots);
    let thread_slots_lit = Literal::usize_unsuffixed(thread_slots);
    let closed_slots_lit = Literal::usize_unsuffixed(closed_slots);
    let start = Literal::u32_unsuffixed(program.start);
    let (_, _, _, flat_arg_c) = program.flat_arrays();
    let utf8 = if opts.bytes {
        quote!(false)
    } else {
        quote!(true)
    };

    let duplicate_arms = program.insts.iter().enumerate().map(|(id, inst)| {
        let replay = flat_arg_c[id] & (1 << 31) != 0;
        let id = Literal::u32_unsuffixed(id as u32);
        let action = if replay {
            quote! {
                if !revisit {
                    stack[stack_len] = DirectFrame::Revisit(state);
                    stack_len += 1;
                }
            }
        } else if let PikeInst::Split {
            zero_progress_exit: Some(exit),
            ..
        } = inst
        {
            let exit = Literal::u32_unsuffixed(*exit);
            quote! {
                if !revisit {
                    stack[stack_len] = DirectFrame::Visit(#exit);
                    stack_len += 1;
                }
            }
        } else {
            TokenStream::new()
        };
        quote!(#id => { #action })
    });

    let closure_arms = program.insts.iter().enumerate().map(|(id, inst)| {
        let id_lit = Literal::u32_unsuffixed(id as u32);
        let replay = flat_arg_c[id] & (1 << 31) != 0;
        let body = match inst {
            PikeInst::Byte { .. } => quote! {
                let mut existing = ::core::option::Option::None;
                if revisit {
                    let mut i = 0usize;
                    while i < closed_len {
                        if closed_states[i] == state {
                            existing = ::core::option::Option::Some(i);
                            break;
                        }
                        i += 1;
                    }
                }
                let index = existing.unwrap_or(closed_len);
                if existing.is_none() {
                    closed_states[closed_len] = state;
                    closed_len += 1;
                }
                let base = index * #nslots_lit;
                closed_slots[base..base + #nslots_lit].copy_from_slice(&work);
            },
            PikeInst::Split {
                off,
                len,
                zero_progress_exit,
            } => {
                let zero_progress = if !replay {
                    zero_progress_exit.map(|exit| {
                        let exit = Literal::u32_unsuffixed(exit);
                        quote! {
                            if revisit {
                                stack[stack_len] = DirectFrame::Revisit(#exit);
                                stack_len += 1;
                                continue 'closure;
                            }
                        }
                    })
                } else {
                    None
                };
                let targets = program.splits[*off as usize..(*off + *len) as usize]
                    .iter()
                    .rev()
                    .map(|target| Literal::u32_unsuffixed(*target));
                quote! {
                    #zero_progress
                    #(
                        stack[stack_len] = if revisit {
                            DirectFrame::Revisit(#targets)
                        } else {
                            DirectFrame::Visit(#targets)
                        };
                        stack_len += 1;
                    )*
                }
            }
            PikeInst::Look { look, next } => {
                let holds = direct_look_holds(*look, rt);
                let next = Literal::u32_unsuffixed(*next);
                quote! {
                    if #holds {
                        stack[stack_len] = if revisit {
                            DirectFrame::Revisit(#next)
                        } else {
                            DirectFrame::Visit(#next)
                        };
                        stack_len += 1;
                    }
                }
            }
            PikeInst::Save { slot, next } => {
                let slot = Literal::usize_unsuffixed(*slot as usize);
                let next = Literal::u32_unsuffixed(*next);
                quote! {
                    stack[stack_len] = DirectFrame::Restore(#slot, work[#slot]);
                    stack_len += 1;
                    work[#slot] = ::core::option::Option::Some(pos);
                    stack[stack_len] = if revisit {
                        DirectFrame::Revisit(#next)
                    } else {
                        DirectFrame::Visit(#next)
                    };
                    stack_len += 1;
                }
            }
            PikeInst::Match => quote! {
                matched = true;
                break 'closure;
            },
        };
        quote!(#id_lit => { #body })
    });

    let transition_arms = program.insts.iter().enumerate().filter_map(|(id, inst)| {
        let PikeInst::Byte { lo, hi, next } = inst else {
            return None;
        };
        let id = Literal::u32_unsuffixed(id as u32);
        let lo = Literal::u8_unsuffixed(*lo);
        let hi = Literal::u8_unsuffixed(*hi);
        let next = Literal::u32_unsuffixed(*next);
        Some(quote! {
            #id => {
                if #lo <= byte && byte <= #hi {
                    stepped_states[stepped_len] = #next;
                    let source = i * #nslots_lit;
                    let target = stepped_len * #nslots_lit;
                    stepped_slots[target..target + #nslots_lit]
                        .copy_from_slice(&closed_slots[source..source + #nslots_lit]);
                    stepped_len += 1;
                }
            }
        })
    });

    quote! {
        #[derive(Clone, Copy)]
        enum DirectFrame {
            Visit(u32),
            Revisit(u32),
            Restore(usize, ::core::option::Option<usize>),
        }

        fn direct_find_span_captures(
            bytes: &[u8],
            at: usize,
            slots: &mut [::core::option::Option<usize>; #nslots_lit],
        ) -> ::core::option::Option<(usize, usize)> {
            assert!(at <= bytes.len(), "search start past the end of the haystack");
            slots.fill(::core::option::Option::None);

            let mut visited = [0u32; #state_count_lit];
            let mut revisited = [0u32; #state_count_lit];
            let mut epoch = 0u32;
            let mut stack = [DirectFrame::Visit(0); #frame_capacity_lit];
            let mut work = [::core::option::Option::None; #nslots_lit];
            let mut seeds_states = [0u32; #thread_capacity_lit];
            let mut seeds_slots =
                [::core::option::Option::None; #thread_slots_lit];
            let mut seeds_len = 0usize;
            let mut closed_states = [0u32; #state_count_lit];
            let mut closed_slots =
                [::core::option::Option::<usize>::None; #closed_slots_lit];
            let mut stepped_states = [0u32; #thread_capacity_lit];
            let mut stepped_slots =
                [::core::option::Option::None; #thread_slots_lit];
            let mut best = ::core::option::Option::None;
            let mut pos = at;

            loop {
                #start_scan
                let starts_here = !#utf8
                    || bytes.get(pos).is_none_or(|byte| byte & 0xC0 != 0x80);
                if best.is_none() && starts_here {
                    seeds_states[seeds_len] = #start;
                    let base = seeds_len * #nslots_lit;
                    seeds_slots[base..base + #nslots_lit]
                        .fill(::core::option::Option::None);
                    seeds_slots[base] = ::core::option::Option::Some(pos);
                    seeds_len += 1;
                }
                if seeds_len == 0 {
                    if best.is_some() || pos >= bytes.len() {
                        break;
                    }
                    pos += 1;
                    continue;
                }

                epoch += 1;
                let mut closed_len = 0usize;
                let mut seed_index = 0usize;
                while seed_index < seeds_len {
                    let seed_base = seed_index * #nslots_lit;
                    work.copy_from_slice(
                        &seeds_slots[seed_base..seed_base + #nslots_lit],
                    );
                    let mut stack_len = 1usize;
                    stack[0] = DirectFrame::Visit(seeds_states[seed_index]);
                    let mut matched = false;
                    'closure: while stack_len > 0 {
                        stack_len -= 1;
                        let (state, revisit) = match stack[stack_len] {
                            DirectFrame::Restore(slot, previous) => {
                                work[slot] = previous;
                                continue;
                            }
                            DirectFrame::Visit(state) => (state, false),
                            DirectFrame::Revisit(state) => (state, true),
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
                                _ => ::core::unreachable!(
                                    "direct tagged Pike program has no such state"
                                ),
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
                seeds_len = 0;

                if pos >= bytes.len() {
                    break;
                }
                let byte = bytes[pos];
                let mut stepped_len = 0usize;
                let mut i = 0usize;
                while i < closed_len {
                    match closed_states[i] {
                        #(#transition_arms,)*
                        _ => ::core::unreachable!(
                            "direct tagged Pike closure contains a non-byte state"
                        ),
                    }
                    i += 1;
                }
                ::core::mem::swap(&mut seeds_states, &mut stepped_states);
                ::core::mem::swap(&mut seeds_slots, &mut stepped_slots);
                seeds_len = stepped_len;
                pos += 1;
            }
            best
        }
    }
}

/// The four packed arrays plus the split pool and start state, as one static
/// accessor function.
///
/// `pub(super)` because [`super::reverse`] emits the identical tables for the
/// mirrored program its backward walk reads and for the tagged program its
/// forward confirmation runs, each inside a nested module of its own, and a
/// second copy of this packing could drift from the encoding
/// [`crate::dfa::pike::PikeProgram::flat_arrays`] produces.
///
/// Packed as byte strings and decoded by a `const fn`, exactly as
/// [`super::emit_dfa_table_defs`] does and for the same reason: the tables are
/// data, and data in a proc macro's output is *tokens* -- a byte-string literal
/// is one token regardless of how many elements it decodes to, where the
/// integers themselves would be one token apiece.
///
/// `utf8` is the haystack mode the matcher was generated for (the negation of
/// [`EmitContext::bytes`]). The program is anchored, so the rule for where an
/// unanchored search may restart lives in the runtime loop rather than in the
/// program's own structure, and the table is how the compiler's knowledge of
/// the haystack's alphabet reaches that loop; see
/// `regexity::helpers::nfa::PikeTables::utf8`.
pub(super) fn emit_pike_tables(
    program: &PikeProgram,
    rt: &TokenStream,
    terminator: u8,
    utf8: bool,
    count_shortcut: Option<&TokenStream>,
) -> TokenStream {
    emit_pike_tables_with_span(program, rt, terminator, utf8, count_shortcut, None)
}

fn emit_pike_tables_with_span(
    program: &PikeProgram,
    rt: &TokenStream,
    terminator: u8,
    utf8: bool,
    count_shortcut: Option<&TokenStream>,
    span_shortcut: Option<&TokenStream>,
) -> TokenStream {
    // Planning and direct-walk thresholds retain the original program's state bound.
    let (closure_offsets, closure_states) = compact_static_closures(program).unwrap_or_default();
    let compact = closure_offsets
        .is_empty()
        .then(|| program.compact_reachable())
        .flatten();
    let program = compact.as_ref().unwrap_or(program);
    let (mut tags, mut arg_a, mut arg_b, arg_c) = program.flat_arrays();
    let mut splits = program.splits.clone();
    for (index, inst) in program.insts.iter().enumerate() {
        let PikeInst::Split {
            off,
            len,
            zero_progress_exit: None,
        } = *inst
        else {
            continue;
        };
        if len <= 32 || arg_c[index] != 0 {
            continue;
        }
        let targets = &program.splits[off as usize..(off + len) as usize];
        let mut memberships = 0usize;
        let byte_only = targets.iter().all(|&target| {
            if let PikeInst::Byte { lo, hi, .. } = program.insts[target as usize] {
                memberships += usize::from(hi) - usize::from(lo) + 1;
                true
            } else {
                false
            }
        });
        if !byte_only || memberships > targets.len() * 4 {
            continue;
        }
        let header = splits.len();
        splits.resize(header + 257, 0);
        for byte in 0..=255u8 {
            splits[header + usize::from(byte)] =
                u32::try_from(splits.len()).expect("Pike split offset fits u32");
            for &target in targets {
                if matches!(program.insts[target as usize], PikeInst::Byte { lo, hi, .. } if lo <= byte && byte <= hi)
                {
                    splits.push(target);
                }
            }
        }
        splits[header + 256] = u32::try_from(splits.len()).expect("Pike split offset fits u32");
        tags[index] = crate::nfa_search::PIKE_BYTE_SPLIT;
        arg_a[index] = u32::try_from(header).expect("Pike split offset fits u32");
        arg_b[index] = 0;
    }
    let tagged_closure = program
        .insts
        .iter()
        .any(|inst| matches!(inst, PikeInst::Save { .. }));

    let tags_bytes = Literal::byte_string(&tags);
    let tags_len = Literal::usize_unsuffixed(tags.len());
    let byte_split_opcode = crate::nfa_search::PIKE_BYTE_SPLIT;
    let byte_split_capability = tags.contains(&byte_split_opcode).then(
        || quote! { const _: () = assert!(#rt::helpers::PIKE_BYTE_SPLIT == #byte_split_opcode); },
    );

    let pack_u32s = |values: &[u32]| {
        let mut bytes = Vec::with_capacity(values.len() * 4);
        for v in values {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        Literal::byte_string(&bytes)
    };
    let arg_a_bytes = pack_u32s(&arg_a);
    let arg_b_bytes = pack_u32s(&arg_b);
    let arg_c_bytes = pack_u32s(&arg_c);
    let args_len = Literal::usize_unsuffixed(arg_a.len());

    let splits_bytes = pack_u32s(&splits);
    let splits_len = Literal::usize_unsuffixed(splits.len());
    let closure_offsets_bytes = pack_u32s(&closure_offsets);
    let closure_offsets_len = Literal::usize_unsuffixed(closure_offsets.len());
    let closure_states_bytes = pack_u32s(&closure_states);
    let closure_states_len = Literal::usize_unsuffixed(closure_states.len());
    let indexed = tags.contains(&crate::nfa_search::PIKE_BYTE_SPLIT);
    let span = if indexed {
        quote!(#rt::helpers::pike_find_span_indexed)
    } else {
        quote!(#rt::pike_find_span)
    };
    let captures = if indexed {
        quote!(#rt::helpers::pike_find_span_captures_indexed)
    } else {
        quote!(#rt::pike_find_span_captures)
    };
    let reverse = if indexed {
        quote!(#rt::helpers::pike_find_start_indexed)
    } else {
        quote!(#rt::pike_find_start)
    };
    let compact_find_span = if let Some(shortcut) = span_shortcut {
        quote! { (#shortcut)(bytes, from) }
    } else if closure_offsets.is_empty() || tagged_closure {
        quote! {
            #span(&program(), bytes, from)
        }
    } else {
        quote! {
            #rt::pike_find_span_static(
                &program(),
                &CLOSURE_OFFSETS,
                &CLOSURE_STATES,
                bytes,
                from,
            )
        }
    };
    let compact_find_span_captures = if !closure_offsets.is_empty() && tagged_closure {
        quote! {
            #[inline]
            pub fn compact_find_span_captures(
                bytes: &[u8],
                from: usize,
                slots: &mut [::core::option::Option<usize>],
            ) -> ::core::option::Option<(usize, usize)> {
                #rt::pike_find_span_captures_static(
                    &program(),
                    &CLOSURE_OFFSETS,
                    &CLOSURE_STATES,
                    bytes,
                    from,
                    slots,
                )
            }
        }
    } else {
        quote! {
            #[inline]
            pub fn compact_find_span_captures(
                bytes: &[u8],
                from: usize,
                slots: &mut [::core::option::Option<usize>],
            ) -> ::core::option::Option<(usize, usize)> {
                #captures(&program(), bytes, from, slots)
            }
        }
    };
    let compact_count_spans = if span_shortcut.is_some() {
        quote! {
            let mut prepare = prepare;
            #rt::count_spans(bytes, UTF8, min_len, |bytes, from| {
                let from = prepare(bytes, from)?;
                compact_find_span(bytes, from)
            })
        }
    } else if indexed && let Some(shortcut) = count_shortcut {
        quote! {
            #rt::helpers::pike_count_spans_indexed_prefix_shortcut(
                &program(), bytes, min_len, prepare, #shortcut
            )
        }
    } else if indexed {
        quote! {
            #rt::helpers::pike_count_spans_indexed(&program(), bytes, min_len, prepare)
        }
    } else {
        quote! {
            let mut prepare = prepare;
            #rt::count_spans(bytes, UTF8, min_len, |bytes, from| {
                let from = prepare(bytes, from)?;
                compact_find_span(bytes, from)
            })
        }
    };

    let start = Literal::u32_suffixed(program.start);
    let terminator = Literal::u8_suffixed(terminator);
    let utf8 = if utf8 { quote!(true) } else { quote!(false) };

    quote! {
        #byte_split_capability
        static TAGS: [u8; #tags_len] = *#tags_bytes;
        #[allow(long_running_const_eval)]
        static ARG_A: [u32; #args_len] = #rt::decode_u32s(#arg_a_bytes);
        #[allow(long_running_const_eval)]
        static ARG_B: [u32; #args_len] = #rt::decode_u32s(#arg_b_bytes);
        #[allow(long_running_const_eval)]
        static ARG_C: [u32; #args_len] = #rt::decode_u32s(#arg_c_bytes);
        #[allow(long_running_const_eval)]
        static SPLITS: [u32; #splits_len] = #rt::decode_u32s(#splits_bytes);
        #[allow(long_running_const_eval)]
        static CLOSURE_OFFSETS: [u32; #closure_offsets_len] =
            #rt::decode_u32s(#closure_offsets_bytes);
        #[allow(long_running_const_eval)]
        static CLOSURE_STATES: [u32; #closure_states_len] =
            #rt::decode_u32s(#closure_states_bytes);
        const START: u32 = #start;
        const TERMINATOR: u8 = #terminator;
        const UTF8: bool = #utf8;

        #[inline]
        pub fn program() -> #rt::PikeTables<'static> {
            #rt::PikeTables {
                tags: &TAGS,
                arg_a: &ARG_A,
                arg_b: &ARG_B,
                arg_c: &ARG_C,
                splits: &SPLITS,
                start: START,
                terminator: TERMINATOR,
                utf8: UTF8,
            }
        }

        #[inline]
        pub fn compact_find_span(
            bytes: &[u8],
            from: usize,
        ) -> ::core::option::Option<(usize, usize)> {
            #compact_find_span
        }

        #[inline]
        pub fn compact_count_spans<F>(bytes: &[u8], min_len: usize, prepare: F) -> usize
        where
            F: ::core::ops::FnMut(&[u8], usize) -> ::core::option::Option<usize>,
        {
            #compact_count_spans
        }

        #compact_find_span_captures
        #[inline]
        pub fn compact_find_start(bytes: &[u8], end: usize, floor: usize) -> ::core::option::Option<usize> {
            #reverse(&program(), bytes, end, floor)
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

fn has_epsilon_cycle(program: &PikeProgram) -> bool {
    fn targets(program: &PikeProgram, state: usize) -> &[u32] {
        match &program.insts[state] {
            PikeInst::Split { off, len, .. } => {
                &program.splits[*off as usize..(*off + *len) as usize]
            }
            PikeInst::Look { next, .. } | PikeInst::Save { next, .. } => {
                ::core::slice::from_ref(next)
            }
            PikeInst::Byte { .. } | PikeInst::Match => &[],
        }
    }

    let mut incoming = vec![0usize; program.insts.len()];
    for state in 0..program.insts.len() {
        for &target in targets(program, state) {
            incoming[target as usize] += 1;
        }
    }
    let mut ready: Vec<usize> = incoming
        .iter()
        .enumerate()
        .filter_map(|(state, &count)| (count == 0).then_some(state))
        .collect();
    let mut removed = 0;
    while let Some(state) = ready.pop() {
        removed += 1;
        for &target in targets(program, state) {
            let count = &mut incoming[target as usize];
            *count -= 1;
            if *count == 0 {
                ready.push(target as usize);
            }
        }
    }
    removed != program.insts.len()
}

fn compact_static_closures(program: &PikeProgram) -> Option<(Vec<u32>, Vec<u32>)> {
    let n = program.insts.len();
    if n > COMPACT_CLOSURE_STATE_LIMIT
        || program.insts.iter().any(|inst| {
            matches!(
                inst,
                PikeInst::Look { .. }
                    | PikeInst::Split {
                        zero_progress_exit: Some(_),
                        ..
                    }
            )
        })
    {
        return None;
    }

    let tagged = program
        .insts
        .iter()
        .any(|inst| matches!(inst, PikeInst::Save { .. }));
    // Flattening splits erases their per-position visit stamps. A nullable
    // tagged cycle needs those stamps to reject an empty iteration before
    // it can publish a lower-priority branch's capture history.
    if tagged && has_epsilon_cycle(program) {
        return None;
    }
    let mut offsets = Vec::with_capacity(n + 1);
    let mut states = Vec::new();
    for seed in 0..n {
        offsets.push(u32::try_from(states.len()).ok()?);
        let mut visited = vec![false; n];
        let mut stack = vec![u32::try_from(seed).ok()?];
        while let Some(state) = stack.pop() {
            let idx = state as usize;
            if visited[idx] {
                continue;
            }
            visited[idx] = true;
            match program.insts[idx] {
                PikeInst::Byte { .. } | PikeInst::Save { .. } => states.push(state),
                PikeInst::Split { off, len, .. } => {
                    for &target in program.splits[off as usize..(off + len) as usize]
                        .iter()
                        .rev()
                    {
                        stack.push(target);
                    }
                }
                PikeInst::Match if tagged => states.push(state),
                PikeInst::Match => {
                    states.push(u32::MAX);
                    stack.clear();
                }
                PikeInst::Look { .. } => unreachable!(),
            }
            if states.len() > COMPACT_CLOSURE_ENTRY_LIMIT {
                return None;
            }
        }
    }
    offsets.push(u32::try_from(states.len()).ok()?);
    Some((offsets, states))
}

#[cfg(test)]
mod prefix_tests {
    use super::*;
    use crate::char_class::CharClass;
    use crate::dfa::pike;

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
        for scalar in 0xfff..=0x1101 {
            let ch = char::from_u32(scalar).unwrap();
            let mut buf = [0; 4];
            let text = ch.encode_utf8(&mut buf).as_bytes();
            let (tags, arg_a, arg_b, arg_c) = compact.flat_arrays();
            let tables = crate::nfa_search::PikeTables {
                tags: &tags,
                arg_a: &arg_a,
                arg_b: &arg_b,
                arg_c: &arg_c,
                splits: &compact.splits,
                start: compact.start,
                terminator: b'\n',
                utf8: true,
            };
            assert_eq!(
                crate::nfa_search::find_span(&tables, text, 0),
                class.contains(ch).then_some((0, text.len())),
                "{scalar:x}"
            );
        }
    }

    #[test]
    fn indexed_byte_split_emission_requires_matching_runtime_capability() {
        let mut class = CharClass::empty();
        for scalar in (0x1000..=0x1100).step_by(2) {
            let ch = char::from_u32(scalar).unwrap();
            class.push_range(ch, ch);
        }
        let program = pike::compile(&Node::Set(class), b'\n', false).unwrap();
        let unchanged = program.clone();
        let wide = emit_pike_tables(&program, &quote!(::regexity), b'\n', true, None).to_string();
        assert!(wide.contains("helpers :: PIKE_BYTE_SPLIT"));
        assert_eq!(program, unchanged);
        let small = pike::compile(&Node::One('a'), b'\n', false).unwrap();
        let small = emit_pike_tables(&small, &quote!(::regexity), b'\n', true, None).to_string();
        assert!(!small.contains("PIKE_BYTE_SPLIT"));
    }
}
