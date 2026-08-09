//! Assembly of the `next_start` skip function and the module items it needs,
//! including the backward prefix matcher for the reverse inner-literal path.

use std::{mem, slice};

use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

use crate::ast::{BoundaryKind, Node, SingleUnit};
use crate::char_class::{Builtin, CharClass, ClassItem};
use crate::dialect::Dialect;

use super::plan::{ELIGIBILITY_DENSITY_CEILING, run_density};
use super::*;

type AsciiClassPair = (Vec<(u8, u8)>, Vec<(u8, u8)>);

/// The authoritative fact for a stream built by merging several member streams
/// and taking the leftmost candidate any of them reports.
///
/// Folded from the members' own facts rather than invented: a merged stream
/// stops wherever *any* member stops, so its candidate density is the members'
/// summed density and its verification cost their summed cost. The previous
/// `scans.len() * 100` was a per-branch guess that drifted from what the
/// branches actually search for (P3: every plan consumes a fact the analysis
/// produced).
fn merged_stream_fact(scans: &[NextStart]) -> RequiredFact {
    let min_bytes = scans
        .iter()
        .map(|scan| match scan.required.content {
            RequiredContent::Literal { bytes } => bytes,
            RequiredContent::LiteralSet { min_bytes, .. } => min_bytes,
            _ => 1,
        })
        .min()
        .unwrap_or(1)
        .max(1);
    RequiredFact {
        content: RequiredContent::LiteralSet {
            alternatives: scans.len() as u32,
            min_bytes,
        },
        exactness: RequiredExactness::Superset,
        estimated_density: scans
            .iter()
            .map(|scan| scan.required.estimated_density)
            .fold(0, u32::saturating_add),
        verification_cost: scans
            .iter()
            .map(|scan| scan.required.verification_cost)
            .fold(0, u32::saturating_add),
        ..RequiredFact::UNFILTERED
    }
}

fn partitioned_literal_scan(
    rt: &TokenStream,
    static_name: &proc_macro2::Ident,
    local_name: &proc_macro2::Ident,
    literals: &[String],
    case_insensitive: bool,
) -> NextStart {
    let literal_tokens = literals.iter().map(|literal| Literal::string(literal));
    let min_bytes = literals.iter().map(String::len).min().unwrap_or(1) as u32;
    NextStart::new_hoisted(
        quote! {
            static #static_name: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
        },
        quote! {
            let #local_name = #static_name.get_or_init(|| {
                #rt::LiteralSet::new_dfa(&[ #( #literal_tokens ),* ], #case_insensitive)
            });
        },
        quote! { #local_name.find(bytes, start).map(|(found, _)| found) },
    )
    .via(
        SearchStrategy::Literals,
        RequiredFact {
            content: RequiredContent::LiteralSet {
                alternatives: literals.len() as u32,
                min_bytes,
            },
            folding: if case_insensitive {
                RequiredFolding::Ascii
            } else {
                RequiredFolding::Exact
            },
            exactness: RequiredExactness::Superset,
            estimated_density: best_literal_plan(literals, case_insensitive).density,
            verification_cost: min_bytes,
            ..RequiredFact::UNFILTERED
        },
    )
}

pub(super) fn relax_prefilter_atomicity(node: &Node) -> Node {
    match node {
        Node::SingleLoop {
            unit,
            min,
            max,
            kind,
        } => Node::SingleLoop {
            unit: unit.clone(),
            min: *min,
            max: *max,
            kind: if *kind == crate::ast::LoopKind::Atomic {
                crate::ast::LoopKind::Greedy
            } else {
                *kind
            },
        },
        Node::Loop {
            child,
            min,
            max,
            kind,
        } => Node::Loop {
            child: Box::new(relax_prefilter_atomicity(child)),
            min: *min,
            max: *max,
            kind: if *kind == crate::ast::LoopKind::Atomic {
                crate::ast::LoopKind::Greedy
            } else {
                *kind
            },
        },
        Node::Atomic(child) => relax_prefilter_atomicity(child),
        Node::Capture {
            number,
            name,
            child,
        } => Node::Capture {
            number: *number,
            name: name.clone(),
            child: Box::new(relax_prefilter_atomicity(child)),
        },
        Node::Concatenate(children) => {
            Node::Concatenate(children.iter().map(relax_prefilter_atomicity).collect())
        }
        Node::Alternate(branches) => {
            Node::Alternate(branches.iter().map(relax_prefilter_atomicity).collect())
        }
        _ => node.clone(),
    }
}

fn fixed_prefilter_width(node: &Node, bytes: bool) -> Option<usize> {
    // Candidate recovery subtracts bytes, not the number of matched scalars.
    usize::try_from(fixed_byte_width(node, bytes)?).ok()
}

fn fixed_offset_folded_needle(node: &Node, bytes: bool) -> Option<(usize, String)> {
    let Node::Concatenate(children) = node else {
        return None;
    };
    let mut offset = 0usize;
    for (index, child) in children.iter().enumerate() {
        if offset >= 4 {
            let mut chars = Vec::new();
            let mut folded = false;
            for suffix in &children[index..] {
                match suffix {
                    Node::One(c) if c.is_ascii() => chars.push(*c),
                    Node::Multi(s) if s.is_ascii() => chars.extend(s.chars()),
                    Node::Set(class) => {
                        let c = set_as_case_fold(class)?;
                        if !c.is_ascii() {
                            break;
                        }
                        chars.push(c);
                        folded = true;
                    }
                    _ => break,
                }
            }
            if chars.len() >= 4 && folded {
                return Some((offset, chars.into_iter().collect()));
            }
        }
        offset = offset.checked_add(fixed_prefilter_width(child, bytes)?)?;
    }
    None
}

fn fixed_offset_scan(em: &mut Emitter, node: &Node, rt: &TokenStream) -> Option<NextStart> {
    let (offset, needle) = fixed_offset_folded_needle(node, em.bytes)?;
    let cell = em.fresh("offset_prefilter");
    let finder = em.fresh("offset_finder");
    let needle_len = needle.len() as u32;
    // Price the actual scan needle with the same calibrated model as other literal candidates.
    let density = best_literal_plan(slice::from_ref(&needle), true).density;
    let needle = Literal::string(&needle);
    Some(
        NextStart::new_hoisted(
            quote! {
                static #cell: #rt::OnceLock<#rt::CiSubstring> = #rt::OnceLock::new();
            },
            quote! {
                let #finder = #cell.get_or_init(|| #rt::CiSubstring::new(#needle));
            },
            quote! {
                start.checked_add(#offset)
                    .and_then(|search_from| #finder.find(bytes, search_from))
                    .map(|hit| hit - #offset)
            },
        )
        .via(
            SearchStrategy::ReverseInner { precheck: false },
            RequiredFact {
                position: RequiredPosition::FixedOffset(offset as u32),
                content: RequiredContent::Literal { bytes: needle_len },
                folding: RequiredFolding::Ascii,
                exactness: RequiredExactness::Superset,
                preference: 0,
                direction: RequiredDirection::Forward,
                candidate_advance: CandidateAdvance::NextPosition,
                estimated_density: density,
                verification_distance: offset as u32,
                verification_cost: needle_len,
            },
        ),
    )
}

fn positional_parts<'a>(
    node: &'a Node,
    output: &mut Vec<&'a Node>,
    captures: &mut Vec<(u32, usize, usize)>,
) {
    match node {
        Node::Capture { number, child, .. } => {
            let start = output.len();
            positional_parts(child, output, captures);
            captures.push((*number, start, output.len()));
        }
        Node::Atomic(child) => positional_parts(child, output, captures),
        Node::Concatenate(children) => {
            for child in children {
                positional_parts(child, output, captures);
            }
        }
        _ => output.push(node),
    }
}

struct PositionalClassLiteral<'a> {
    unit: &'a SingleUnit,
    min: u32,
    max: u32,
    kind: crate::ast::LoopKind,
    literal: String,
    complete_literal_suffix: bool,
}

fn positional_class_literal_prefix(root: &Node) -> Option<PositionalClassLiteral<'_>> {
    let prefix = positional_class_literal_parts(root)?;
    let first = prefix.literal.chars().next()?;
    let class = crate::reduce::unit_to_class(prefix.unit);
    if !class_ascii_membership_exact(&class) || class.contains(first) {
        return None;
    }
    Some(prefix)
}

fn positional_class_literal_parts(root: &Node) -> Option<PositionalClassLiteral<'_>> {
    let mut nodes = Vec::new();
    positional_parts(root, &mut nodes, &mut Vec::new());
    let [
        Node::SingleLoop {
            unit,
            min,
            max,
            kind,
        },
        rest @ ..,
    ] = nodes.as_slice()
    else {
        return None;
    };
    let mut literal = String::new();
    let mut literal_nodes = 0;
    for node in rest {
        match node {
            Node::One(character) if character.is_ascii() => literal.push(*character),
            Node::Multi(text) if text.is_ascii() => literal.push_str(text),
            _ => break,
        }
        literal_nodes += 1;
    }
    if literal.is_empty() {
        return None;
    }
    Some(PositionalClassLiteral {
        unit,
        min: *min,
        max: *max,
        kind: *kind,
        literal,
        complete_literal_suffix: literal_nodes == rest.len(),
    })
}

/// A mandatory unbounded run followed by a literal that cannot occur in the run.
/// Captures remain in the verifier; peeling them only establishes required input.
pub(super) fn positional_class_literal(root: &Node) -> Option<(&SingleUnit, u32, String)> {
    let prefix = positional_class_literal_prefix(root)?;
    if prefix.min == 0
        || prefix.max != crate::ast::INFINITE
        || !matches!(
            prefix.kind,
            crate::ast::LoopKind::Greedy | crate::ast::LoopKind::Atomic
        )
    {
        return None;
    }
    Some((prefix.unit, prefix.min, prefix.literal))
}

/// An exact span scan when the disjoint marker is followed only by an ASCII run.
/// Each marker owns at most one maximal prefix, so failed suffixes never restart
/// a verifier at every position inside that prefix.
struct PositionalClassSpanPlan<'a> {
    first: &'a SingleUnit,
    first_min: u32,
    tail_min: u32,
    literal: String,
    nodes: Vec<&'a Node>,
    captures: Vec<(u32, usize, usize)>,
    tail: CharClass,
    tail_ranges: Vec<(u8, u8)>,
}

fn positional_class_span_plan<'a>(
    root: &'a Node,
    opts: &EmitContext,
) -> Option<PositionalClassSpanPlan<'a>> {
    if !opts.heuristics || opts.bytes || opts.right_to_left {
        return None;
    }
    let (first, first_min, literal) = positional_class_literal(root)?;
    let mut nodes = Vec::new();
    let mut captures = Vec::new();
    positional_parts(root, &mut nodes, &mut captures);
    let Node::SingleLoop {
        unit: tail,
        min: tail_min,
        max: crate::ast::INFINITE,
        kind: crate::ast::LoopKind::Greedy | crate::ast::LoopKind::Atomic,
    } = nodes.last()?
    else {
        return None;
    };
    if *tail_min == 0 || nodes.len() < 3 {
        return None;
    }
    let tail = crate::reduce::unit_to_class(tail);
    let (tail_ranges, include_high) = class_run_ranges(&tail)?;
    if include_high {
        return None;
    }
    if !nodes[1..nodes.len() - 1].iter().all(|node| match node {
        Node::One(character) => character.is_ascii(),
        Node::Multi(text) => text.is_ascii(),
        _ => false,
    }) {
        return None;
    }
    let tail_min = *tail_min;
    Some(PositionalClassSpanPlan {
        first,
        first_min,
        tail_min,
        literal,
        nodes,
        captures,
        tail,
        tail_ranges,
    })
}

pub(super) fn has_positional_class_span(root: &Node, opts: &EmitContext) -> bool {
    positional_class_span_plan(root, opts).is_some()
}

