//! Emitting a compiled one-pass program as a matcher (P9).
//!
//! The program is built in [`crate::dfa::onepass`]; this turns it into the
//! module a generated matcher expects, with the same `run_from` signature
//! [`super::dfa`] and [`super::nfa`] produce -- except that, unlike either of
//! those, `run_from` here actually publishes capture groups, because
//! [`crate::dfa::onepass::compile`] proved there is exactly one path through
//! the program and so nothing to replay.
//!
//! # Two lowerings of the same program
//!
//! [`emit_onepass`] chooses between two shapes for the identical
//! [`OnePassProgram`], never between two different analyses of the pattern:
//! at or below [`DIRECT_STATE_THRESHOLD`] states, every state becomes a literal
//! `match` arm testing byte ranges directly against `bytes[pos]`
//! (`emit_onepass_direct_walk`); at or above it, the states are packed into
//! the same kind of static tables [`super::nfa`] uses and walked by
//! `regexity::helpers::onepass::find`/`find_unanchored`
//! (`emit_onepass_compact_walk`). Both produce a `walk` function with the
//! identical signature and semantics, so everything downstream of it --
//! the anchored-versus-restarted driver, and the capture assembly -- is
//! written once rather than twice.
//!
//! # Selection
//!
//! [`crate::emit::regex`] offers the compiled program to the authoritative
//! primary portfolio when its start is anchored or the selected candidate
//! stream and validation distance prove a bounded per-byte cost. Forcing
//! remains available for differential tests and attribution, but is no longer
//! the production route.

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::analysis::fixed_byte_width;
use super::dfa::{DfaTableSource, emit_dfa_tables, emit_span_search};
use super::generated_attr::{default_derives, default_doc, describe_pattern, generated_code_attr};
use super::regex::{
    EmitContext, RegexImplShape, capture_names_array, emit_name_index, emit_push_type,
    emit_regex_impl, erase_captures, pure_literal,
};
use super::{CandidateStream, Emitter, StartOpt, emit_next_start};
use crate::ast::Node;
use crate::dfa::{CompiledDfa, onepass::OnePassProgram};

/// The most states [`emit_onepass`] will lower to a literal `match` arm per
/// state before switching to the packed table form.
///
/// B9's capture-publishing instruction sweep keeps the direct form through
/// eight groups (15 states, 8,116 generated-source bytes) and switches before
/// twelve groups, where the compact form is smaller. This is a state ceiling
/// and not a syntax rule: every eligible program is measured by the machine
/// the compiler actually built.
const DIRECT_STATE_THRESHOLD: usize = 15;

/// A second ceiling for transition and capture-write expansion.
///
/// State count alone understates a branchy state's generated footprint. One
/// unit is one emitted state arm, range test, or direct slot assignment. The
/// attribution family reaches 47 units at eight groups; 64 leaves measured
/// headroom without allowing a small number of dense states to explode into a
/// direct walk larger than the compact tables it replaces.
const DIRECT_CODE_UNIT_THRESHOLD: usize = 64;

fn direct_code_units(program: &OnePassProgram) -> usize {
    program
        .states
        .iter()
        .fold(program.states.len(), |total, state| {
            let transitions = state.transitions.len();
            let transition_writes = state
                .transitions
                .iter()
                .map(|transition| transition.writes.len())
                .sum::<usize>();
            let terminal_writes = state.accept.as_ref().map_or(0, Vec::len)
                + state.eoi_accept.as_ref().map_or(0, Vec::len);
            total
                .saturating_add(transitions)
                .saturating_add(transition_writes)
                .saturating_add(terminal_writes)
        })
}

pub(super) fn uses_direct_lowering(program: &OnePassProgram) -> bool {
    program.states.len() <= DIRECT_STATE_THRESHOLD
        && direct_code_units(program) <= DIRECT_CODE_UNIT_THRESHOLD
}

/// Prove a mandatory first byte across every possible left context.
///
/// Dead start states impose no byte requirement, but any empty acceptance or
/// non-singleton transition invalidates the proof. The walk still evaluates
/// anchors and performs all capture writes at the candidate's original start.
fn mandatory_leading_byte(program: &OnePassProgram, bytes: bool) -> Option<u8> {
    let mut leading = None;
    for &start in &program.starts {
        let state = &program.states[start as usize];
        if state.accept.is_some() || state.eoi_accept.is_some() {
            return None;
        }
        for transition in &state.transitions {
            if transition.lo != transition.hi || leading.is_some_and(|byte| byte != transition.lo) {
                return None;
            }
            leading = Some(transition.lo);
        }
    }
    // A continuation byte alone cannot identify a legal `str` start.
    leading.filter(|byte| bytes || byte & 0xC0 != 0x80)
}

