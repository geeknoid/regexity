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
    emit_regex_impl, emit_required_literal_guard,
};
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

/// Emit a matcher whose search is a Pike-VM walk over `program`.
///
/// `program` must be the tagged form whenever `opts.capture_count` is
/// non-zero: a capture-erased program has no `Save` instructions to fill the
/// slots this emits reads of, so the generated `captures` would report every
/// group as absent rather than as unmatched. `RegexBuilder::analyze` is what
/// upholds that, by compiling the tagged form exactly when the pattern
/// declares groups.
///
/// `specialized_count` is a `pub fn count(bytes: &[u8]) -> usize` body that
/// [`super::regex::emit_regex_selected`]'s own count portfolio already chose
/// for this pattern independently of which primary search backend wins --
/// counting never needs a start position or captures, so its winner stays
/// valid whichever program answers `run_from`. Reusing it here (P14's
/// bounded-floor reroute and its banded admission both pass one) is what
/// keeps flooring or banding the *primary* matcher from silently discarding
/// an already-selected, possibly heavily specialized count kernel in favor of
/// the generic `count_matches` derivation over `run_from`. `None`, or an
/// empty stream, falls back to that generic derivation exactly as before.
pub(super) fn emit_nfa(
    program: &PikeProgram,
    opts: &EmitContext,
    required_literals: Option<&[String]>,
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

    let direct_erased = opts.capture_count == 0
        && !program.positional_look
        && program.insts.len() <= DIRECT_STATE_THRESHOLD;
    let direct_tagged = opts.capture_count != 0
        && !program.positional_look
        && program.insts.len() <= DIRECT_TAGGED_STATE_THRESHOLD;
    let compact_tagged_static =
        !direct_tagged && opts.capture_count != 0 && compact_static_closures(program).is_some();
    let program_defs = if direct_erased {
        emit_pike_direct_walk(program, opts)
    } else if direct_tagged {
        emit_pike_direct_tagged_walk(program, opts, slot_count(program, opts))
    } else {
        emit_pike_tables(program, rt, opts.line_terminator, !opts.bytes)
    };

    // An empty stream is the "no specialized count" case a caller with none to
    // offer passes uniformly, exactly like `None`.
    let specialized_count = specialized_count.filter(|tokens| !tokens.is_empty());
    let name_index_fn = emit_name_index(&opts.capture_names);
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        if specialized_count.is_some() {
            RegexImplShape::ForwardMemo
        } else {
            RegexImplShape::Forward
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
    let required_guard = required_literals
        .map(|literals| emit_required_literal_guard(literals, rt))
        .unwrap_or_default();
    let run_from_body = if opts.capture_count == 0 {
        if direct_erased {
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
        } else if compact_tagged_static {
            quote! { compact_find_span_captures(bytes, from, &mut slots) }
        } else {
            quote! { #rt::pike_find_span_captures(&program(), bytes, from, &mut slots) }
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

            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #required_guard
                #run_from_body
            }

            #specialized_count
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
        Look::NotPythonWordBoundary => quote! { !#rt::is_boundary_python(bytes, pos) },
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
        Look::StartLineCrlf
        | Look::EndLineCrlf
        | Look::StartLineAny { .. }
        | Look::EndLineAny { .. }
        | Look::EndZ
        | Look::EndZAny(_) => {
            unreachable!("position-dependent looks are emitted through the table driver")
        }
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
            PikeInst::Byte { .. } => quote! {
                closed[closed_len] = (state, start);
                closed_len += 1;
            },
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
                stack_len = 0;
            },
        };
        quote!(#id => { #body })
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
                    next_seeds[next_len] = (#next, start);
                    next_len += 1;
                }
            }
        })
    });

    quote! {
        fn direct_find_span(
            bytes: &[u8],
            at: usize,
        ) -> ::core::option::Option<(usize, usize)> {
            assert!(at <= bytes.len(), "search start past the end of the haystack");
            let mut visited = [0u32; #n];
            let mut epoch = 0u32;
            let mut seeds = [(0u32, 0usize); #seeds_capacity];
            let mut seeds_len = 0usize;
            let mut closed = [(0u32, 0usize); #n];
            let mut next_seeds = [(0u32, 0usize); #seeds_capacity];
            let mut stack = [(0u32, 0usize); #stack_capacity];
            let mut best = ::core::option::Option::None;
            let mut pos = at;

            loop {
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
                let mut closed_len = 0usize;
                let mut stack_len = 0usize;
                while seeds_len > 0 {
                    seeds_len -= 1;
                    stack[stack_len] = seeds[seeds_len];
                    stack_len += 1;
                }
                while stack_len > 0 {
                    stack_len -= 1;
                    let (state, start) = stack[stack_len];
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
                let byte = bytes[pos];
                let mut next_len = 0usize;
                for &(state, start) in &closed[..closed_len] {
                    match state {
                        #(#transition_arms,)*
                        _ => ::core::unreachable!("direct Pike closure contains a non-byte state"),
                    }
                }
                ::core::mem::swap(&mut seeds, &mut next_seeds);
                seeds_len = next_len;
                pos += 1;
            }
            best
        }
    }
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
                [::core::option::Option::None; #closed_slots_lit];
            let mut stepped_states = [0u32; #thread_capacity_lit];
            let mut stepped_slots =
                [::core::option::Option::None; #thread_slots_lit];
            let mut best = ::core::option::Option::None;
            let mut pos = at;

            loop {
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
) -> TokenStream {
    let (tags, arg_a, arg_b, arg_c) = program.flat_arrays();
    let tagged_closure = program
        .insts
        .iter()
        .any(|inst| matches!(inst, PikeInst::Save { .. }));
    let (closure_offsets, closure_states) = compact_static_closures(program).unwrap_or_default();

    let tags_bytes = Literal::byte_string(&tags);
    let tags_len = Literal::usize_unsuffixed(tags.len());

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

    let splits_bytes = pack_u32s(&program.splits);
    let splits_len = Literal::usize_unsuffixed(program.splits.len());
    let closure_offsets_bytes = pack_u32s(&closure_offsets);
    let closure_offsets_len = Literal::usize_unsuffixed(closure_offsets.len());
    let closure_states_bytes = pack_u32s(&closure_states);
    let closure_states_len = Literal::usize_unsuffixed(closure_states.len());
    let compact_find_span = if closure_offsets.is_empty() || tagged_closure {
        quote! {
            #rt::pike_find_span(&program(), bytes, from)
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
        TokenStream::new()
    };

    let start = Literal::u32_suffixed(program.start);
    let terminator = Literal::u8_suffixed(terminator);
    let utf8 = if utf8 { quote!(true) } else { quote!(false) };

    quote! {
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

        #compact_find_span_captures
    }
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