pub(super) fn positional_class_span(root: &Node, opts: &EmitContext) -> Option<TokenStream> {
    let PositionalClassSpanPlan {
        first,
        first_min,
        tail_min,
        literal,
        nodes,
        captures,
        tail,
        tail_ranges,
    } = positional_class_span_plan(root, opts)?;
    let mut offsets = vec![quote! { start }, quote! { marker_at }];
    let mut literal_len = 0usize;
    for node in &nodes[1..nodes.len() - 1] {
        literal_len += match node {
            Node::One(character) if character.is_ascii() => 1,
            Node::Multi(text) if text.is_ascii() => text.len(),
            _ => return None,
        };
        offsets.push(quote! { marker_at + #literal_len });
    }
    offsets.push(quote! { end });
    let rt = &opts.runtime_path;
    let class = crate::reduce::unit_to_class(first);
    let stop_ranges = ascii_member_ranges(|byte| !class.contains(byte as char));
    let ranges = |ranges: &[(u8, u8)]| {
        ranges
            .iter()
            .map(|&(lo, hi)| {
                let lo = Literal::u8_unsuffixed(lo);
                let hi = Literal::u8_unsuffixed(hi);
                quote! { (#lo, #hi) }
            })
            .collect::<Vec<_>>()
    };
    let stop_ranges = ranges(&stop_ranges);
    let tail_ranges = ranges(&tail_ranges);
    let tail_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(tail.contains(byte as char)) << byte)
    });
    let tail_mask = Literal::u128_suffixed(tail_mask);
    let first_mask = (0u8..=127).fold(0u128, |mask, byte| {
        mask | (u128::from(class.contains(byte as char)) << byte)
    });
    let first_mask = Literal::u128_suffixed(first_mask);
    let ascii_first = class_matches_no_non_ascii(&class);
    let count_prefix = opts.semantic_profile.dialect == Dialect::Rust
        && opts.forced_backend.is_none()
        && opts.forced_operation.is_none()
        && !ascii_first
        && first_min == 1
        && tail_min == 1
        && literal.len() >= 4
        && literal.as_bytes()[0].is_ascii_punctuation();
    let (literal_defs, literal_prep, find_literal) = if let [byte] = literal.as_bytes() {
        let byte = Literal::u8_unsuffixed(*byte);
        (
            quote! {},
            quote! {},
            quote! { #rt::find_byte_set(bytes, at, &[#byte])? },
        )
    } else {
        let needle = Literal::byte_string(literal.as_bytes());
        let find = if count_prefix {
            let first = Literal::u8_unsuffixed(literal.as_bytes()[0]);
            let lead = Literal::u8_unsuffixed(literal.as_bytes()[1]);
            quote! {
                if SPAN && !START && bytes.len() > 256
                    && (bytes[0] == #lead || bytes[0] == bytes[1])
                {
                    finder.find_with_byte_probe(bytes, at, #first, 0)?
                } else {
                    finder.find(bytes, at)?
                }
            }
        } else {
            quote! { finder.find(bytes, at)? }
        };
        (
            quote! {
                static POSITIONAL_MARKER: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
            },
            quote! {
                let finder = POSITIONAL_MARKER.get_or_init(|| #rt::Substring::new(#needle));
            },
            find,
        )
    };
    let reconstruct = if class_matches_no_non_ascii(&class) {
        quote! {
            let start = stops.rfind(bytes, from, marker_at).map_or(from, |stop| stop + 1);
            let enough = marker_at - start >= #first_min as usize;
        }
    } else {
        let em = Emitter::new(rt.clone(), Dir::Forward, opts.capture_count as usize + 1);
        let test = em.class_test(&class, &quote! { character });
        quote! {
            let mut start = marker_at;
            let mut count = 0usize;
            loop {
                let ascii_start = stops.rfind(bytes, from, start).map_or(from, |stop| stop + 1);
                count += start - ascii_start;
                start = ascii_start;
                if start == from {
                    break;
                }
                let previous = #rt::prev_char_boundary(bytes, start);
                let (character, _) = #rt::decode_char(bytes, previous);
                if !(#test) {
                    break;
                }
                start = previous;
                count += 1;
            }
            let enough = count >= #first_min as usize;
        }
    };
    let layout = CaptureLayout::new(opts.capture_count as usize + 1);
    let whole = layout
        .user_slot(0)
        .expect("every published capture layout contains the whole match");
    let assignments = captures
        .iter()
        .map(|&(number, first, last)| {
            let slot = layout
                .user_slot(number)
                .expect("positional captures belong to the published capture layout");
            let first = &offsets[first];
            let last = &offsets[last];
            quote! { caps[#slot] = ::core::option::Option::Some((#first, #last)); }
        })
        .collect::<Vec<_>>();
    Some(quote! {
        #literal_defs
        #[inline]
        fn positional_bounds<const SPAN: bool, const START: bool>(
            bytes: &[u8],
            from: usize,
        ) -> ::core::option::Option<(usize, usize, usize)> {
            assert!(from <= bytes.len(), "search start past the end of the haystack");
            #literal_prep
            static POSITIONAL_STOPS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            static POSITIONAL_TAIL: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            let mut at = from;
            let mut tail_end = 0usize;
            loop {
                let marker_at = #find_literal;
                let tail_at = marker_at + #literal_len;
                if bytes.get(tail_at).is_some_and(|&byte| {
                    byte < 128 && (#tail_mask >> byte) & 1 != 0
                }) {
                    // An existence query needs only the required adjacent
                    // members, not the maximal span that Find must publish.
                    if !SPAN && #ascii_first && #first_min == 1 && #tail_min == 1 {
                        if marker_at > from && bytes.get(marker_at - 1).is_some_and(|&byte| {
                            byte < 128 && (#first_mask >> byte) & 1 != 0
                        }) {
                            return ::core::option::Option::Some((marker_at - 1, marker_at, tail_at + 1));
                        }
                        at = marker_at + 1;
                        continue;
                    }
                    let (start, enough) = if !START && #ascii_first && #first_min == 1 {
                        (marker_at.saturating_sub(1), marker_at > from
                            && bytes[marker_at - 1] < 128
                            && (#first_mask >> bytes[marker_at - 1]) & 1 != 0)
                    } else {
                        let stops = POSITIONAL_STOPS.get_or_init(|| {
                            #rt::RangeScanner::new(&[#(#stop_ranges),*], true)
                        });
                        #reconstruct
                        (start, enough)
                    };
                    if enough {
                        let tail = POSITIONAL_TAIL.get_or_init(|| {
                            #rt::RangeScanner::new(&[#(#tail_ranges),*], false)
                        });
                        if tail_at >= tail_end {
                            tail_end = tail.find_complement(bytes, tail_at).unwrap_or(bytes.len());
                        }
                        let end = tail_end;
                        if end - tail_at >= #tail_min as usize {
                            return ::core::option::Option::Some((start, marker_at, end));
                        }
                    }
                }
                at = marker_at + 1;
            }
        }

        #[inline]
        fn positional_find_span(
            bytes: &[u8],
            from: usize,
        ) -> ::core::option::Option<(usize, usize)> {
            positional_bounds::<true, true>(bytes, from).map(|(start, _, end)| (start, end))
        }

        #[inline]
        fn positional_contains(bytes: &[u8], from: usize) -> bool {
            positional_bounds::<false, false>(bytes, from).is_some()
        }

        #[inline]
        fn positional_count(bytes: &[u8]) -> usize {
            let mut count = 0usize;
            let mut from = 0usize;
            while let ::core::option::Option::Some((_, _, end)) =
                positional_bounds::<true, false>(bytes, from)
            {
                count += 1;
                if end == bytes.len() {
                    break;
                }
                from = end;
            }
            count
        }

        #[inline]
        fn positional_find_captures(
            bytes: &[u8],
            from: usize,
        ) -> ::core::option::Option<(usize, usize, Caps)> {
            let (start, marker_at, end) = positional_bounds::<true, true>(bytes, from)?;
            let mut caps: Caps = [::core::option::Option::None; NCAPS];
            caps[#whole] = ::core::option::Option::Some((start, end));
            #(#assignments)*
            ::core::option::Option::Some((start, end, caps))
        }
    })
}

pub(super) fn positional_class_literal_scan(
    em: &mut Emitter,
    root: &Node,
    rt: &TokenStream,
) -> Option<NextStart> {
    let (unit, min, literal) = positional_class_literal(root)?;
    Some(emit_positional_class_literal_scan(
        em, unit, min, None, literal, rt,
    ))
}

pub(super) fn bounded_overlapping_literal_scan(
    em: &Emitter,
    root: &Node,
    rt: &TokenStream,
) -> Option<NextStart> {
    if !matches!(em.dir, Dir::Forward) || em.bytes {
        return None;
    }
    let prefix = positional_class_literal_parts(root)?;
    let class = crate::reduce::unit_to_class(prefix.unit);
    if prefix.max == crate::ast::INFINITE
        || prefix.min > prefix.max
        || prefix.kind != crate::ast::LoopKind::Greedy
        || !prefix.complete_literal_suffix
        || prefix.literal.len() != 1
        || class_matches_no_non_ascii(&class)
        || !class.contains(prefix.literal.as_bytes()[0] as char)
    {
        return None;
    }
    let marker = Literal::u8_suffixed(prefix.literal.as_bytes()[0]);
    let max = Literal::usize_unsuffixed(prefix.max as usize);
    let max_bytes = Literal::usize_unsuffixed((prefix.max as usize).saturating_mul(4));
    Some(
        NextStart::plain_body(quote! {
            let literal_at = #rt::find_byte_set(bytes, start, &[#marker])?;
            if literal_at - start <= #max {
                return ::core::option::Option::Some(start);
            }
            let floor = literal_at.saturating_sub(#max);
            if bytes[floor..literal_at].is_ascii() {
                return ::core::option::Option::Some(floor);
            }
            let mut floor = start.max(literal_at.saturating_sub(#max_bytes));
            while floor < literal_at && bytes[floor] & 0xC0 == 0x80 {
                floor += 1;
            }
            ::core::option::Option::Some(floor)
        })
        .via(
            SearchStrategy::ReverseInner { precheck: false },
            RequiredFact {
                position: RequiredPosition::VariableOffset,
                content: RequiredContent::Literal { bytes: 1 },
                exactness: RequiredExactness::Superset,
                estimated_density: best_literal_plan(slice::from_ref(&prefix.literal), false)
                    .density,
                verification_cost: 1,
                ..RequiredFact::UNFILTERED
            },
        ),
    )
}

pub(super) fn bounded_positional_class_literal_scan(
    em: &mut Emitter,
    root: &Node,
    rt: &TokenStream,
) -> Option<NextStart> {
    if !matches!(em.dir, Dir::Forward) {
        return None;
    }
    let prefix = positional_class_literal_prefix(root)?;
    if prefix.max == crate::ast::INFINITE
        || prefix.min > prefix.max
        || !prefix.complete_literal_suffix
        || !class_matches_no_non_ascii(&crate::reduce::unit_to_class(prefix.unit))
    {
        return None;
    }
    Some(emit_positional_class_literal_scan(
        em,
        prefix.unit,
        prefix.min,
        Some(prefix.max),
        prefix.literal,
        rt,
    ))
}

pub(super) fn bounded_boundary_failed_start_skip(
    root: &Node,
    rt: &TokenStream,
) -> Option<TokenStream> {
    fn peel(node: &Node) -> &Node {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => peel(child),
            _ => node,
        }
    }

    let Node::Concatenate(nodes) = peel(root) else {
        return None;
    };
    let [body, Node::Boundary(BoundaryKind::Boundary)] = nodes.as_slice() else {
        return None;
    };
    let Node::SingleLoop {
        unit,
        min,
        max,
        kind: crate::ast::LoopKind::Greedy | crate::ast::LoopKind::Atomic,
    } = peel(body)
    else {
        return None;
    };
    let class = crate::reduce::unit_to_class(unit);
    if *min == 0 || *max == crate::ast::INFINITE || !class.negated || class.has_ops() {
        return None;
    }
    let rejected = (0u8..=127)
        .filter(|&byte| !class.contains(char::from(byte)))
        .fold(0u128, |mask, byte| mask | (1u128 << byte));
    if rejected == 0 {
        return None;
    }
    let rejected = Literal::u128_unsuffixed(rejected);
    let ranges = |word: bool| {
        ascii_member_ranges(|byte| (byte.is_ascii_alphanumeric() || byte == b'_') == word)
            .into_iter()
            .map(|(low, high)| {
                let low = Literal::u8_unsuffixed(low);
                let high = Literal::u8_unsuffixed(high);
                quote! { (#low, #high) }
            })
            .collect::<Vec<_>>()
    };
    let word_ranges = ranges(true);
    let nonword_ranges = ranges(false);
    let max = Literal::u32_unsuffixed(*max);
    Some(quote! { {
        #[inline(never)]
        fn skip_failed_boundary(bytes: &[u8], start: usize) -> usize {
            const REJECTED_STARTS: #rt::ByteClass = #rt::ByteClass::new(#rejected, 0);
            static WORD_CANDIDATES: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            static NONWORD_CANDIDATES: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            let mut rejected_end = start;
            while rejected_end < bytes.len() && REJECTED_STARTS.contains(bytes[rejected_end]) {
                rejected_end += 1;
            }
            if rejected_end != start {
                return rejected_end;
            }
            let (character, width) = #rt::decode_char(bytes, start);
            let word = #rt::is_word_char(character);
            let candidates = if word {
                NONWORD_CANDIDATES.get_or_init(|| {
                    #rt::RangeScanner::new(&[#(#nonword_ranges),*], true)
                })
            } else {
                WORD_CANDIDATES.get_or_init(|| {
                    #rt::RangeScanner::new(&[#(#word_ranges),*], true)
                })
            };
            let mut end = start + width;
            loop {
                let Some(at) = candidates.find(bytes, end) else {
                    if !word {
                        return bytes.len();
                    }
                    end = bytes.len();
                    break;
                };
                let (character, width) = #rt::decode_char(bytes, at);
                if #rt::is_word_char(character) != word {
                    end = at;
                    break;
                }
                end = at + width;
            }
            // A bounded match must start within max scalars of its next boundary.
            for _ in 0..#max {
                if end <= start {
                    break;
                }
                end = #rt::prev_char_boundary(bytes, end);
            }
            end
        }
        skip_failed_boundary
    } })
}

pub(super) fn unbounded_ascii_literal_scan(
    em: &Emitter,
    root: &Node,
    rt: &TokenStream,
) -> Option<NextStart> {
    if !matches!(em.dir, Dir::Forward) {
        return None;
    }
    let prefix = positional_class_literal_prefix(root)?;
    if prefix.min != 1
        || prefix.max != crate::ast::INFINITE
        || !matches!(
            prefix.kind,
            crate::ast::LoopKind::Greedy | crate::ast::LoopKind::Atomic
        )
        || !prefix.complete_literal_suffix
        || prefix.literal.len() != 1
        || !class_matches_no_non_ascii(&crate::reduce::unit_to_class(prefix.unit))
    {
        return None;
    }
    let test = em.unit_test(prefix.unit, &quote! { ch });
    let marker = Literal::u8_unsuffixed(prefix.literal.as_bytes()[0]);
    Some(
        NextStart::plain_body(quote! {
            // Keep nearby starts cheap before probing a sparse mandatory marker.
            for offset in 0..2 {
                let pos = start.checked_add(offset)?;
                let ch = *bytes.get(pos)? as char;
                if #test {
                    return ::core::option::Option::Some(pos);
                }
            }
            let mut at = start + 2;
            loop {
                let literal_at = #rt::find_byte_set(bytes, at, &[#marker])?;
                let mut pos = literal_at;
                while pos > at {
                    let ch = bytes[pos - 1] as char;
                    if !(#test) {
                        break;
                    }
                    pos -= 1;
                }
                if pos < literal_at {
                    return ::core::option::Option::Some(pos);
                }
                at = literal_at + 1;
            }
        })
        .via(
            SearchStrategy::ReverseInner { precheck: false },
            RequiredFact {
                position: RequiredPosition::VariableOffset,
                content: RequiredContent::Literal { bytes: 1 },
                exactness: RequiredExactness::Superset,
                estimated_density: best_literal_plan(slice::from_ref(&prefix.literal), false)
                    .density,
                verification_cost: 1,
                ..RequiredFact::UNFILTERED
            },
        ),
    )
}

fn emit_positional_class_literal_scan(
    em: &mut Emitter,
    unit: &SingleUnit,
    min: u32,
    max: Option<u32>,
    literal: String,
    rt: &TokenStream,
) -> NextStart {
    let cell = em.fresh("positional_literal");
    let finder = em.fresh("positional_finder");
    let stops = em.fresh("positional_stops");
    let scanner = em.fresh("positional_scanner");
    let bytes_len = literal.len() as u32;
    let density = best_literal_plan(slice::from_ref(&literal), false).density;
    let class = crate::reduce::unit_to_class(unit);
    // An accepted marker follows a member, whose last byte is an ASCII member
    // or, for a wider member, a byte at or above `0x80`. Scanning for that pair
    // passes over markers that no run precedes without walking back from each.
    let pair = (min >= 1)
        .then(|| {
            (
                ascii_member_ranges(|byte| class.contains(byte as char)),
                !class_matches_no_non_ascii(&class),
            )
        })
        .filter(|(ranges, high)| !ranges.is_empty() || *high);
    let defer_pair = max.is_some() && literal.len() == 1 && pair.is_some();
    let (mut defs, mut prep, mut find, verify, mut retry) = if let Some((ranges, high)) = pair {
        let pair_cell = em.fresh("positional_pair");
        let pair_scanner = em.fresh("positional_pair_scanner");
        let marker_cell = em.fresh("positional_marker");
        let marker = em.fresh("positional_marker_scanner");
        let ranges = ranges.iter().map(|&(lo, hi)| {
            let lo = Literal::u8_unsuffixed(lo);
            let hi = Literal::u8_unsuffixed(hi);
            quote! { (#lo, #hi) }
        });
        let first = Literal::u8_unsuffixed(literal.as_bytes()[0]);
        let verify = (literal.len() > 1).then(|| {
            let needle = Literal::byte_string(literal.as_bytes());
            quote! {
                if !bytes[literal_at..].starts_with(#needle) {
                    at = literal_at;
                    continue;
                }
            }
        });
        (
            quote! {
                static #pair_cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                static #marker_cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
            },
            quote! {
                let #pair_scanner = #pair_cell
                    .get_or_init(|| #rt::RangeScanner::new(&[#(#ranges),*], #high));
                let #marker = #marker_cell
                    .get_or_init(|| #rt::RangeScanner::new(&[(#first, #first)], false));
            },
            quote! { #pair_scanner.find_pair(#marker, bytes, at)? + 1 },
            verify,
            // The pair starts one byte before its marker, so this finds markers
            // from `literal_at + 1` on.
            quote! { literal_at },
        )
    } else if let [byte] = literal.as_bytes() {
        let byte = Literal::u8_unsuffixed(*byte);
        (
            quote! {},
            quote! {},
            quote! { #rt::find_byte_set(bytes, at, &[#byte])? },
            None,
            quote! { literal_at + 1 },
        )
    } else {
        let needle = Literal::byte_string(literal.as_bytes());
        (
            quote! { static #cell: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new(); },
            quote! { let #finder = #cell.get_or_init(|| #rt::Substring::new(#needle)); },
            quote! { #finder.find(bytes, at)? },
            None,
            quote! { literal_at + 1 },
        )
    };
    // Probe sparse markers cheaply, retaining the pair filter for dense misses.
    let marker_misses = defer_pair.then(|| {
        let pair_prep = mem::take(&mut prep);
        let pair_find = mem::take(&mut find);
        let byte = Literal::u8_unsuffixed(literal.as_bytes()[0]);
        prep = quote! {};
        find = quote! {
            if marker_misses < 4 {
                #rt::find_byte_set(bytes, at, &[#byte])?
            } else {
                #pair_prep
                #pair_find
            }
        };
        retry = quote! { literal_at + 1 };
        quote! { let mut marker_misses = 0usize; }
    });
    let rejected_marker = defer_pair.then(|| quote! { marker_misses += 1; });
    let reconstruct = if let Some(max) = max {
        let test = em.unit_test(unit, &quote! { ch });
        // A disjoint marker cannot lie inside a later prefix. Recover only the
        // bounded suffix of its ASCII run, retaining this marker on a retry.
        quote! {
            let floor = start.max(literal_at.saturating_sub(#max as usize));
            let mut pos = literal_at;
            while pos > floor {
                let ch = bytes[pos - 1] as char;
                if !(#test) {
                    break;
                }
                pos -= 1;
            }
            let enough = literal_at - pos >= #min as usize;
        }
    } else if let Some((_, include_high)) = class_run_ranges(&class) {
        let ranges = ascii_member_ranges(|byte| !class.contains(byte as char));
        let ranges = ranges.iter().map(|&(lo, hi)| {
            let lo = Literal::u8_unsuffixed(lo);
            let hi = Literal::u8_unsuffixed(hi);
            quote! { (#lo, #hi) }
        });
        let stop_high = !include_high;
        defs.extend(quote! {
            static #stops: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
        });
        prep.extend(quote! {
            let #scanner = #stops.get_or_init(|| #rt::RangeScanner::new(
                &[#(#ranges),*], #stop_high
            ));
        });
        // With high-byte members this length is only an upper bound on scalar
        // count. The original matcher still verifies the minimum and captures.
        quote! {
            let pos = #scanner.rfind(bytes, start, literal_at).map_or(start, |stop| stop + 1);
            let enough = literal_at - pos >= #min as usize;
        }
    } else {
        let previous = em.prev_start_of(&quote! { pos }, true);
        let read = em.read_char(&quote! { previous });
        let test = em.unit_test(unit, &quote! { ch });
        quote! {
            let mut pos = literal_at;
            let mut count = 0usize;
            while pos > start {
                let previous = #previous;
                #read
                if !(#test) {
                    break;
                }
                pos = previous;
                count += 1;
            }
            let enough = count >= #min as usize;
        }
    };
    let body = quote! {
        let mut at = start;
        #marker_misses
        loop {
            let literal_at = #find;
            #verify
            #reconstruct
            if enough {
                return ::core::option::Option::Some(pos);
            }
            #rejected_marker
            at = #retry;
        }
    };
    // Rejected markers walk back fewer than `min` members, and an accepted one
    // walks back only over bytes before its marker, which the match found from
    // there then passes. So a count calling this once per match stays linear.
    NextStart::new_hoisted(defs, prep, body.clone())
        .via(
            SearchStrategy::ReverseInner { precheck: false },
            RequiredFact {
                position: RequiredPosition::VariableOffset,
                content: RequiredContent::Literal { bytes: bytes_len },
                exactness: RequiredExactness::Superset,
                estimated_density: density,
                verification_cost: bytes_len,
                ..RequiredFact::UNFILTERED
            },
        )
        .with_count_body(Some(body))
}

fn partitioned_short_fixed_scan(
    rt: &TokenStream,
    short: &[Node],
    inner: &[Node],
) -> Option<(NextStart, Vec<Node>)> {
    let probe = |needle: &str, folded: bool| {
        needle
            .bytes()
            .enumerate()
            .min_by_key(|(_, byte)| {
                if folded {
                    byte_rank(byte.to_ascii_lowercase()).min(byte_rank(byte.to_ascii_uppercase()))
                } else {
                    byte_rank(*byte)
                }
            })
            .map(|(index, _)| index)
    };
    let mut short_exact = Vec::new();
    let mut short_folded = Vec::new();
    for branch in short {
        for (characters, folded) in extract_lit_variants(branch)? {
            let needle = characters.into_iter().collect::<String>();
            let [byte] = needle.as_bytes() else {
                return None;
            };
            let literals = if folded {
                &mut short_folded
            } else {
                &mut short_exact
            };
            if !literals.contains(byte) {
                literals.push(*byte);
            }
        }
    }
    if short_exact.is_empty() && short_folded.is_empty() {
        return None;
    }

    let mut literals = Vec::<(String, usize, usize)>::new();
    let mut fixed_count = 0usize;
    let mut remaining = Vec::new();
    for branch in inner {
        if let Some((offset, needle)) = fixed_offset_folded_needle(branch, true) {
            let descriptor = (needle.clone(), offset, probe(&needle, true)?);
            if !literals.contains(&descriptor) {
                literals.push(descriptor);
            }
            fixed_count += 1;
        } else {
            remaining.push(branch.clone());
        }
    }
    if fixed_count == 0 {
        return None;
    }

    let needles = literals
        .iter()
        .map(|(needle, _, _)| Literal::string(needle));
    let offsets = literals.iter().map(|(_, offset, _)| offset);
    let probes = literals.iter().map(|(_, _, probe)| probe);
    let exact = Literal::byte_string(&short_exact);
    let folded = Literal::byte_string(&short_folded);
    let alternatives = short_exact.len() + short_folded.len() + literals.len();
    let min_bytes = 1;
    let density = literals
        .iter()
        .map(|(needle, _, _)| best_literal_plan(slice::from_ref(needle), true).density)
        .fold(0, u32::saturating_add);
    Some((
        NextStart::new_hoisted(
            quote! {
                static PARTITIONED_SHORT_INNER: #rt::OnceLock<#rt::PartitionedCandidateSet> =
                    #rt::OnceLock::new();
            },
            quote! {
                let partitioned_short_inner = PARTITIONED_SHORT_INNER.get_or_init(|| {
                    #rt::PartitionedCandidateSet::new(
                        #exact,
                        #folded,
                        &[#((#needles, #offsets, #probes)),*],
                    )
                });
            },
            quote! { partitioned_short_inner.find(bytes, start) },
        )
        .via(
            SearchStrategy::Literals,
            RequiredFact {
                content: RequiredContent::LiteralSet {
                    alternatives: alternatives as u32,
                    min_bytes,
                },
                folding: RequiredFolding::Ascii,
                exactness: RequiredExactness::Superset,
                estimated_density: density,
                verification_cost: min_bytes,
                ..RequiredFact::UNFILTERED
            },
        ),
        remaining,
    ))
}

/// Build module-level definitions and `next_start`, adding a backward prefix
/// matcher when the reverse inner-literal optimization applies.
fn plain_literal_suffix(node: &Node) -> Option<(usize, Node)> {
    match node {
        Node::One(c) => Some((c.len_utf8(), Node::Empty)),
        Node::Multi(s) => Some((s.len(), Node::Empty)),
        Node::Concatenate(children) => {
            let mut bytes = 0;
            let mut split = 0;
            for child in children {
                match child {
                    Node::One(c) => bytes += c.len_utf8(),
                    Node::Multi(s) => bytes += s.len(),
                    _ => break,
                }
                split += 1;
            }
            (split > 0).then(|| (bytes, Node::concat(children[split..].to_vec())))
        }
        _ => None,
    }
}

fn fixed_ascii_tail(node: &Node) -> Option<(usize, SingleUnit)> {
    match node {
        Node::One(c) if c.is_ascii() => Some((1, SingleUnit::One(*c))),
        Node::Multi(s) if s.is_ascii() => Some((s.len(), SingleUnit::One(s.chars().next_back()?))),
        Node::Set(class) if class.ops.is_empty() && !class_can_match_non_ascii(class) => {
            Some((1, SingleUnit::Set(class.clone())))
        }
        Node::SingleLoop { unit, min, max, .. } if min == max && *min > 0 => match unit {
            SingleUnit::One(c) if c.is_ascii() => Some((*min as usize, unit.clone())),
            SingleUnit::Set(class) if class.ops.is_empty() && !class_can_match_non_ascii(class) => {
                Some((*min as usize, unit.clone()))
            }
            _ => None,
        },
        Node::Loop {
            child, min, max, ..
        } if min == max && *min > 0 => {
            let (width, tail) = fixed_ascii_tail(child)?;
            Some((width.checked_mul(*min as usize)?, tail))
        }
        Node::Concatenate(children) => {
            let mut width = 0usize;
            let mut tail = None;
            for child in children {
                let (child_width, child_tail) = fixed_ascii_tail(child)?;
                width = width.checked_add(child_width)?;
                tail = Some(child_tail);
            }
            Some((width, tail?))
        }
        Node::Atomic(child) | Node::Capture { child, .. } => fixed_ascii_tail(child),
        _ => None,
    }
}

fn aligned_literals_compatible(a: &[u8], a_probe: usize, b: &[u8], b_probe: usize) -> bool {
    let origin = a_probe.max(b_probe);
    let a_start = origin - a_probe;
    let b_start = origin - b_probe;
    let overlap_start = a_start.max(b_start);
    let overlap_end = (a_start + a.len()).min(b_start + b.len());
    (overlap_start..overlap_end).all(|position| a[position - a_start] == b[position - b_start])
}

pub(super) fn leading_ascii_class_pair(root: &Node) -> Option<AsciiClassPair> {
    let body = match root {
        Node::Loop { child, min, .. } if *min > 0 => child.as_ref(),
        Node::Atomic(child) | Node::Capture { child, .. } => child.as_ref(),
        _ => root,
    };
    let Node::Concatenate(children) = body else {
        return None;
    };
    let [Node::Set(first), second, ..] = children.as_slice() else {
        return None;
    };
    let unit = match second {
        Node::SingleLoop { unit, min, .. } if *min > 0 => unit,
        _ => return None,
    };
    let SingleUnit::Set(second_class) = unit else {
        return None;
    };
    let (first_ranges, first_high) = class_run_ranges(first)?;
    let (second_ranges, second_high) = class_run_ranges(second_class)?;
    (!first_high && !second_high).then_some((first_ranges, second_ranges))
}

/// One branch of a wide alternation, reduced to something a shared candidate
/// scan can look for: a literal the branch must contain, where that literal sits
/// relative to the branch's own start, and what the branch asserts there.
///
/// This is what makes a single traversal possible. A per-branch stream has to
/// search for its own literal and so costs its own pass; a branch that reports
/// *where its start is* relative to a literal can instead ride one scan with
/// every other branch and recover its start by subtraction.
#[derive(Clone, Debug)]
struct BranchCandidate {
    /// The alternative literals, any of which the branch may contain at `lead`.
    literals: Vec<String>,
    /// Fixed bytes from the branch's start -- or from the end of its leading
    /// variable-width run, when it has one -- to the literal.
    lead: u32,
    case_insensitive: bool,
    /// The branch begins with `\b` on a byte that must be an ASCII word byte.
    word_start: bool,
    /// The byte ranges of the branch's leading variable-width run, if any.
    back: Vec<(u8, u8)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AlternationCandidateDecline {
    NotWideAlternation,
    UnsupportedBranch,
    NeedleLimit,
}

impl AlternationCandidateDecline {
    pub(super) const fn backend_decline(self) -> BackendDecline {
        BackendDecline::Other(match self {
            Self::NotWideAlternation => "branch candidates require at least 16 top-level branches",
            Self::UnsupportedBranch => "a branch has no sound recoverable required needle",
            Self::NeedleLimit => "branch candidate needle count is outside 1..=512",
        })
    }
}

#[derive(Clone, Debug)]
pub(super) struct AlternationCandidatePlan {
    candidates: Vec<BranchCandidate>,
    required: RequiredFact,
    descriptor_bytes: u32,
    direct_count_eligible: bool,
}

impl AlternationCandidatePlan {
    pub(super) fn analyze(bytes: bool, root: &Node) -> Result<Self, AlternationCandidateDecline> {
        const MIN_BRANCHES: usize = 16;
        const MAX_NEEDLES: usize = 512;

        let Node::Alternate(branches) = root else {
            return Err(AlternationCandidateDecline::NotWideAlternation);
        };
        if branches.len() < MIN_BRANCHES {
            return Err(AlternationCandidateDecline::NotWideAlternation);
        }
        let candidates = branches
            .iter()
            .map(|branch| branch_candidate(bytes, branch))
            .collect::<Option<Vec<_>>>()
            .ok_or(AlternationCandidateDecline::UnsupportedBranch)?;
        let total = candidates
            .iter()
            .map(|candidate| candidate.literals.len())
            .sum::<usize>();
        if !(1..=MAX_NEEDLES).contains(&total) {
            return Err(AlternationCandidateDecline::NeedleLimit);
        }
        let all_literals = candidates
            .iter()
            .flat_map(|candidate| candidate.literals.iter().cloned())
            .collect::<Vec<_>>();
        let case_insensitive = candidates
            .iter()
            .any(|candidate| candidate.case_insensitive);
        let min_bytes = all_literals
            .iter()
            .map(String::len)
            .min()
            .unwrap_or(1)
            .max(1) as u32;
        let estimated_density = candidates
            .iter()
            .map(|candidate| {
                let width = candidate
                    .literals
                    .iter()
                    .map(String::len)
                    .min()
                    .unwrap_or(1)
                    .min(4) as u32;
                run_density(
                    best_literal_plan(&candidate.literals, candidate.case_insensitive).density,
                    width,
                )
            })
            .fold(0, u32::saturating_add);
        let direct_count_eligible = density_eligible(estimated_density);
        let density = estimated_density.min(ELIGIBILITY_DENSITY_CEILING - 1);
        let branch_count = u32::try_from(branches.len()).unwrap_or(u32::MAX);
        let needle_count = u32::try_from(total).unwrap_or(u32::MAX);
        let literal_bytes = all_literals.iter().map(String::len).sum::<usize>();
        let recovery_bytes = candidates
            .iter()
            .map(|candidate| candidate.back.len().saturating_mul(2))
            .sum::<usize>();
        let groups = total.div_ceil(8).min(4);
        let table_bytes = groups.saturating_mul(2 * 4 * 16);
        let descriptor_bytes = u32::try_from(
            literal_bytes
                .saturating_add(recovery_bytes)
                .saturating_add(table_bytes)
                .saturating_add(total.saturating_mul(28)),
        )
        .unwrap_or(u32::MAX);
        let generated_units = branch_count
            .saturating_add(needle_count)
            .saturating_add(u32::try_from(recovery_bytes / 2).unwrap_or(u32::MAX));
        Ok(Self {
            candidates,
            required: RequiredFact {
                content: RequiredContent::BranchCandidates {
                    branches: branch_count,
                    needles: needle_count,
                    min_bytes,
                    descriptor_bytes,
                    generated_units,
                },
                folding: if case_insensitive {
                    RequiredFolding::Ascii
                } else {
                    RequiredFolding::Exact
                },
                exactness: RequiredExactness::Superset,
                estimated_density: density,
                verification_cost: min_bytes,
                ..RequiredFact::UNFILTERED
            },
            descriptor_bytes,
            direct_count_eligible,
        })
    }

    pub(super) fn candidate(
        &self,
        requirements: PlanRequirements,
        captures: bool,
        max_validation_bytes: Option<u32>,
    ) -> PlanCandidate {
        let plan = OperationPlan {
            candidate: CandidateSource::BranchCandidates,
            validator: ValidatorPlan::Ast,
            extent: MatchExtent::Validator,
            advance: AdvancePlan::NonOverlappingForward,
            anchor: AnchorPlan::Unanchored,
            captures: if captures {
                CapturePlan::Semantic
            } else {
                CapturePlan::Erased
            },
            backend: PlanBackend::BranchCandidates,
            lowering: PlanBackend::BranchCandidates.lowering(),
            required: self.required,
            fallback: FallbackPlan::None,
            requirements,
        };
        let complexity = ComplexityBound::LinearWithRestart {
            max_validation_bytes,
            max_candidates: None,
        };
        let mut cost = score_ctx(
            &self.required,
            &ScoreContext {
                captures,
                reverse: false,
                haystack_max: None,
            },
        );
        let setup = self.descriptor_bytes.div_ceil(64);
        cost.setup_cost = cost.setup_cost.saturating_add(setup);
        cost.total = cost.total.saturating_add(u64::from(setup));
        PlanCandidate::new(plan, complexity, cost)
    }

    pub(super) fn work_equation(&self, candidate: &PlanCandidate) -> WorkEquation {
        let scale = 1024;
        let candidates = u32::try_from(
            u64::from(self.required.estimated_density)
                .saturating_mul(u64::from(scale))
                .div_ceil(u64::from(total_ascii_rank())),
        )
        .unwrap_or(u32::MAX)
        .max(1);
        WorkEquation {
            calibration: WorkCalibration::LoweringDerived,
            comparison_bias: 0,
            setup_cost: candidate.cost.setup_cost,
            expected_per_byte: 0,
            scan_work: u32::try_from(self.candidates.len().div_ceil(8).min(4))
                .unwrap_or(u32::MAX)
                .saturating_mul(scale),
            sparse_scan_work: None,
            sparse_setup_cost: None,
            density_scale: scale,
            expected_candidates: candidates,
            adversarial_candidates: scale,
            verifier_work: self.required.verification_cost,
            restart_work: 1,
            automaton_width: 0,
            expected_matches: 0,
            adversarial_matches: 0,
            match_publication_cost: 1,
            capture_cost: candidate.cost.capture_cost,
            capture_publication_cost: 0,
            operation_work: 0,
            early_termination_credit: candidate.cost.early_termination_credit,
            limit_credit: candidate.cost.limit_credit,
            worst_case_per_byte: candidate.work_equation().worst_case_per_byte,
            restart_factor: candidate.work_equation().restart_factor,
        }
    }

    pub(super) const fn direct_count_eligible(&self) -> bool {
        self.direct_count_eligible
            && matches!(
                self.required.content,
                RequiredContent::BranchCandidates {
                    branches,
                    needles,
                    ..
                } if branches == needles
            )
    }
}

/// Flatten a branch into the atoms a left-to-right walk sees, descending through
/// the groupings that do not consume input.
fn candidate_atoms<'a>(node: &'a Node, out: &mut Vec<&'a Node>) {
    match node {
        Node::Concatenate(children) => {
            for child in children {
                candidate_atoms(child, out);
            }
        }
        Node::Capture { child, .. } | Node::Atomic(child) => candidate_atoms(child, out),
        Node::Empty => {}
        _ => out.push(node),
    }
}

/// Whether an atom is a positive word-boundary assertion, whatever `\w` the
/// dialect uses. Every such dialect counts the ASCII word bytes as word bytes,
/// which is all the runtime check relies on.
fn positive_word_boundary(node: &Node) -> bool {
    matches!(
        node,
        Node::Boundary(
            BoundaryKind::Boundary
                | BoundaryKind::EcmaBoundary
                | BoundaryKind::PythonBoundary
                | BoundaryKind::DotNetBoundary
                | BoundaryKind::JavaBoundary
        )
    )
}

/// The literal alternatives one atom stands for, plus whether matching them
/// folds case and the fixed width it occupies.
///
/// The width is `None` when the alternatives differ in length: they are still
/// usable needles -- they all start where the atom starts -- but nothing after
/// them sits at a known offset, so the walk that collects them has to stop.
fn atom_literals(node: &Node) -> Option<(Vec<String>, bool, Option<usize>)> {
    let variants = extract_lit_variants(node)?;
    let mut folded = false;
    let mut literals = Vec::with_capacity(variants.len());
    for (characters, variant_folded) in variants {
        if characters.is_empty() || !characters.iter().all(char::is_ascii) {
            return None;
        }
        folded |= variant_folded;
        let literal = characters.into_iter().collect::<String>();
        if !literals.contains(&literal) {
            literals.push(literal);
        }
    }
    let width = literals.first()?.len();
    let uniform = literals.iter().all(|literal| literal.len() == width);
    Some((literals, folded, uniform.then_some(width)))
}

/// Every byte an atom can match, when that is a bounded ASCII set.
///
/// Used only for a branch's *leading* variable-width run, where a superset is
/// sound: recovering a start earlier than the true one proposes a candidate the
/// caller rejects, while missing one would lose a match.
fn atom_byte_ranges(node: &Node) -> Option<Vec<(u8, u8)>> {
    fn collect(node: &Node, out: &mut Vec<(u8, u8)>) -> bool {
        match node {
            Node::Empty | Node::Boundary(_) | Node::Anchor(_) | Node::MatchStartReset => true,
            Node::One(c) => {
                c.is_ascii() && {
                    out.push((*c as u8, *c as u8));
                    true
                }
            }
            Node::Multi(s) => {
                s.is_ascii() && {
                    out.extend(s.bytes().map(|byte| (byte, byte)));
                    true
                }
            }
            Node::Set(class) => match class_run_ranges(class) {
                Some((ranges, false)) => {
                    out.extend(ranges);
                    true
                }
                _ => false,
            },
            Node::SingleLoop { unit, .. } => match unit {
                SingleUnit::One(c) => collect(&Node::One(*c), out),
                SingleUnit::Set(class) => collect(&Node::Set(class.clone()), out),
                SingleUnit::Notone(_) => false,
            },
            Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
                collect(child, out)
            }
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().all(|child| collect(child, out))
            }
            _ => false,
        }
    }

    let mut ranges = Vec::new();
    if !collect(node, &mut ranges) || ranges.is_empty() {
        return None;
    }
    ranges.sort_unstable();
    // A run over most of the alphabet would make the backward recovery walk the
    // haystack, which is exactly the per-branch cost this filter exists to avoid.
    let members = ranges
        .iter()
        .map(|&(lo, hi)| usize::from(hi - lo) + 1)
        .sum::<usize>();
    (members <= 96).then_some(ranges)
}

/// Reduce one alternation branch to the literal a shared scan should look for
/// on its behalf, or `None` when the branch has no such literal.
///
/// The walk is a single left-to-right pass that tracks how far into the branch
/// it is. Adjacent literal atoms are multiplied together, so `(?:ghu|ghs)_`
/// contributes `ghu_` and `ghs_` rather than the two-byte prefix they share;
/// fixed-width atoms it cannot read advance the offset instead of ending the
/// walk, so a literal behind `[a-z]{32}` is still usable; and a *leading*
/// variable-width atom is recorded as a byte-run to walk back over rather than
/// giving up. Among the runs collected, the rarest by the calibrated literal
/// cost model wins, since that is the one that will propose fewest candidates.
fn branch_candidate(bytes: bool, branch: &Node) -> Option<BranchCandidate> {
    const MAX_ALTERNATIVES: usize = 16;
    const MAX_LITERAL_BYTES: usize = 40;

    let mut atoms = Vec::new();
    candidate_atoms(branch, &mut atoms);
    let word_boundary = atoms
        .first()
        .is_some_and(|atom| positive_word_boundary(atom));

    let mut back = Vec::new();
    let mut offset = 0usize;
    let mut run: Option<(usize, Vec<String>, bool)> = None;
    let mut runs = Vec::new();
    let mut leading = true;
    for atom in atoms {
        if matches!(
            atom,
            Node::Boundary(_) | Node::Anchor(_) | Node::MatchStartReset
        ) {
            continue;
        }
        if let Some((literals, folded, width)) = atom_literals(atom) {
            let longest = literals.iter().map(String::len).max().unwrap_or_default();
            let (start, joined, joined_folded) = match run.take() {
                Some((start, previous, previous_folded))
                    if previous.len() * literals.len() <= MAX_ALTERNATIVES
                        && previous.iter().map(String::len).max().unwrap_or_default() + longest
                            <= MAX_LITERAL_BYTES =>
                {
                    let joined = previous
                        .iter()
                        .flat_map(|prefix| {
                            literals.iter().map(move |suffix| {
                                let mut combined = prefix.clone();
                                combined.push_str(suffix);
                                combined
                            })
                        })
                        .collect();
                    (start, joined, previous_folded | folded)
                }
                Some(previous) => {
                    runs.push(previous);
                    (offset, literals, folded)
                }
                None => (offset, literals, folded),
            };
            run = Some((start, joined, joined_folded));
            leading = false;
            let Some(width) = width else {
                // Alternatives of unequal length are still needles, but they
                // leave nothing after them at a known offset.
                break;
            };
            offset = offset.checked_add(width)?;
            continue;
        }
        if let Some(width) = fixed_prefilter_width(atom, bytes) {
            if let Some(previous) = run.take() {
                runs.push(previous);
            }
            offset = offset.checked_add(width)?;
            leading = false;
            continue;
        }
        // A variable-width atom before anything else is a run the recovery can
        // walk back over; anywhere else it ends the fixed offsets for good.
        if leading && let Some(ranges) = atom_byte_ranges(atom) {
            back.extend(ranges);
            continue;
        }
        break;
    }
    if let Some(previous) = run.take() {
        runs.push(previous);
    }

    let (lead, literals, case_insensitive) = runs
        .into_iter()
        .filter(|(_, literals, _)| {
            literals.iter().all(|literal| {
                literal.len() >= 2 && literal_prefilter_ok(bytes, literal) && literal.is_ascii()
            })
        })
        .min_by_key(|(_, literals, folded)| best_literal_plan(literals, *folded).density)?;
    back.sort_unstable();
    back.dedup();
    let word_start = word_boundary
        && lead == 0
        && back.is_empty()
        && literals.iter().all(|literal| {
            literal.as_bytes()[0].is_ascii_alphanumeric() || literal.starts_with('_')
        });
    Some(BranchCandidate {
        literals,
        lead: u32::try_from(lead).ok()?,
        case_insensitive,
        word_start,
        back,
    })
}

/// A single-traversal candidate scan for a wide alternation, when every branch
/// can name a literal for it.
///
/// The alternative is what this replaces: one independently advanced stream per
/// candidate family, each walking the haystack on its own and each paying its
/// own scan. Here every branch's literal joins one fingerprint scan, so the
/// traversal count stops growing with the branch count.
pub(super) fn bounded_alternation_candidate_scan(
    em: &mut Emitter,
    root: &Node,
    rt: &TokenStream,
) -> Option<NextStart> {
    if !em.bytes || !matches!(em.dir, Dir::Forward) {
        return None;
    }
    let plan = AlternationCandidatePlan::analyze(em.bytes, root).ok()?;
    Some(alternation_candidate_scan(em, &plan, rt))
}

fn alternation_candidate_scan(
    em: &mut Emitter,
    plan: &AlternationCandidatePlan,
    rt: &TokenStream,
) -> NextStart {
    let candidates = &plan.candidates;
    let bytes = em.bytes;
    let specs = candidates.iter().flat_map(|candidate| {
        let lead = candidate.lead;
        let folded = candidate.case_insensitive;
        let word_start = candidate.word_start;
        let back = candidate
            .back
            .iter()
            .map(|&(lo, hi)| {
                let (lo, hi) = (Literal::u8_unsuffixed(lo), Literal::u8_unsuffixed(hi));
                quote! { (#lo, #hi) }
            })
            .collect::<Vec<_>>();
        candidate.literals.clone().into_iter().map(move |literal| {
            let needle = Literal::byte_string(&literal_needle(bytes, &literal));
            let back = back.clone();
            quote! {
                #rt::BranchNeedle {
                    needle: #needle,
                    lead: #lead,
                    ignore_case: #folded,
                    word_start: #word_start,
                    back: &[ #( #back ),* ],
                }
            }
        })
    });

    let cell = em.fresh("alternation_candidates");
    let machine = em.fresh("alternation_machine");
    let cache = em.fresh("alternation_cache");
    NextStart::new_hoisted(
        quote! {
            static #cell: #rt::OnceLock<#rt::AlternationCandidates> = #rt::OnceLock::new();
        },
        quote! {
            let #machine = #cell.get_or_init(|| {
                #rt::AlternationCandidates::new(&[ #( #specs ),* ])
            });
            let #cache = ::core::cell::Cell::new(
                ::core::option::Option::<::core::option::Option<usize>>::None
            );
        },
        quote! {
            match #cache.get() {
                ::core::option::Option::Some(::core::option::Option::Some(cached))
                    if cached >= start => ::core::option::Option::Some(cached),
                ::core::option::Option::Some(::core::option::Option::None) => {
                    ::core::option::Option::None
                }
                _ => {
                    let found = #machine.find(bytes, start);
                    #cache.set(::core::option::Option::Some(found));
                    found
                }
            }
        },
    )
    .via(SearchStrategy::BranchCandidates, plan.required)
}

fn bounded_word_separator_scan(
    em: &mut Emitter,
    root: &Node,
    rt: &TokenStream,
    facts: &RequiredFacts,
) -> Option<NextStart> {
    fn excludes(node: &Node, separators: &[u8]) -> bool {
        let unit_excludes = |unit: &SingleUnit| {
            separators.iter().all(|&byte| {
                let ch = char::from(byte);
                match unit {
                    SingleUnit::One(member) => *member != ch,
                    SingleUnit::Notone(excluded) => *excluded == ch,
                    SingleUnit::Set(class) => !class.contains(ch),
                }
            })
        };
        match node {
            Node::Empty | Node::Boundary(_) => true,
            Node::One(ch) => separators.iter().all(|&byte| *ch != char::from(byte)),
            Node::Multi(text) => separators
                .iter()
                .all(|&byte| !text.contains(char::from(byte))),
            Node::Set(class) => separators
                .iter()
                .all(|&byte| !class.contains(char::from(byte))),
            Node::SingleLoop { unit, .. } => unit_excludes(unit),
            Node::Loop { child, .. } | Node::Capture { child, .. } | Node::Atomic(child) => {
                excludes(child, separators)
            }
            Node::Concatenate(children) | Node::Alternate(children) => {
                children.iter().all(|child| excludes(child, separators))
            }
            _ => false,
        }
    }

    let CandidateStream::Forward(opt @ StartOpt::Literals { literals, ci: true }) =
        facts.selected.stream()
    else {
        return None;
    };
    if em.bytes || em.budget || literals.len() < 2 {
        return None;
    }
    let mut atoms = Vec::new();
    candidate_atoms(root, &mut atoms);
    if !atoms
        .first()
        .is_some_and(|atom| positive_word_boundary(atom))
    {
        return None;
    }
    let boundary = atoms
        .iter()
        .enumerate()
        .skip(1)
        .find_map(|(index, atom)| positive_word_boundary(atom).then_some(index))?;
    let Node::SingleLoop {
        unit: gap @ SingleUnit::Set(class),
        min: 0,
        max: crate::ast::INFINITE,
        ..
    } = atoms.get(boundary + 1)?
    else {
        return None;
    };
    if class.negated
        || class.has_ops()
        || !matches!(
            class.items.as_slice(),
            [ClassItem::Builtin(
                Builtin::Space | Builtin::AsciiSpace | Builtin::PythonSpace
            )]
        )
    {
        return None;
    }
    let separator = atoms.get(boundary + 2)?;
    if !matches!(separator, Node::One(_) | Node::Set(_)) {
        return None;
    }
    let ranges = atom_byte_ranges(separator)?;
    let mut separators: Vec<_> = ranges.iter().flat_map(|&(lo, hi)| lo..=hi).collect();
    separators.sort_unstable();
    separators.dedup();
    if !(1..=3).contains(&separators.len())
        || separators
            .iter()
            .any(|byte| byte.is_ascii_alphanumeric() || *byte == b'_' || byte.is_ascii_whitespace())
        || separators
            .iter()
            .any(|&byte| class.contains(char::from(byte)))
        || !atoms[..boundary]
            .iter()
            .all(|atom| excludes(atom, &separators))
    {
        return None;
    }
    let prefix = Node::Concatenate(
        atoms[..boundary]
            .iter()
            .map(|atom| (*atom).clone())
            .collect(),
    );
    let (min, max) = prefix.width();
    let max_bytes = max.checked_mul(4).filter(|&bytes| bytes <= 256)?;
    if min == 0 || max_bytes == 0 {
        return None;
    }
    let last_classes = super::analysis::last_chars(&prefix)?;
    let last_mask = (0u8..=127)
        .filter(|byte| {
            (byte.is_ascii_alphanumeric() || *byte == b'_')
                && last_classes
                    .iter()
                    .any(|class| class.contains(char::from(*byte)))
        })
        .fold(0u128, |mask, byte| mask | (1 << byte));
    let neighbor_ranges = (0u8..=127)
        .filter(|&byte| (last_mask >> byte) & 1 != 0 || class.contains(char::from(byte)))
        .map(|byte| {
            let byte = Literal::u8_unsuffixed(byte);
            quote! { (#byte, #byte) }
        });
    let last_mask = Literal::u128_suffixed(last_mask);
    let trim_prefix = excludes(&prefix, b"\t\n\x0b\x0c\r ").then(|| {
        quote! {
            let prefix_from = #rt::scan_back_to(
                bytes,
                prefix_from,
                prefix_end,
                b"\t\n\x0b\x0c\r ",
            ).map_or(prefix_from, |previous| previous + 1);
        }
    });
    let max_bytes = Literal::usize_unsuffixed(max_bytes as usize);
    let gap_test = em.unit_test(gap, &quote! { ch });
    let mut scan = build_next_start_selected(em, root, rt, opt.clone(), facts.selected.fact());
    let body = scan.body;
    let neighbor_cell = em.fresh("separator_neighbor");
    let separator_cell = em.fresh("required_separator");
    let neighbor_finder = em.fresh("separator_neighbor_finder");
    let separator_finder = em.fresh("required_separator_finder");
    let window_cache = em.fresh("separator_window");
    let separator_ranges = separators.iter().map(|&byte| {
        let byte = Literal::u8_unsuffixed(byte);
        quote! { (#byte, #byte) }
    });
    let defs = scan.defs;
    scan.defs = quote! {
        #defs
        static #neighbor_cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
        static #separator_cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
    };
    let prep = scan.prep;
    scan.prep = quote! {
        #prep
        let #neighbor_finder = #neighbor_cell.get_or_init(|| {
            #rt::RangeScanner::new(&[ #( #neighbor_ranges ),* ], true)
        });
        let #separator_finder = #separator_cell.get_or_init(|| {
            #rt::RangeScanner::new(&[ #( #separator_ranges ),* ], false)
        });
        let #window_cache = ::core::cell::Cell::new(
            ::core::option::Option::<(usize, usize, usize)>::None,
        );
    };
    // Neither the bounded prefix nor its gap can cross a separator. Its hits
    // therefore order candidate windows without skipping an earlier match.
    scan.body = quote! {
        let mut separator_from = start;
        loop {
            let separator_floor = separator_from;
            // Rejected starts reuse the window instead of rescanning a long gap.
            let cached = #window_cache.get().filter(|&(floor, separator, _)| {
                separator_floor >= floor && separator_floor <= separator
            });
            let (separator_at, prefix_end) = if let ::core::option::Option::Some(
                (_, separator, end),
            ) = cached {
                (separator, end)
            } else {
                let separator = #neighbor_finder
                    .find_pair(#separator_finder, bytes, separator_from)? + 1;
                let mut end = separator;
                while end > start {
                    let previous = #rt::prev_char_boundary(bytes, end);
                    let (ch, _) = #rt::decode_char(bytes, previous);
                    if !(#gap_test) {
                        break;
                    }
                    end = previous;
                }
                (separator, end)
            };
            separator_from = separator_at + 1;
            if prefix_end <= start {
                continue;
            }
            let last = bytes[prefix_end - 1];
            if last.is_ascii() && (#last_mask >> last) & 1 == 0 {
                continue;
            }
            let prefix_from = prefix_end.saturating_sub(#max_bytes).max(separator_floor);
            #trim_prefix
            let candidate = (|bytes: &[u8], start: usize| { #body })(
                &bytes[..prefix_end],
                prefix_from,
            );
            if candidate.is_some() {
                #window_cache.set(::core::option::Option::Some((
                    separator_floor,
                    separator_at,
                    prefix_end,
                )));
                return candidate;
            }
        }
    };
    scan.count_body = None;
    scan.count_first_literal = None;
    scan.first_byte = None;
    Some(scan)
}

pub(super) fn emit_next_start(
    em: &mut Emitter,
    root: &Node,
    rt: &TokenStream,
    heuristics: bool,
    facts: &RequiredFacts,
    branch_candidates: Option<&AlternationCandidatePlan>,
) -> NextStart {
    // With heuristics off, every position in range is a candidate. `next_start`
    // is only a skip hint -- the caller verifies at the position it returns and
    // steps forward on failure -- so proposing all of them is always sound, and
    // it is the baseline the `heuristics(false)` twin oracle compares against.
    if !heuristics {
        return NextStart::plain_body(quote! {
            if start <= bytes.len() {
                ::core::option::Option::Some(start)
            } else {
                ::core::option::Option::None
            }
        })
        .via(SearchStrategy::Disabled, RequiredFact::UNFILTERED);
    }
    if let Some(scan) = bounded_word_separator_scan(em, root, rt, facts) {
        return scan;
    }
    if let Some(plan) = branch_candidates {
        return alternation_candidate_scan(em, plan, rt);
    }
    if let Some(scan) = positional_class_literal_scan(em, root, rt) {
        return scan;
    }
    if let Some(scan) = bounded_positional_class_literal_scan(em, root, rt) {
        return scan;
    }
    if let Node::Alternate(branches) = root
        && branches.len() >= 16
    {
        // One scan for every branch, before falling back to the partition that
        // gives each candidate family a stream of its own.
        let mut leading = Vec::new();
        let mut short = Vec::new();
        let mut inner = Vec::new();
        for branch in branches {
            let variants = extract_lit_variants(branch);
            let usable = variants.as_ref().is_some_and(|variants| {
                variants.iter().all(|(literal, _)| {
                    !literal.is_empty()
                        && literal.iter().all(char::is_ascii)
                        && literal_prefilter_ok(em.bytes, &literal.iter().collect::<String>())
                })
            });
            if !usable {
                inner.push(branch.clone());
            } else if variants
                .as_ref()
                .is_some_and(|variants| variants.iter().all(|(literal, _)| literal.len() >= 2))
            {
                leading.push(branch.clone());
            } else {
                short.push(branch.clone());
            }
        }
        if leading.len() >= 8 && (1..=96).contains(&inner.len()) {
            let mut leading_specs = Vec::<(String, bool)>::new();
            for branch in &leading {
                for (characters, folded) in extract_lit_variants(branch)
                    .expect("partitioned leading branches have literals")
                {
                    let literal = characters.into_iter().collect::<String>();
                    if let Some((_, existing_folded)) = leading_specs
                        .iter_mut()
                        .find(|(existing, _)| existing == &literal)
                    {
                        *existing_folded |= folded;
                    } else {
                        leading_specs.push((literal, folded));
                    }
                }
            }
            let mut short_exact = Vec::new();
            let mut short_folded = Vec::new();
            for branch in &short {
                for (characters, folded) in
                    extract_lit_variants(branch).expect("partitioned short branches have literals")
                {
                    let literal = characters.into_iter().collect::<String>();
                    let literals = if folded {
                        &mut short_folded
                    } else {
                        &mut short_exact
                    };
                    if !literals.contains(&literal) {
                        literals.push(literal);
                    }
                }
            }
            let short_scans = [
                (!short_exact.is_empty()).then(|| {
                    let static_name = em.fresh("partitioned_short_exact");
                    let local_name = em.fresh("partitioned_short_exact_ref");
                    partitioned_literal_scan(rt, &static_name, &local_name, &short_exact, false)
                }),
                (!short_folded.is_empty()).then(|| {
                    let static_name = em.fresh("partitioned_short_folded");
                    let local_name = em.fresh("partitioned_short_folded_ref");
                    partitioned_literal_scan(rt, &static_name, &local_name, &short_folded, true)
                }),
            ]
            .into_iter()
            .flatten();
            let combined = em
                .bytes
                .then(|| partitioned_short_fixed_scan(rt, &short, &inner))
                .flatten();
            let (combined_scan, remaining_inner) = match combined {
                Some((scan, remaining)) => (Some(scan), remaining),
                None => (None, inner),
            };
            let leading_scan = (!leading_specs.is_empty()).then(|| {
                let literals = leading_specs
                    .iter()
                    .map(|(literal, _)| literal.clone())
                    .collect::<Vec<_>>();
                let case_insensitive = leading_specs.iter().any(|(_, folded)| *folded);
                let static_name = em.fresh("partitioned_literals");
                let local_name = em.fresh("partitioned_literals_ref");
                partitioned_literal_scan(rt, &static_name, &local_name, &literals, case_insensitive)
            });
            let inner_scans = remaining_inner
                .iter()
                .map(|branch| {
                    let relaxed = relax_prefilter_atomicity(branch);
                    let branch_facts = RequiredFacts::analyze(&relaxed, em.bytes, true);
                    let scan = emit_next_start(em, &relaxed, rt, true, &branch_facts, None);
                    // Every stream `emit_next_start` returns is a superset of
                    // its root's match starts, so any selected one merges
                    // soundly here and the cost model keeps its choice. Only a
                    // branch that enumerated nothing falls back to the
                    // fixed-offset scan, and a branch left unfiltered would
                    // collapse the merge to "every position", so it declines.
                    if matches!(
                        scan.strategy,
                        SearchStrategy::ReverseInner { .. } | SearchStrategy::TrailingClassPair
                    ) {
                        Some(scan)
                    } else {
                        fixed_offset_scan(em, branch, rt)
                    }
                })
                .collect::<Option<Vec<_>>>();
            if let Some(inner_scans) = inner_scans {
                let mut scans = Vec::new();
                scans.extend(leading_scan);
                if let Some(scan) = combined_scan {
                    scans.push(scan);
                } else {
                    scans.extend(short_scans);
                }
                scans.extend(inner_scans);
                let defs = scans.iter().map(|scan| &scan.defs);
                let prep = scans.iter().map(|scan| &scan.prep);
                let caches = scans
                    .iter()
                    .map(|_| em.fresh("candidate_cache"))
                    .collect::<Vec<_>>();
                let bodies = scans.iter().map(|scan| &scan.body);
                return NextStart::new_hoisted(
                    quote! { #( #defs )* },
                    quote! {
                        #( #prep )*
                        #(
                            let #caches = ::core::cell::Cell::new(
                                ::core::option::Option::<
                                    ::core::option::Option<usize>
                                >::None
                            );
                        )*
                    },
                    quote! {
                        let mut candidate = ::core::option::Option::None;
                        #(
                            let stream_candidate = match #caches.get() {
                                ::core::option::Option::Some(
                                    ::core::option::Option::Some(cached)
                                ) if cached >= start => {
                                    ::core::option::Option::Some(cached)
                                }
                                ::core::option::Option::Some(
                                    ::core::option::Option::None
                                ) => ::core::option::Option::None,
                                _ => {
                                    let found = (|| { #bodies })();
                                    #caches.set(::core::option::Option::Some(found));
                                    found
                                }
                            };
                            if let ::core::option::Option::Some(next) = stream_candidate {
                                candidate = ::core::option::Option::Some(
                                    candidate.map_or(next, |current: usize| current.min(next))
                                );
                            }
                        )*
                        candidate
                    },
                )
                .via(
                    SearchStrategy::PartitionedLiterals,
                    merged_stream_fact(&scans),
                );
            }
        }
    }
    if let Some((unit, literal, ci)) = line_start_run_literal(root)
        && (!ci || (!em.bytes && literal.is_ascii()))
    {
        let (finder_def, finder_prep) = if ci {
            let needle = Literal::string(&literal);
            (
                quote! {
                    static LINE_SUBSTR: #rt::OnceLock<#rt::CiSubstring> = #rt::OnceLock::new();
                },
                quote! {
                    let line_finder = LINE_SUBSTR.get_or_init(|| #rt::CiSubstring::new(#needle));
                },
            )
        } else {
            let needle = Literal::byte_string(&literal_needle(em.bytes, &literal));
            (
                quote! {
                    static LINE_SUBSTR: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                },
                quote! {
                    let line_finder = LINE_SUBSTR.get_or_init(|| #rt::Substring::new(#needle));
                },
            )
        };
        let terminator = Literal::u8_unsuffixed(em.line_terminator);
        let previous = em.prev_start_of(&quote! { pos }, true);
        let read = em.read_char(&quote! { previous });
        let test = em.unit_test(unit, &quote! { ch });
        return NextStart::new_hoisted(
            finder_def,
            finder_prep,
            quote! {
                let mut at = start;
                loop {
                    let literal_at = line_finder.find(bytes, at)?;
                    let mut pos = literal_at;
                    let mut candidate = (pos == 0 || bytes[pos - 1] == #terminator)
                        .then_some(pos);
                    while pos > start {
                        let previous = #previous;
                        #read
                        if !(#test) {
                            break;
                        }
                        pos = previous;
                        if pos == 0 || bytes[pos - 1] == #terminator {
                            candidate = ::core::option::Option::Some(pos);
                        }
                    }
                    if candidate.is_some() {
                        return candidate;
                    }
                    at = literal_at + 1;
                }
            },
        )
        .via(
            SearchStrategy::LineStart,
            RequiredFact {
                position: RequiredPosition::LineStart,
                content: RequiredContent::Literal {
                    bytes: literal.len() as u32,
                },
                folding: if ci {
                    RequiredFolding::Ascii
                } else {
                    RequiredFolding::Exact
                },
                exactness: RequiredExactness::Superset,
                estimated_density: best_literal_plan(slice::from_ref(&literal), ci).density,
                verification_cost: literal.len() as u32,
                ..RequiredFact::UNFILTERED
            },
        );
    }
    if let Some(plan) = shift_and::plan_line(root, em.line_terminator)
        && plan.patterns[0].end_bit >= 15
    {
        let entries = plan.table.iter().map(|mask| Literal::u64_suffixed(*mask));
        let init = Literal::u64_suffixed(plan.init);
        let end_bit = plan.patterns[0].end_bit;
        let width_value = end_bit + 1;
        let end = Literal::u64_suffixed(1u64 << end_bit);
        let width = Literal::usize_unsuffixed(end_bit as usize + 1);
        let terminator = Literal::u8_unsuffixed(em.line_terminator);
        return NextStart::new_hoisted(
            quote! { const LINE_B: [u64; 256] = [ #( #entries ),* ]; },
            quote! {},
            quote! {
                #rt::shift_and_next_line(
                    bytes,
                    start,
                    &LINE_B,
                    #init,
                    #end,
                    #width,
                    #terminator,
                )
            },
        )
        .via(
            SearchStrategy::ShiftAnd,
            RequiredFact {
                content: RequiredContent::ShiftAnd,
                exactness: RequiredExactness::Exact,
                estimated_density: EXACT_STREAM_DENSITY,
                verification_cost: width_value,
                ..RequiredFact::UNFILTERED
            },
        );
    }
    // Reverse candidate strategies run generated CPS validators while
    // discovering a start. A non-regular matcher must charge those calls to
    // the same budget as final verification; `next_start` has no context
    // parameter, so decline only those CPS-validating reverse strategies while
    // keeping non-CPS forward prefilters and failed-run skipping available.
    // Matcher chains reached from a prefilter run once per candidate position, so
    // they get a table that records nothing rather than one allocated per candidate.
    let scratch_decl = em.scratch_decl(rt);
    // Reverse inner-literal: find a required literal, walk the prefix backward to a
    // candidate start, then let the forward matcher verify.
    // No byte-mode restriction here: `Substring` takes raw bytes, so the literal is
    // encoded as what it means rather than converted to UTF-8 and given up on.
    if !em.budget
        && let CandidateStream::ReverseLiteral {
            prefix,
            literal,
            suffix: from_lit,
            end_offsets,
            case_insensitive,
        } = facts.selected.stream()
    {
        let fact = facts.selected.fact();
        let gate = prefix
            .last()
            .and_then(|node| preceding_gate(node, em.bytes, em.line_terminator));
        let preceding_class = gate
            .as_ref()
            .filter(|gate| !gate.at_start)
            .map(|gate| &gate.class);
        let fused_preceding_pair = preceding_class.and_then(|class| {
            let (ranges, include_high) = class_run_ranges(class)?;
            if include_high || !literal.is_ascii() || case_insensitive {
                return None;
            }
            let members = (0u8..0x80)
                .filter(|&byte| class.contains(byte as char))
                .count();
            let first = literal.as_bytes().first().copied()?;
            (members > 0 && members <= 16 && byte_rank(first) >= 100).then_some((ranges, first))
        });
        // A fused pair hit reports the second byte as `lp`. Retrying at
        // `lp + 1` skips an overlapping pair whose first byte is that same
        // `lp` (`ba` followed by `aa`); ordinary literal hits must still step
        // past their start to avoid finding themselves again.
        let retry_at = if fused_preceding_pair.is_some() {
            quote! { lp }
        } else {
            quote! { lp + 1 }
        };
        // A test of `lp` that the prefix needs to end there. A line-start
        // anchor gate replaces a whole backward walk, so it always pays.
        let gate_test = gate
            .as_ref()
            .filter(|gate| {
                fused_preceding_pair.is_none()
                    && (gate.at_start
                        || literal
                            .as_bytes()
                            .first()
                            .is_some_and(|byte| byte_rank(*byte) >= 100))
            })
            .map(|gate| {
                let ascii = (0u8..0x80)
                    .filter(|&byte| gate.class.contains(char::from(byte)))
                    .fold(0u128, |mask, byte| mask | 1 << byte);
                // A text character before the position can end in any byte
                // at or above `0x80`.
                let upper = if gate.class == CharClass::empty() {
                    0
                } else if em.bytes {
                    (0u8..0x80)
                        .filter(|&byte| gate.class.contains(char::from(0x80 | byte)))
                        .fold(0u128, |mask, byte| mask | 1 << byte)
                } else {
                    u128::MAX
                };
                let mask = Literal::u128_suffixed(ascii);
                let at_start = gate.at_start;
                let high = if gate.class == CharClass::empty() {
                    quote! { false }
                } else {
                    let test = em.class_test(&gate.class, &quote! { ch });
                    if em.bytes {
                        quote! {{
                            let ch = byte as char;
                            #test
                        }}
                    } else {
                        quote! {{
                            let previous = #rt::prev_char_boundary(bytes, lp);
                            let (ch, _) = #rt::decode_char(bytes, previous);
                            #test
                        }}
                    }
                };
                let test = quote! {
                    match lp.checked_sub(1) {
                        ::core::option::Option::None => #at_start,
                        ::core::option::Option::Some(before) => {
                            let byte = bytes[before];
                            if byte < 0x80 {
                                (#mask >> byte) & 1 != 0
                            } else {
                                #high
                            }
                        }
                    }
                };
                (test, ascii, upper)
            });
        // The bytes the gate can pass before a position, for a finder that
        // tests them a block at a time.
        let gate_class = gate_test.as_ref().map(|(_, ascii, upper)| {
            let ident = em.fresh("inner_gate");
            let ascii = Literal::u128_suffixed(*ascii);
            let upper = Literal::u128_suffixed(*upper);
            let def = quote! {
                static #ident: #rt::ByteClass = #rt::ByteClass::new(#ascii, #upper);
            };
            (ident, def)
        });
        let gate_test = gate_test.map(|(test, ..)| test);
        let preceding_class = gate_test.as_ref().map(|test| {
            quote! {
                if !(#test) {
                    at = #retry_at;
                    continue;
                }
            }
        });
        // A streaming finder tests the gate inside its block, rather than
        // returning each rejected hit and restarting.
        let ci_find = |finder: &proc_macro2::Ident| {
            if let (Some(test), Some((gate, _))) = (&gate_test, &gate_class) {
                quote! {
                    #finder.find_where_after(bytes, at, &#gate, |lp| #test)
                }
            } else {
                quote! { #finder.find(bytes, at) }
            }
        };
        let gate_def = gate_class.as_ref().map(|(_, def)| def);
        // Forward pre-check for the literal and suffix; prunes failed candidates
        // before the costlier backward prefix walk. Absent when the suffix reads
        // capture state the pre-check does not have -- see `detect_reverse_inner`.
        let precheck_kept = from_lit.is_some();
        let precheck_bounded =
            from_lit.is_some_and(|from_lit| from_lit.iter().all(walk_is_bounded));
        let precheck = from_lit.map(|from_lit| {
            let acc_f = em.accept_ident();
            let suffix_fn = em.emit_concat(from_lit, &acc_f);
            quote! {
                if #suffix_fn(bytes, &mut scratch, lp).is_none() {
                    at = #retry_at;
                    continue;
                }
            }
        });

        let relaxed_prefix: Vec<_> = prefix.iter().map(relax_prefilter_atomicity).collect();
        let prev_dir = em.dir;
        em.dir = Dir::Backward;
        let acc = em.accept_ident();
        let prefix_fn = em.emit_concat(&relaxed_prefix, &acc);
        em.dir = prev_dir;

        let needle = literal_needle(em.bytes, literal);
        let finder_cell = em.fresh("inner_substr");
        let finder = em.fresh("inner_finder");
        let first_literal = (end_offsets.is_none()
            && fused_preceding_pair.is_none()
            && !case_insensitive
            && needle.len() > 1)
            .then(|| needle.clone());
        let (defs, prep, find) = if let Some(end_offsets) = end_offsets {
            let offsets = end_offsets
                .iter()
                .map(|offset| Literal::usize_unsuffixed(*offset as usize));
            let needle_len = Literal::usize_unsuffixed(needle.len());
            let raw = Literal::byte_string(&needle);
            let exact = if case_insensitive {
                quote! {
                    bytes[lp..literal_end].eq_ignore_ascii_case(#raw)
                }
            } else {
                quote! {
                    bytes[lp..literal_end] == *#raw
                }
            };
            (
                quote! {},
                quote! {},
                quote! {
                    {
                        let mut found = ::core::option::Option::None;
                        for end_offset in [#(#offsets),*] {
                            let ::core::option::Option::Some(literal_end) =
                                bytes.len().checked_sub(end_offset)
                            else {
                                continue;
                            };
                            let ::core::option::Option::Some(lp) =
                                literal_end.checked_sub(#needle_len)
                            else {
                                continue;
                            };
                            if lp >= at && #exact {
                                found = ::core::option::Option::Some(lp);
                                break;
                            }
                        }
                        found
                    }
                },
            )
        } else if let Some((ranges, first)) = fused_preceding_pair {
            let range_literals = ranges.iter().map(|(lo, hi)| quote! { (#lo, #hi) });
            let first = Literal::u8_unsuffixed(first);
            let second_cell = em.fresh("inner_second");
            let second = em.fresh("inner_second_finder");
            (
                quote! {
                    static #finder_cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    static #second_cell: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                },
                quote! {
                    let #finder = #finder_cell.get_or_init(|| {
                        #rt::RangeScanner::new(&[#(#range_literals),*], false)
                    });
                    let #second = #second_cell.get_or_init(|| {
                        #rt::RangeScanner::new(&[(#first, #first)], false)
                    });
                },
                quote! {
                    #finder
                        .find_pair(#second, bytes, at)
                        .map(|start| start + 1)
                },
            )
        } else if case_insensitive && !em.bytes && literal.is_ascii() {
            let needle = Literal::string(literal);
            let folded_cell = em.fresh("inner_folded");
            let folded_finder = em.fresh("inner_folded_finder");
            let folded_prep = super::next_start::prepare_folded_ascii_finder(
                rt,
                &folded_cell,
                &folded_finder,
                literal,
            );
            (
                quote! {
                    static #finder_cell: #rt::OnceLock<#rt::CiSubstring> = #rt::OnceLock::new();
                    static #folded_cell: #rt::OnceLock<#rt::FoldedPrefilter> =
                        #rt::OnceLock::new();
                    #gate_def
                },
                quote! {
                    let #finder = #finder_cell.get_or_init(|| #rt::CiSubstring::new(#needle));
                    #folded_prep
                },
                {
                    let find = ci_find(&finder);
                    quote! {
                        match #folded_finder(bytes) {
                            ::core::option::Option::Some(folded) => folded.find(bytes, at),
                            ::core::option::Option::None => #find,
                        }
                    }
                },
            )
        } else if case_insensitive && !em.bytes {
            let needle = Literal::string(literal);
            (
                quote! {
                    static #finder_cell: #rt::OnceLock<#rt::FoldedPrefilter> =
                        #rt::OnceLock::new();
                },
                quote! {
                    let #finder =
                        #finder_cell.get_or_init(|| #rt::FoldedPrefilter::new(#needle));
                },
                quote! { #finder.find(bytes, at) },
            )
        } else if case_insensitive {
            let needle = Literal::string(literal);
            (
                quote! {
                    static #finder_cell: #rt::OnceLock<#rt::CiSubstring> = #rt::OnceLock::new();
                    #gate_def
                },
                quote! {
                    let #finder = #finder_cell.get_or_init(|| #rt::CiSubstring::new(#needle));
                },
                ci_find(&finder),
            )
        } else if let [byte] = needle.as_slice() {
            let byte = Literal::u8_suffixed(*byte);
            (
                quote! {},
                quote! {},
                quote! {
                    {
                        let found = #rt::scan_to(bytes, at, &[#byte]);
                        (found < bytes.len()).then_some(found)
                    }
                },
            )
        } else {
            let raw = Literal::byte_string(&needle);
            (
                quote! {
                    static #finder_cell: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                },
                quote! {
                    let #finder = #finder_cell.get_or_init(|| #rt::Substring::new(#raw));
                },
                quote! { #finder.find(bytes, at) },
            )
        };
        let scan_body = |precheck: Option<&TokenStream>| {
            quote! {
                let mut at = start;
                loop {
                    let lp = match #find {
                        ::core::option::Option::Some(l) => l,
                        ::core::option::Option::None => return ::core::option::Option::None,
                    };
                    #preceding_class
                    #scratch_decl
                    #precheck
                    match #prefix_fn(bytes, &mut scratch, lp) {
                        ::core::option::Option::Some(s) if s >= start => {
                            return ::core::option::Option::Some(s);
                        }
                        // The backward walk is unconstrained, so it reports the
                        // leftmost start it can reach. Landing before `start` does
                        // not mean this literal is unusable: a *shorter* backward
                        // match starting at or after `start` may still be valid, so
                        // skipping the literal would drop real matches. `next_start`
                        // is only a skip hint (the caller verifies at the position
                        // it returns and steps forward on failure), so falling back
                        // to `start` is always sound — it merely forgoes the skip.
                        ::core::option::Option::Some(_) => {
                            return ::core::option::Option::Some(start);
                        }
                        ::core::option::Option::None => { at = #retry_at; }
                    }
                }
            }
        };
        let body = scan_body(precheck.as_ref());
        // The count calls the scanner once per match. Without the bounds
        // checked here, pre-checks or prefix walks from successive literal hits
        // could cover the same text again and again.
        let count_body = count_prefix_walks_stay_linear(prefix, literal, case_insensitive)
            .then(|| scan_body(precheck.as_ref().filter(|_| precheck_bounded)));
        let strategy = if matches!(
            fact.position,
            RequiredPosition::End | RequiredPosition::EndZ
        ) {
            SearchStrategy::ReverseAnchored
        } else if matches!(fact.position, RequiredPosition::Suffix) {
            SearchStrategy::ReverseSuffix
        } else {
            SearchStrategy::ReverseInner {
                precheck: precheck_kept,
            }
        };
        return NextStart::new_hoisted(defs, prep, body)
            .via(strategy, fact)
            .with_count_body(count_body)
            .with_count_first_literal(first_literal);
    }

    if !em.budget
        && let CandidateStream::ReverseLiteralSet {
            prefix,
            branches,
            literals,
            case_insensitive: ci,
        } = facts.selected.stream()
    {
        let fact = facts.selected.fact();
        let literals = &literals.minimized;
        let acc_f = em.accept_ident();
        let confirmed_suffixes = (!ci && !em.bytes)
            .then(|| {
                branches
                    .iter()
                    .zip(literals)
                    .map(|(branch, literal)| {
                        plain_literal_suffix(branch).filter(|(bytes, _)| *bytes == literal.len())
                    })
                    .collect::<Option<Vec<_>>>()
            })
            .flatten();
        let branch_fns: Vec<_> = branches
            .iter()
            .enumerate()
            .map(|(index, branch)| {
                let node = confirmed_suffixes
                    .as_ref()
                    .map_or(branch, |suffixes| &suffixes[index].1);
                em.emit(node, &acc_f)
            })
            .collect();
        let branch_checks = branch_fns
            .iter()
            .enumerate()
            .map(|(index, branch_fn)| {
                let offset = confirmed_suffixes
                    .as_ref()
                    .map_or(0, |suffixes| suffixes[index].0);
                let offset = Literal::usize_unsuffixed(offset);
                let tail_guard = fixed_ascii_tail(&branches[index]).map_or_else(
                    || quote! { true },
                    |(width, unit)| {
                        let last = Literal::usize_unsuffixed(width - 1);
                        let test = em.unit_test(&unit, &quote!(ch));
                        quote! {
                            bytes.get(lp + #last).is_some_and(|&byte| {
                                let ch = byte as char;
                                #test
                            })
                        }
                    },
                );
                let index = Literal::usize_unsuffixed(index);
                quote! {
                    #index => #tail_guard
                        && #branch_fn(bytes, &mut scratch, lp + #offset).is_some(),
                }
            })
            .collect::<Vec<_>>();
        let prev_dir = em.dir;
        em.dir = Dir::Backward;
        let acc = em.accept_ident();
        let prefix_fn = em.emit_concat(prefix, &acc);
        em.dir = prev_dir;

        let (defs, prep, setup, find_literal, reject, safe_start) =
            if ci || em.bytes || literals.len() > u128::BITS as usize {
                let literal_tokens = literals.iter().map(|literal| Literal::string(literal));
                let byte_literal_tokens = literals
                    .iter()
                    .map(|literal| Literal::byte_string(&literal_needle(true, literal)));
                let (set_type, set_new) = if em.bytes {
                    (
                        quote! { #rt::AhoLiteralSet },
                        quote! {
                            #rt::AhoLiteralSet::new_bytes(
                                &[#(#byte_literal_tokens),*],
                                #ci,
                            )
                        },
                    )
                } else {
                    (
                        quote! { #rt::LiteralSet },
                        quote! {
                            #rt::LiteralSet::new_nfa(&[#(#literal_tokens),*], #ci)
                        },
                    )
                };
                (
                    quote! {
                        static INNER_SET: #rt::OnceLock<#set_type> = #rt::OnceLock::new();
                    },
                    quote! {
                        let inner_set = INNER_SET.get_or_init(|| #set_new);
                    },
                    quote! { let at = start; },
                    quote! {
                        let (lp, _, pattern) = match inner_set.find_pattern(bytes, at) {
                            ::core::option::Option::Some(found) => found,
                            ::core::option::Option::None => return ::core::option::Option::None,
                        };
                    },
                    quote! { return ::core::option::Option::Some(start); },
                    quote! { lp },
                )
            } else {
                let needles = literals
                    .iter()
                    .map(|literal| {
                        let bytes = literal.as_bytes();
                        let (offset, byte) = bytes
                            .iter()
                            .copied()
                            .enumerate()
                            .min_by_key(|&(_, byte)| byte_rank(byte))
                            .expect("reverse-inner literals are non-empty");
                        (offset, byte)
                    })
                    .collect::<Vec<_>>();
                let mut stops = needles.iter().map(|&(_, byte)| byte).collect::<Vec<_>>();
                let max_offset = Literal::usize_unsuffixed(
                    needles.iter().map(|&(offset, _)| offset).max().unwrap(),
                );
                stops.sort_unstable();
                stops.dedup();
                let fixed_scanner = (4..=8).contains(&stops.len());
                let stop_sets = if fixed_scanner {
                    vec![Literal::byte_string(&stops)]
                } else {
                    stops.chunks(3).map(Literal::byte_string).collect()
                };
                let scan_vars = (0..stop_sets.len())
                    .map(|index| format_ident!("inner_hit_{index}"))
                    .collect::<Vec<_>>();
                let fixed_scanner_def = fixed_scanner.then(|| {
                    let width = Literal::usize_unsuffixed(stops.len());
                    quote! {
                        static INNER_SCANNER: #rt::OnceLock<#rt::FixedByteSetScanner<#width>> =
                            #rt::OnceLock::new();
                    }
                });
                let fixed_scanner_init = fixed_scanner.then(|| {
                    let entries = stops.iter().copied().map(Literal::u8_unsuffixed);
                    quote! {
                        let inner_scanner = INNER_SCANNER.get_or_init(|| {
                            #rt::FixedByteSetScanner::new([#(#entries),*])
                        });
                    }
                });
                let initial_scans = scan_vars
                .iter()
                .zip(&stop_sets)
                .map(|(var, stops)| {
                    if fixed_scanner {
                        quote! {
                            let mut #var = inner_scanner.find(bytes, start).unwrap_or(bytes.len());
                        }
                    } else {
                        quote! { let mut #var = #rt::scan_to(bytes, start, #stops); }
                    }
                })
                .collect::<Vec<_>>();
                let minimum = scan_vars.iter().map(|var| quote! { .min(#var) });
                let advances = scan_vars
                .iter()
                .zip(&stop_sets)
                .map(|(var, stops)| {
                    if fixed_scanner {
                        quote! {
                            if #var == hit {
                                #var = inner_scanner.find(bytes, hit + 1).unwrap_or(bytes.len());
                            }
                        }
                    } else {
                        quote! {
                            if #var == hit {
                                #var = #rt::scan_to(bytes, hit + 1, #stops);
                            }
                        }
                    }
                })
                .collect::<Vec<_>>();
                let collides = literals
                    .iter()
                    .zip(&needles)
                    .enumerate()
                    .map(|(index, (literal, &(offset, byte)))| {
                        literals.iter().zip(&needles).enumerate().any(
                            |(other, (other_literal, &(other_offset, other_byte)))| {
                                other != index
                                    && other_byte == byte
                                    && aligned_literals_compatible(
                                        literal.as_bytes(),
                                        offset,
                                        other_literal.as_bytes(),
                                        other_offset,
                                    )
                            },
                        )
                    })
                    .collect::<Vec<_>>();
                let any_collisions = collides.iter().any(|&collision| collision);
                let tests = literals.iter().zip(&needles).enumerate().map(
                    |(index, (literal, &(offset, byte)))| {
                        let bit = Literal::u128_unsuffixed(1u128 << index);
                        let collision = collides[index];
                        let index = Literal::usize_unsuffixed(index);
                        let offset = Literal::usize_unsuffixed(offset);
                        let literal = Literal::byte_string(literal.as_bytes());
                        let byte_guard = fixed_scanner.then(|| {
                            let byte = Literal::u8_unsuffixed(byte);
                            quote! { bytes[hit] == #byte && }
                        });
                        let untried = if collision {
                            quote! { tried & #bit == 0 && }
                        } else {
                            quote! {}
                        };
                        quote! {
                            if #untried #byte_guard hit >= #offset
                                && bytes[hit - #offset..].starts_with(#literal)
                                && hit - #offset >= start
                            {
                                (hit - #offset, #index)
                            } else
                        }
                    },
                );
                let retry_arms =
                    literals
                        .iter()
                        .zip(&needles)
                        .enumerate()
                        .map(|(index, (_, &(_, byte)))| {
                            let index_lit = Literal::usize_unsuffixed(index);
                            let bit = Literal::u128_unsuffixed(1u128 << index);
                            if !collides[index] {
                                return quote! {
                                    #index_lit => {
                                        #( #advances )*
                                    }
                                };
                            }
                            let alternatives = literals
                                .iter()
                                .zip(&needles)
                                .enumerate()
                                .filter(|&(other, (other_literal, &(other_offset, other_byte)))| {
                                    other != index
                                        && other_byte == byte
                                        && aligned_literals_compatible(
                                            literals[index].as_bytes(),
                                            needles[index].0,
                                            other_literal.as_bytes(),
                                            other_offset,
                                        )
                                })
                                .map(|(other, (literal, &(offset, _)))| {
                                    let other_bit = Literal::u128_unsuffixed(1u128 << other);
                                    let offset = Literal::usize_unsuffixed(offset);
                                    let literal = Literal::byte_string(literal.as_bytes());
                                    quote! {
                                        || (tried & #other_bit == 0
                                            && hit >= #offset
                                            && bytes[hit - #offset..].starts_with(#literal)
                                            && hit - #offset >= start)
                                    }
                                });
                            quote! {
                                #index_lit => {
                                    tried |= #bit;
                                    if !(false #( #alternatives )*) {
                                        #( #advances )*
                                        tried = 0;
                                    }
                                }
                            }
                        });
                let reset_tried = any_collisions.then(|| quote! { tried = 0; });
                (
                    quote! { #fixed_scanner_def },
                    quote! { #fixed_scanner_init },
                    if any_collisions {
                        quote! {
                            #( #initial_scans )*
                            let mut tried = 0u128;
                        }
                    } else {
                        quote! { #( #initial_scans )* }
                    },
                    quote! {
                        let hit = bytes.len() #( #minimum )*;
                        if hit == bytes.len() {
                            return ::core::option::Option::None;
                        }
                        let (lp, pattern) = #( #tests )* {
                            #( #advances )*
                            #reset_tried
                            continue;
                        };
                    },
                    quote! {
                        match pattern {
                            #( #retry_arms )*
                            _ => unreachable!(),
                        }
                    },
                    quote! {
                        {
                            let mut safe = lp.saturating_sub(#max_offset).max(start);
                            while safe < bytes.len() && bytes[safe] & 0xC0 == 0x80 {
                                safe -= 1;
                            }
                            safe.max(start)
                        }
                    },
                )
            };
        let body = quote! {
            #setup
            loop {
                #find_literal
                #scratch_decl
                let branch_matches = match pattern {
                    #( #branch_checks )*
                    _ => false,
                };
                if !branch_matches {
                    #reject
                    continue;
                }
                let safe_literal_start = #safe_start;
                match #prefix_fn(bytes, &mut scratch, lp) {
                    ::core::option::Option::Some(s) if s >= start => {
                        return ::core::option::Option::Some(s.min(safe_literal_start));
                    }
                    ::core::option::Option::Some(_) => {
                        return ::core::option::Option::Some(start);
                    }
                    ::core::option::Option::None => {
                        #reject
                    }
                }
            }
        };
        return NextStart::new_hoisted(defs, prep, body).via(SearchStrategy::ReverseInnerSet, fact);
    }

    // Trailing class-pair anchor: for suffix `C1 C2`, scan C2 and reject hits whose
    // preceding byte is not in selective C1 before backward-prefix and forward checks.
    if !em.budget
        && let CandidateStream::ReverseClassPair {
            prefix,
            first: c1_bytes,
            second: c2_bytes,
        } = facts.selected.stream()
    {
        let fact = facts.selected.fact();
        let prev_dir = em.dir;
        em.dir = Dir::Backward;
        let acc = em.accept_ident();
        let prefix_fn = em.emit_concat(prefix, &acc);
        em.dir = prev_dir;

        let c2_lits = c2_bytes.iter().map(|b| Literal::u8_suffixed(*b));
        let c1_tests = c1_bytes.iter().map(|b| {
            let b = Literal::u8_suffixed(*b);
            quote! { bytes[q - 1] == #b }
        });
        let body = quote! {
            // C2 needs a preceding C1 byte, so candidates start at offset ≥ 1.
            // On an empty haystack that floor is already past the end, and no
            // candidate can exist.
            if bytes.is_empty() {
                return ::core::option::Option::None;
            }
            let mut at = if start < 1 { 1 } else { start };
            loop {
                let q = #rt::scan_to(bytes, at, &[ #( #c2_lits ),* ]);
                if q >= bytes.len() {
                    return ::core::option::Option::None;
                }
                if q >= 1 && ( #( #c1_tests )||* ) {
                    #scratch_decl
                    if let ::core::option::Option::Some(s) = #prefix_fn(bytes, &mut scratch, q - 1) {
                        if s >= start {
                            return ::core::option::Option::Some(s);
                        }
                        // Overshot `start`; see the note in the reverse
                        // inner-literal arm. A shorter backward match may still
                        // start at or after `start`, so yield `start` rather
                        // than skipping this candidate.
                        return ::core::option::Option::Some(start);
                    }
                }
                at = q + 1;
            }
        };
        return NextStart::plain_body(body).via(SearchStrategy::TrailingClassPair, fact);
    }
    if let CandidateStream::ForwardClassPair {
        first: first_ranges,
        second: second_ranges,
    } = facts.selected.stream()
    {
        let fact = facts.selected.fact();
        let vector_pair = second_ranges
            .iter()
            .map(|&(lo, hi)| usize::from(hi) + 1 - usize::from(lo))
            .sum::<usize>()
            >= 20;
        let first_range_lits = first_ranges.iter().map(|&(lo, hi)| {
            let lo = Literal::u8_suffixed(lo);
            let hi = Literal::u8_suffixed(hi);
            quote! { (#lo, #hi) }
        });
        let second_definition = vector_pair.then(|| {
            quote! {
                static LEADING_PAIR_SECOND: #rt::OnceLock<#rt::RangeScanner> =
                    #rt::OnceLock::new();
            }
        });
        let find = if vector_pair {
            let second_range_lits = second_ranges.iter().map(|&(lo, hi)| {
                let lo = Literal::u8_suffixed(lo);
                let hi = Literal::u8_suffixed(hi);
                quote! { (#lo, #hi) }
            });
            let tests = second_ranges.iter().map(|&(lo, hi)| {
                let lo = Literal::u8_suffixed(lo);
                let hi = Literal::u8_suffixed(hi);
                quote! { (#lo..=#hi).contains(&byte) }
            });
            quote! {
                if bytes.len().saturating_sub(start) >= 1 << 20 {
                    let leading_pair_second = LEADING_PAIR_SECOND
                        .get_or_init(|| #rt::RangeScanner::new(
                            &[ #( #second_range_lits ),* ],
                            false,
                        ));
                    leading_pair_first.find_pair(leading_pair_second, bytes, start)
                } else {
                    let mut at = start;
                    loop {
                        let candidate = leading_pair_first.find(bytes, at)?;
                        if bytes.get(candidate + 1).is_some_and(|&byte| #( #tests )||*) {
                            return ::core::option::Option::Some(candidate);
                        }
                        at = candidate + 1;
                    }
                }
            }
        } else {
            let tests = second_ranges.iter().map(|&(lo, hi)| {
                let lo = Literal::u8_suffixed(lo);
                let hi = Literal::u8_suffixed(hi);
                quote! { (#lo..=#hi).contains(&byte) }
            });
            quote! {
                let mut at = start;
                loop {
                    let candidate = leading_pair_first.find(bytes, at)?;
                    if bytes.get(candidate + 1).is_some_and(|&byte| #( #tests )||*) {
                        return ::core::option::Option::Some(candidate);
                    }
                    at = candidate + 1;
                }
            }
        };
        return NextStart::new_hoisted(
            quote! {
                static LEADING_PAIR_FIRST: #rt::OnceLock<#rt::RangeScanner> =
                    #rt::OnceLock::new();
                #second_definition
            },
            quote! {
                let leading_pair_first = LEADING_PAIR_FIRST
                    .get_or_init(|| #rt::RangeScanner::new(
                        &[ #( #first_range_lits ),* ],
                        false,
                    ));
            },
            find,
        )
        .via(SearchStrategy::FirstSet, fact);
    }
    match facts.selected.stream() {
        CandidateStream::Forward(start) => {
            build_next_start_selected(em, root, rt, start.clone(), facts.selected.fact())
        }
        CandidateStream::Unfiltered => {
            build_next_start_selected(em, root, rt, StartOpt::None, facts.selected.fact())
        }
        _ if em.budget => match facts.forward.stream() {
            CandidateStream::Forward(start) => {
                build_next_start_selected(em, root, rt, start.clone(), facts.forward.fact())
            }
            CandidateStream::Unfiltered => {
                build_next_start_selected(em, root, rt, StartOpt::None, facts.forward.fact())
            }
            _ => build_next_start_selected(em, root, rt, StartOpt::None, RequiredFact::UNFILTERED),
        },
        _ => unreachable!("selected required candidate was lowered above"),
    }
}

/// Whether a node reads a bounded number of characters wherever it matches.
fn walk_is_bounded(node: &Node) -> bool {
    node.width().1 != crate::ast::INFINITE
        && node.max_lookbehind() != crate::ast::INFINITE
        && node.max_lookahead() != crate::ast::INFINITE
}

/// Whether the backward prefix walks from distinct literal hits overlap only in
/// bounded parts, so that one count's walks total linear work.
///
/// Every node but one must be bounded. The one may be a character loop that
/// cannot consume the literal's first character: that loop stops before the
/// previous hit, and its walk backtracks at most once per character.
fn count_prefix_walks_stay_linear(prefix: &[Node], literal: &str, case_insensitive: bool) -> bool {
    fn stops_at(node: &Node, firsts: [char; 2]) -> bool {
        match node {
            Node::Capture { child, .. } | Node::Atomic(child) => stops_at(child, firsts),
            Node::SingleLoop { unit, .. } => firsts.iter().all(|&first| match unit {
                SingleUnit::One(member) => *member != first,
                SingleUnit::Notone(excluded) => *excluded == first,
                SingleUnit::Set(class) => !class.contains(first),
            }),
            _ => false,
        }
    }
    let Some(first) = literal.chars().next() else {
        return false;
    };
    let firsts = if case_insensitive {
        [first.to_ascii_lowercase(), first.to_ascii_uppercase()]
    } else {
        [first; 2]
    };
    let mut unbounded = prefix.iter().filter(|node| !walk_is_bounded(node));
    unbounded
        .next()
        .is_none_or(|node| stops_at(node, firsts) && unbounded.next().is_none())
}