/// Recover captures whose positions cannot depend on a successful path.
///
/// Alternation, repeated captures and contextual capture-producing constructs
/// deliberately retain the tagged walk, even when their total width is fixed.
fn fixed_capture_offsets(
    node: &Node,
    bytes: bool,
    start: u32,
    captures: &mut Vec<(u32, u32, u32)>,
) -> Option<u32> {
    match node {
        Node::Capture { number, child, .. } => {
            let end = fixed_capture_offsets(child, bytes, start, captures)?;
            captures.push((*number, start, end));
            Some(end)
        }
        Node::Concatenate(children) => children.iter().try_fold(start, |offset, child| {
            fixed_capture_offsets(child, bytes, offset, captures)
        }),
        Node::Empty
        | Node::Anchor(_)
        | Node::Boundary(_)
        | Node::One(_)
        | Node::Notone(_)
        | Node::Multi(_)
        | Node::Set(_)
        | Node::SingleLoop { .. } => start.checked_add(fixed_byte_width(node, bytes)?),
        _ => None,
    }
}

/// Whether the selected required-candidate stream is selective enough to
/// replace a byte-by-byte one-pass restart.
///
/// Tiny folded literals still need their selected scanner: otherwise even a
/// sparse ASCII case pair restarts the machine at every input character.
/// Unfolded tiny literals retain the direct leading-byte path.
pub(super) fn uses_candidate_start(root: &Node, opts: &EmitContext) -> bool {
    if !opts.heuristics || super::anchored_to_start(root) {
        return false;
    }
    if super::prefilter::positional_class_literal(root).is_some() {
        return true;
    }
    if (opts.bytes || opts.line_terminator.is_ascii())
        && opts.nfa().is_some_and(|program| {
            super::nfa::anchor_start_candidate(program, &opts.runtime_path, &quote! { start })
                .is_some()
        })
    {
        return true;
    }
    let short_folded = matches!(
        opts.required_facts.selected.stream(),
        CandidateStream::Forward(StartOpt::Literals { literals, ci: true })
            if literals.len() == 1 && !literals[0].is_empty()
    );
    let selective = short_folded
        || match opts.required_facts.selected.fact().content {
            super::RequiredContent::Literal { bytes } => bytes >= 3,
            super::RequiredContent::LiteralSet { min_bytes, .. } => min_bytes >= 3,
            super::RequiredContent::BranchCandidates { min_bytes, .. } => min_bytes >= 3,
            super::RequiredContent::Class { run, .. } => run >= 2,
            super::RequiredContent::ClassPair { .. } | super::RequiredContent::ShiftAnd => true,
            super::RequiredContent::None
            | super::RequiredContent::Automaton
            | super::RequiredContent::Supplied => false,
        };
    selective
        && !matches!(
            opts.required_facts.selected.stream(),
            CandidateStream::Unfiltered | CandidateStream::Forward(StartOpt::None)
        )
}

/// Emit a matcher whose search is a one-pass walk over `program`.
///
/// `anchored` selects the driver around `walk`: a single attempt at `from`
/// when the pattern's own start is already pinned down, or a restart at every
/// later position when it is not. Both are built from the same `walk`
/// function; see the module docs for why only the *lowering* of that function
/// varies with the program's size.
pub(super) fn emit_onepass(
    program: &OnePassProgram,
    root: &Node,
    opts: &EmitContext,
    anchored: bool,
    operation_dfa: Option<(&CompiledDfa, &DfaTableSource<'_>, bool, bool, bool)>,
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

    let nslots = 2 * (program.group_count + 1);
    let nslots_lit = Literal::usize_unsuffixed(nslots as usize);
    let utf8_lit = if opts.bytes {
        quote!(false)
    } else {
        quote!(true)
    };
    debug_assert!(
        operation_dfa.is_none() || uses_direct_lowering(program),
        "operation-specific DFA helpers currently accompany direct one-pass programs only",
    );
    let walk_fn = if uses_direct_lowering(program) {
        emit_onepass_direct_walk(program, opts, nslots, true)
    } else {
        emit_onepass_compact_walk(program, opts, nslots)
    };
    // A second, captures-free walk purely for `is_match`, structurally
    // identical to `walk` above but never writing a capture slot. Below the
    // size where `walk` still inlines into its caller, an optimizer can
    // prove those writes dead on its own and this changes nothing measured;
    // past it, `walk` stops inlining and the writes `is_match` never reads
    // become real, roughly doubling instruction count for no observable
    // reason -- the sixth finding in `PERF-PLAN.md`. Emitting the omission
    // structurally, rather than trusting an inliner budget forever, is the
    // actual fix.
    let walk_is_match_fn = if uses_direct_lowering(program) {
        emit_onepass_direct_walk_is_match(program, opts)
    } else {
        emit_onepass_compact_walk_is_match(opts)
    };
    let operation_defs = operation_dfa.map(|(dfa, source, _, _, _)| {
        let tables = emit_dfa_tables(dfa, rt, source);
        let span_search = emit_span_search(
            root,
            opts,
            quote!(f_find_end),
            quote!(r_tables()),
            quote!(TERMINATOR),
        );
        let anchored_guard = anchored
            .then(|| mandatory_leading_byte(program, opts.bytes))
            .flatten()
            .map(|byte| {
                let byte = Literal::u8_suffixed(byte);
                quote! {
                    if bytes.get(from) != ::core::option::Option::Some(&#byte) {
                        return ::core::option::Option::None;
                    }
                }
            });
        quote! {
            #tables

            #[inline]
            #[allow(dead_code, reason = "selected operation may keep the one-pass entry")]
            pub fn run_dfa_is_match(bytes: &[u8], from: usize) -> bool {
                #rt::dfa_is_match(&f_tables(), bytes, from, TERMINATOR)
            }

            #[inline]
            #[allow(dead_code, reason = "selected operation may keep the one-pass entry")]
            pub fn run_dfa_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #anchored_guard
                match #span_search {
                    #rt::DfaSpanOutcome::Found(start, end) =>
                        ::core::option::Option::Some((
                            start, end, [::core::option::Option::None; NCAPS],
                        )),
                    #rt::DfaSpanOutcome::NoMatch | #rt::DfaSpanOutcome::Quit =>
                        ::core::option::Option::None,
                }
            }
        }
    });
    let dfa_is_match = operation_dfa.is_some_and(|(_, _, selected, _, _)| selected);
    let dfa_find = operation_dfa.is_some_and(|(_, _, _, selected, _)| selected);
    let dfa_captures = operation_dfa.is_some_and(|(_, _, _, _, selected)| selected);
    let find_body = if dfa_find {
        quote! { run_dfa_find_from(bytes, from) }
    } else {
        quote! { run_from(bytes, from) }
    };
    let capture_layout = super::CaptureLayout::new(opts.capture_count as usize + 1);
    let whole_slot = capture_layout
        .user_slot(0)
        .expect("every published capture layout contains the whole match");
    let mut fixed_captures = Vec::new();
    let fixed_width = fixed_capture_offsets(root, opts.bytes, 0, &mut fixed_captures);
    let assignments = fixed_captures.iter().map(|&(group, start, end)| {
        let slot = capture_layout
            .user_slot(group)
            .expect("one-pass groups belong to the published capture layout");
        let start = Literal::u32_unsuffixed(start);
        let end = Literal::u32_unsuffixed(end);
        quote! {
            caps[#slot] = ::core::option::Option::Some((
                start + #start as usize, start + #end as usize,
            ));
        }
    });
    let fixed_assemble = quote! {
        let mut caps: Caps = [::core::option::Option::None; NCAPS];
        caps[#whole_slot] = ::core::option::Option::Some((start, end));
        #(#assignments)*
        ::core::option::Option::Some((start, end, caps))
    };
    let captures_body = if dfa_captures && let Some(width) = fixed_width {
        let width = Literal::u32_unsuffixed(width);
        quote! {
            let (start, end, _) = run_dfa_find_from(bytes, from)?;
            if end - start != #width as usize {
                return run_from(bytes, start).filter(|&(_, actual_end, _)| actual_end == end);
            }
            #fixed_assemble
        }
    } else if dfa_captures {
        quote! {
            let (start, expected_end, _) = run_dfa_find_from(bytes, from)?;
            run_from(bytes, start).filter(|&(_, end, _)| end == expected_end)
        }
    } else {
        quote! { run_from(bytes, from) }
    };

    let cap_assignments = (1..=opts.capture_count).map(|group| {
        let group_slot = capture_layout
            .user_slot(group)
            .expect("one-pass groups belong to the published capture layout");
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
    let assemble = quote! {
        let mut caps: Caps = [::core::option::Option::None; NCAPS];
        caps[#whole_slot] = ::core::option::Option::Some((start, end));
        #(#cap_assignments)*
        ::core::option::Option::Some((start, end, caps))
    };
    let uses_required_candidate = uses_candidate_start(root, opts);
    let anchor_candidate = (opts.heuristics
        && !anchored
        && (opts.bytes || opts.line_terminator.is_ascii()))
    .then(|| {
        opts.nfa()
            .and_then(|program| super::nfa::anchor_start_candidate(program, rt, &quote! { start }))
    })
    .flatten();
    // A required prefix alone is not a match. Re-extract the complete literal
    // and require invariant captures before allowing the scanner to publish it.
    // `pure_literal` rejects non-ASCII fold orbits and mixed sensitivity.
    let exact_ci_literal = (uses_required_candidate && fixed_width.is_some())
        .then(|| pure_literal(&erase_captures(root)))
        .flatten()
        .filter(|(literal, ci)| *ci && literal.is_ascii());
    let min_len = fixed_width.unwrap_or_else(|| crate::reduce::min_length(root)) as usize;
    let leading_byte = if opts.heuristics && !anchored && !uses_required_candidate {
        mandatory_leading_byte(program, opts.bytes)
    } else {
        None
    };
    let uses_candidate_start = uses_required_candidate || leading_byte.is_some();
    let (candidate_defs, candidate_funcs, candidate_factory, candidate_call) = if let Some(byte) =
        leading_byte
    {
        let byte = Literal::u8_unsuffixed(byte);
        (
            quote! {
                #[inline]
                fn next_candidate(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                    if bytes.get(start) == ::core::option::Option::Some(&#byte) {
                        ::core::option::Option::Some(start)
                    } else {
                        #rt::find_byte_set(bytes, start, &[#byte])
                    }
                }
            },
            Vec::new(),
            TokenStream::new(),
            quote! { next_candidate(bytes, search)? },
        )
    } else if let Some((literal, _)) = &exact_ci_literal {
        let literal = Literal::string(literal);
        (
            quote! {
                #[inline]
                fn next_candidate(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                    if bytes.len().saturating_sub(start) < MIN_LEN {
                        return ::core::option::Option::None;
                    }
                    static FINDER: #rt::OnceLock<#rt::CiSubstring> = #rt::OnceLock::new();
                    FINDER.get_or_init(|| #rt::CiSubstring::new(#literal)).find(bytes, start)
                }
            },
            Vec::new(),
            TokenStream::new(),
            quote! { next_candidate(bytes, search)? },
        )
    } else if let Some(candidate) = anchor_candidate {
        (
            quote! {
                #[inline]
                fn next_candidate(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                    #candidate
                }
            },
            Vec::new(),
            TokenStream::new(),
            quote! { next_candidate(bytes, search)? },
        )
    } else if uses_required_candidate {
        let mut emitter = Emitter::new(
            opts.runtime_path.clone(),
            super::Dir::Forward,
            opts.capture_count as usize + 1,
        );
        emitter.line_terminator = opts.line_terminator;
        emitter.unset_backref = opts.unset_backref;
        emitter.bytes = opts.bytes;
        let scan = emit_next_start(
            &mut emitter,
            root,
            &opts.runtime_path,
            true,
            &opts.required_facts,
            None,
        );
        let (defs, prep, body) = (scan.defs, scan.prep, scan.body);
        let funcs = emitter.funcs;
        if prep.is_empty() {
            (
                quote! {
                    #defs
                    #[inline]
                    fn next_candidate(bytes: &[u8], start: usize) -> ::core::option::Option<usize> {
                        #body
                    }
                },
                funcs,
                quote! {},
                quote! { next_candidate(bytes, search)? },
            )
        } else {
            (
                quote! {
                    #defs
                    #[inline]
                    fn next_candidate(
                    ) -> impl ::core::ops::Fn(&[u8], usize) -> ::core::option::Option<usize> {
                        #prep
                        move |bytes: &[u8], start: usize| { #body }
                    }
                },
                funcs,
                quote! { let next_candidate = next_candidate(); },
                quote! { next_candidate(bytes, search)? },
            )
        }
    } else {
        (
            TokenStream::new(),
            Vec::new(),
            TokenStream::new(),
            TokenStream::new(),
        )
    };
    let is_match_body = if dfa_is_match {
        quote! { run_dfa_is_match(bytes, from) }
    } else if exact_ci_literal.is_some() {
        quote! { next_candidate(bytes, from).is_some() }
    } else if anchored {
        quote! { walk_is_match(bytes, from) }
    } else if uses_candidate_start {
        quote! {
            #candidate_factory
            let mut search = from;
            loop {
                let at = match next_candidate(bytes, search) {
                    ::core::option::Option::Some(at) => at,
                    ::core::option::Option::None => return false,
                };
                if walk_is_match(bytes, at) {
                    return true;
                }
                if at >= bytes.len() {
                    return false;
                }
                search = #rt::onepass_next_start(bytes, at, UTF8);
            }
        }
    } else {
        quote! {
            let mut at = from;
            loop {
                if walk_is_match(bytes, at) {
                    return true;
                }
                if at >= bytes.len() {
                    return false;
                }
                at = #rt::onepass_next_start(bytes, at, UTF8);
            }
        }
    };
    let run_from_body = if exact_ci_literal.is_some() {
        quote! {
            let start = next_candidate(bytes, from)?;
            let end = start + MIN_LEN;
            #fixed_assemble
        }
    } else if fixed_width.is_some() {
        // The complete machine still validates anchors, boundaries and classes.
        // Only capture positions proven invariant are assembled without tags.
        quote! {
            let (start, end) = run_span_from(bytes, from)?;
            #fixed_assemble
        }
    } else if anchored {
        quote! {
            let (start, end, slots) = walk(bytes, from)?;
            #assemble
        }
    } else if uses_candidate_start {
        quote! {
            #candidate_factory
            let mut search = from;
            let (start, end, slots) = loop {
                let at = #candidate_call;
                if let ::core::option::Option::Some(result) = walk(bytes, at) {
                    break result;
                }
                if at >= bytes.len() {
                    return ::core::option::Option::None;
                }
                search = #rt::onepass_next_start(bytes, at, UTF8);
            };
            #assemble
        }
    } else {
        // The restart rule, not the program, is what decides which positions
        // are legal starts: over a `str` only character boundaries are, or a
        // reported span could begin inside a character and be unsliceable.
        // `UTF8` is the matcher's own haystack mode, and the step is the one
        // `regexity::helpers::onepass::find_unanchored` takes for the compact
        // lowering, so both lowerings restart identically.
        quote! {
            let mut at = from;
            let (start, end, slots) = loop {
                if let ::core::option::Option::Some(result) = walk(bytes, at) {
                    break result;
                }
                if at >= bytes.len() {
                    return ::core::option::Option::None;
                }
                at = #rt::onepass_next_start(bytes, at, UTF8);
            };
            #assemble
        }
    };
    let positional_defs = super::prefilter::positional_class_span(root, opts);
    let positional_span = positional_defs.is_some();
    let run_from_body = if positional_span {
        quote! { positional_find_captures(bytes, from) }
    } else {
        run_from_body
    };
    let is_match_body = if positional_span {
        quote! { positional_contains(bytes, from) }
    } else {
        is_match_body
    };
    let find_body = if positional_span {
        quote! { positional_find_captures(bytes, from) }
    } else {
        find_body
    };
    let captures_body = if positional_span {
        quote! { positional_find_captures(bytes, from) }
    } else {
        captures_body
    };
    let positional_count = positional_span.then(|| {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                positional_count(bytes)
            }
        }
    });
    let specialized_count = positional_count.as_ref().or(specialized_count);
    let fallback_count =
        opts.specialized_count && specialized_count.is_none_or(TokenStream::is_empty);
    let span_search = (fallback_count || fixed_width.is_some()).then(|| {
        let walk = if uses_direct_lowering(program) {
            emit_onepass_direct_walk(program, opts, nslots, false)
        } else {
            quote! {
                #[inline]
                fn walk_span(bytes: &[u8], at: usize) -> ::core::option::Option<(usize, usize)> {
                    #rt::onepass_find_span(&tables(), bytes, at, TERMINATOR)
                }
            }
        };
        let body = if anchored {
            quote! { walk_span(bytes, from) }
        } else if uses_candidate_start {
            quote! {
                #candidate_factory
                let mut search = from;
                loop {
                    let at = #candidate_call;
                    if let ::core::option::Option::Some(span) = walk_span(bytes, at) {
                        return ::core::option::Option::Some(span);
                    }
                    if at >= bytes.len() {
                        return ::core::option::Option::None;
                    }
                    search = #rt::onepass_next_start(bytes, at, UTF8);
                }
            }
        } else {
            quote! {
                let mut at = from;
                loop {
                    if let ::core::option::Option::Some(span) = walk_span(bytes, at) {
                        return ::core::option::Option::Some(span);
                    }
                    if at >= bytes.len() {
                        return ::core::option::Option::None;
                    }
                    at = #rt::onepass_next_start(bytes, at, UTF8);
                }
            }
        };
        quote! {
            #walk

            #[inline]
            fn run_span_from(bytes: &[u8], from: usize) -> ::core::option::Option<(usize, usize)> {
                #body
            }

        }
    });
    let span_count = fallback_count.then(|| {
        quote! {
            #[inline]
            pub fn count(bytes: &[u8]) -> usize {
                #rt::count_spans(bytes, UTF8, MIN_LEN, run_span_from)
            }
        }
    });
    let name_index_fn = emit_name_index(&opts.capture_names);
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        // Always an "operations" shape (never `Forward`/`ForwardMemo`),
        // regardless of whether an `operation_dfa` was selected: `find_body`/
        // `captures_body` fall back to plain `run_from` when it wasn't
        // (see above), so `run_find_from`/`run_captures_from` behave
        // identically to `run_from` in that case, but this is what wires
        // `Regex::is_match` to `run_is_match` -- the module's dedicated
        // captures-free walk -- instead of the generic
        // `run_from(..).is_some()` fallback the `Forward`/`ForwardMemo`
        // shapes use, which would discard `run_is_match` entirely and
        // reintroduce the dead-store-elimination dependency this module's
        // `walk_is_match` exists to avoid.
        if fallback_count || specialized_count.is_some_and(|tokens| !tokens.is_empty()) {
            RegexImplShape::ForwardOperationsCount
        } else {
            RegexImplShape::ForwardOperations
        },
        opts.bytes,
        !opts.capture_names.is_empty(),
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let ncaps = Literal::u32_unsuffixed(opts.capture_count + 1);
    let static_ngroups = if let Some(n) = opts.pattern_facts.parsed.static_capture_count {
        let n = Literal::usize_unsuffixed(n as usize + 1);
        quote! { ::core::option::Option::Some(#n) }
    } else {
        quote! { ::core::option::Option::None }
    };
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
            pub const NGROUPS: usize = #ncaps as usize;
            pub const MIN_LEN: usize = #min_len;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> = #static_ngroups;
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            const NSLOTS: usize = #nslots_lit;
            /// Whether this matcher's haystack is a `str`, which is what
            /// decides where an unanchored retry may resume.
            #[allow(dead_code, reason = "unused by the anchored lowering, which never restarts")]
            const UTF8: bool = #utf8_lit;

            #name_index_fn
            #walk_fn
            #walk_is_match_fn
            #operation_defs
            #(#candidate_funcs)*
            #candidate_defs
            #positional_defs

            #[inline]
            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #run_from_body
            }

            #[inline]
            pub fn run_is_match(bytes: &[u8], from: usize) -> bool {
                #is_match_body
            }

            #[inline]
            pub fn run_find_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #find_body
            }

            #[inline]
            pub fn run_captures_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #captures_body
            }

            #specialized_count
            #span_search
            #span_count
        }

        #regex_impl
        #push_type
    }
}

/// Lower every state to a literal `match` arm testing its transitions'
/// byte ranges directly, for a program small enough that doing so stays a
/// short, single function.
fn emit_onepass_direct_walk(
    program: &OnePassProgram,
    opts: &EmitContext,
    nslots: u32,
    captures: bool,
) -> TokenStream {
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let nslots_lit = Literal::usize_unsuffixed(nslots as usize);

    let write_stmts = |writes: &[u32]| -> Vec<TokenStream> {
        if !captures {
            return Vec::new();
        }
        writes
            .iter()
            .map(|&slot| {
                let slot = Literal::u32_unsuffixed(slot);
                quote! { slots[#slot as usize] = ::core::option::Option::Some(pos); }
            })
            .collect::<Vec<_>>()
    };
    let result = if captures {
        quote! { (at, pos, slots) }
    } else {
        quote! { (at, pos) }
    };

    let state_arms = program.states.iter().enumerate().map(|(id, state)| {
        let id_lit =
            Literal::u32_unsuffixed(u32::try_from(id).expect("bounded by MAX_ONEPASS_STATES"));
        let byte_checks = state.transitions.iter().map(|t| {
            let lo = Literal::u8_unsuffixed(t.lo);
            let hi = Literal::u8_unsuffixed(t.hi);
            let next = Literal::u32_unsuffixed(t.next);
            let writes = write_stmts(&t.writes);
            quote! {
                if #lo <= byte && byte <= #hi {
                    #(#writes)*
                    state = #next;
                    pos += 1;
                    continue 'walk;
                }
            }
        });
        let accept_body = state.accept.as_deref().map_or_else(
            || quote! { return ::core::option::Option::None; },
            |writes| {
                let writes = write_stmts(writes);
                quote! {
                    #(#writes)*
                    return ::core::option::Option::Some(#result);
                }
            },
        );
        let eoi_body = state.eoi_accept.as_deref().map_or_else(
            || quote! { return ::core::option::Option::None; },
            |writes| {
                let writes = write_stmts(writes);
                quote! {
                    #(#writes)*
                    return ::core::option::Option::Some(#result);
                }
            },
        );
        quote! {
            #id_lit => {
                if pos < bytes.len() {
                    let byte = bytes[pos];
                    #(#byte_checks)*
                    #accept_body
                } else {
                    #eoi_body
                }
            }
        }
    });

    let starts = program.starts.map(Literal::u32_unsuffixed);
    let (name, result_type, slots) = if captures {
        (
            quote! { walk },
            quote! { (usize, usize, [::core::option::Option<usize>; NSLOTS]) },
            quote! {
                let mut slots: [::core::option::Option<usize>; #nslots_lit] =
                    [::core::option::Option::None; #nslots_lit];
            },
        )
    } else {
        (
            quote! { walk_span },
            quote! { (usize, usize) },
            TokenStream::new(),
        )
    };

    quote! {
        fn #name(
            bytes: &[u8],
            at: usize,
        ) -> ::core::option::Option<#result_type> {
            const TERMINATOR: u8 = #terminator;
            const STARTS: [u32; 4] = [ #(#starts),* ];
            if at > bytes.len() {
                return ::core::option::Option::None;
            }
            let prev_index = if at == 0 {
                0usize
            } else {
                let b = bytes[at - 1];
                if b == TERMINATOR {
                    2usize
                } else if b.is_ascii_alphanumeric() || b == b'_' {
                    1usize
                } else {
                    3usize
                }
            };
            let mut state: u32 = STARTS[prev_index];
            let mut pos = at;
            #slots
            'walk: loop {
                match state {
                    #(#state_arms)*
                    _ => ::core::unreachable!("one-pass program has no such state"),
                }
            }
        }
    }
}

/// The captures-free twin of [`emit_onepass_direct_walk`]: the identical
/// per-state dispatch and byte-range tests, with every `slots[..] = ...`
/// write omitted and no `slots` array carried at all, since `is_match` never
/// reads one back. See `emit_onepass`'s `walk_is_match_fn` for why this
/// exists as its own generated function rather than as `walk` plus an
/// optimizer's dead-store proof.
fn emit_onepass_direct_walk_is_match(program: &OnePassProgram, opts: &EmitContext) -> TokenStream {
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);

    let state_arms = program.states.iter().enumerate().map(|(id, state)| {
        let id_lit =
            Literal::u32_unsuffixed(u32::try_from(id).expect("bounded by MAX_ONEPASS_STATES"));
        let byte_checks = state.transitions.iter().map(|t| {
            let lo = Literal::u8_unsuffixed(t.lo);
            let hi = Literal::u8_unsuffixed(t.hi);
            let next = Literal::u32_unsuffixed(t.next);
            quote! {
                if #lo <= byte && byte <= #hi {
                    state = #next;
                    pos += 1;
                    continue 'walk;
                }
            }
        });
        let accept_body = if state.accept.is_some() {
            quote! { return true; }
        } else {
            quote! { return false; }
        };
        let eoi_body = if state.eoi_accept.is_some() {
            quote! { return true; }
        } else {
            quote! { return false; }
        };
        quote! {
            #id_lit => {
                if pos < bytes.len() {
                    let byte = bytes[pos];
                    #(#byte_checks)*
                    #accept_body
                } else {
                    #eoi_body
                }
            }
        }
    });

    let starts = program.starts.map(Literal::u32_unsuffixed);

    quote! {
        fn walk_is_match(bytes: &[u8], at: usize) -> bool {
            if at > bytes.len() {
                return false;
            }
            const TERMINATOR: u8 = #terminator;
            const STARTS: [u32; 4] = [ #(#starts),* ];
            let prev_index = if at == 0 {
                0usize
            } else {
                let b = bytes[at - 1];
                if b == TERMINATOR {
                    2usize
                } else if b.is_ascii_alphanumeric() || b == b'_' {
                    1usize
                } else {
                    3usize
                }
            };
            let mut state: u32 = STARTS[prev_index];
            let mut pos = at;
            'walk: loop {
                match state {
                    #(#state_arms)*
                    _ => ::core::unreachable!("one-pass program has no such state"),
                }
            }
        }
    }
}

/// Lower every state into the packed tables
/// `regexity::helpers::onepass::OnePassTables` borrows, and walk them with
/// the shared runtime kernel -- the same division [`super::nfa`] draws
/// between its program and `regexity::helpers::nfa::find_span`.
fn emit_onepass_compact_walk(
    program: &OnePassProgram,
    opts: &EmitContext,
    nslots: u32,
) -> TokenStream {
    let rt = &opts.runtime_path;
    let nslots_lit = Literal::usize_unsuffixed(nslots as usize);
    let tables = emit_onepass_tables(program, rt, opts.line_terminator, !opts.bytes);

    quote! {
        #tables

        #[inline]
        fn walk(
            bytes: &[u8],
            at: usize,
        ) -> ::core::option::Option<(usize, usize, [::core::option::Option<usize>; NSLOTS])> {
            let mut slots: [::core::option::Option<usize>; #nslots_lit] =
                [::core::option::Option::None; #nslots_lit];
            let (start, end) = #rt::onepass_find(&tables(), bytes, at, TERMINATOR, &mut slots)?;
            ::core::option::Option::Some((start, end, slots))
        }
    }
}

/// The captures-free twin of [`emit_onepass_compact_walk`], calling the
/// runtime's own boolean-only kernel instead of one that always tracks
/// capture slots. See [`emit_onepass_direct_walk_is_match`] for why this
/// exists as its own function.
fn emit_onepass_compact_walk_is_match(opts: &EmitContext) -> TokenStream {
    let rt = &opts.runtime_path;
    quote! {
        #[inline]
        fn walk_is_match(bytes: &[u8], at: usize) -> bool {
            #rt::onepass_is_match(&tables(), bytes, at, TERMINATOR)
        }
    }
}

/// The packed one-pass tables plus a `tables()` accessor over them.
///
/// `pub(super)` because [`super::reverse`] runs the identical machine as the
/// forward confirmation inside the span its backward walk found, in a nested
/// module of its own; a second copy of this packing could drift from the
/// layout [`crate::dfa::onepass::OnePassProgram::flat_arrays`] produces.
pub(super) fn emit_onepass_tables(
    program: &OnePassProgram,
    rt: &TokenStream,
    terminator: u8,
    utf8: bool,
) -> TokenStream {
    let terminator = Literal::u8_unsuffixed(terminator);
    let utf8 = if utf8 { quote!(true) } else { quote!(false) };
    let flat = program.flat_arrays();

    let pack_u32s = |values: &[u32]| {
        let mut bytes = Vec::with_capacity(values.len() * 4);
        for v in values {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        Literal::byte_string(&bytes)
    };

    let state_trans_off_len = Literal::usize_unsuffixed(flat.state_trans_off.len());
    let state_trans_off_bytes = pack_u32s(&flat.state_trans_off);
    let trans_len = Literal::usize_unsuffixed(flat.trans_lo.len());
    let trans_lo_bytes = Literal::byte_string(&flat.trans_lo);
    let trans_hi_bytes = Literal::byte_string(&flat.trans_hi);
    let trans_next_bytes = pack_u32s(&flat.trans_next);
    let trans_writes_off_bytes = pack_u32s(&flat.trans_writes_off);
    let trans_writes_len_bytes = pack_u32s(&flat.trans_writes_len);
    let states_len = Literal::usize_unsuffixed(flat.state_accept_off.len());
    let state_accept_off_bytes = pack_u32s(&flat.state_accept_off);
    let state_accept_len_bytes = pack_u32s(&flat.state_accept_len);
    let state_eoi_off_bytes = pack_u32s(&flat.state_eoi_off);
    let state_eoi_len_bytes = pack_u32s(&flat.state_eoi_len);
    let writes_len = Literal::usize_unsuffixed(flat.writes.len());
    let writes_bytes = pack_u32s(&flat.writes);
    let starts = program.starts.map(Literal::u32_suffixed);

    quote! {
        static STATE_TRANS_OFF: [u32; #state_trans_off_len] =
            #rt::onepass_decode_u32s(#state_trans_off_bytes);
        static TRANS_LO: [u8; #trans_len] = *#trans_lo_bytes;
        static TRANS_HI: [u8; #trans_len] = *#trans_hi_bytes;
        static TRANS_NEXT: [u32; #trans_len] = #rt::onepass_decode_u32s(#trans_next_bytes);
        static TRANS_WRITES_OFF: [u32; #trans_len] =
            #rt::onepass_decode_u32s(#trans_writes_off_bytes);
        static TRANS_WRITES_LEN: [u32; #trans_len] =
            #rt::onepass_decode_u32s(#trans_writes_len_bytes);
        static STATE_ACCEPT_OFF: [u32; #states_len] =
            #rt::onepass_decode_u32s(#state_accept_off_bytes);
        static STATE_ACCEPT_LEN: [u32; #states_len] =
            #rt::onepass_decode_u32s(#state_accept_len_bytes);
        static STATE_EOI_OFF: [u32; #states_len] =
            #rt::onepass_decode_u32s(#state_eoi_off_bytes);
        static STATE_EOI_LEN: [u32; #states_len] =
            #rt::onepass_decode_u32s(#state_eoi_len_bytes);
        static WRITES: [u32; #writes_len] = #rt::onepass_decode_u32s(#writes_bytes);
        const STARTS: [u32; 4] = [ #(#starts),* ];
        const TERMINATOR: u8 = #terminator;
        const TABLE_UTF8: bool = #utf8;

        #[inline]
        pub fn tables() -> #rt::OnePassTables<'static> {
            #rt::OnePassTables {
                state_trans_off: &STATE_TRANS_OFF,
                trans_lo: &TRANS_LO,
                trans_hi: &TRANS_HI,
                trans_next: &TRANS_NEXT,
                trans_writes_off: &TRANS_WRITES_OFF,
                trans_writes_len: &TRANS_WRITES_LEN,
                state_accept_off: &STATE_ACCEPT_OFF,
                state_accept_len: &STATE_ACCEPT_LEN,
                state_eoi_off: &STATE_EOI_OFF,
                state_eoi_len: &STATE_EOI_LEN,
                writes: &WRITES,
                starts: STARTS,
                utf8: TABLE_UTF8,
            }
        }
    }
}
