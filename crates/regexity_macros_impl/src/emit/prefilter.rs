//! Assembly of the `next_start` skip function and the module items it needs,
//! including the backward prefix matcher for the reverse inner-literal path.

use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

use crate::ast::{Node, SingleUnit};

use super::*;

type AsciiClassPair = (Vec<(u8, u8)>, Vec<(u8, u8)>);

fn relax_prefilter_atomicity(node: &Node) -> Node {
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

fn fixed_prefilter_width(node: &Node) -> Option<usize> {
    match node {
        Node::Empty | Node::Boundary(_) | Node::Anchor(_) => Some(0),
        Node::One(_) | Node::Notone(_) | Node::Set(_) => Some(1),
        Node::Multi(s) => Some(s.chars().count()),
        Node::SingleLoop { min, max, .. } if min == max => Some(*min as usize),
        Node::Capture { child, .. } | Node::Atomic(child) => fixed_prefilter_width(child),
        Node::Concatenate(children) => children.iter().try_fold(0usize, |width, child| {
            width.checked_add(fixed_prefilter_width(child)?)
        }),
        _ => None,
    }
}

fn fixed_offset_folded_needle(node: &Node) -> Option<(usize, String)> {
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
        offset = offset.checked_add(fixed_prefilter_width(child)?)?;
    }
    None
}

fn fixed_offset_scan(em: &mut Emitter, node: &Node, rt: &TokenStream) -> Option<NextStart> {
    let (offset, needle) = fixed_offset_folded_needle(node)?;
    let cell = em.fresh("offset_prefilter");
    let finder = em.fresh("offset_finder");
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
        .via(SearchStrategy::ReverseInner { precheck: false }),
    )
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

fn leading_ascii_class_pair(root: &Node) -> Option<AsciiClassPair> {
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

pub(super) fn emit_next_start(
    em: &mut Emitter,
    root: &Node,
    rt: &TokenStream,
    heuristics: bool,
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
        .via(SearchStrategy::Disabled);
    }
    if let Node::Alternate(branches) = root
        && branches.len() >= 16
    {
        let (leading, inner): (Vec<_>, Vec<_>) = branches.iter().cloned().partition(|branch| {
            extract_lit_variants(branch).is_some_and(|variants| {
                variants.iter().all(|(literal, _)| {
                    !literal.is_empty()
                        && literal_prefilter_ok(em.bytes, &literal.iter().collect::<String>())
                })
            })
        });
        if leading.len() >= 8 && (1..=32).contains(&inner.len()) {
            let leading_root = Node::Alternate(leading);
            let leading_scan = emit_next_start(em, &leading_root, rt, true);
            let inner_scans = inner
                .iter()
                .map(|branch| {
                    let relaxed = relax_prefilter_atomicity(branch);
                    let scan = emit_next_start(em, &relaxed, rt, true);
                    if matches!(scan.strategy, SearchStrategy::ReverseInner { .. }) {
                        Some(scan)
                    } else {
                        fixed_offset_scan(em, branch, rt)
                    }
                })
                .collect::<Option<Vec<_>>>();
            if matches!(
                leading_scan.strategy,
                SearchStrategy::Literal | SearchStrategy::Literals
            ) && let Some(inner_scans) = inner_scans
            {
                let scans = std::iter::once(leading_scan)
                    .chain(inner_scans)
                    .collect::<Vec<_>>();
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
                .via(SearchStrategy::PartitionedLiterals);
            }
        }
    }
    if let Some(plan) = shift_and::plan_line(root, em.line_terminator)
        && plan.patterns[0].end_bit >= 15
    {
        let entries = plan.table.iter().map(|mask| Literal::u64_suffixed(*mask));
        let init = Literal::u64_suffixed(plan.init);
        let end_bit = plan.patterns[0].end_bit;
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
        .via(SearchStrategy::ShiftAnd);
    }
    // Matcher chains reached from a prefilter run once per candidate position, so
    // they get a table that records nothing rather than one allocated per candidate.
    let scratch_decl = em.scratch_decl(rt);
    // Reverse inner-literal: find a required literal, walk the prefix backward to a
    // candidate start, then let the forward matcher verify.
    // No byte-mode restriction here: `Substring` takes raw bytes, so the literal is
    // encoded as what it means rather than converted to UTF-8 and given up on.
    if let Some((prefix, literal, from_lit)) = detect_reverse_inner(root) {
        // Forward pre-check for the literal and suffix; prunes failed candidates
        // before the costlier backward prefix walk. Absent when the suffix reads
        // capture state the pre-check does not have -- see `detect_reverse_inner`.
        let precheck_kept = from_lit.is_some();
        let precheck = from_lit.map(|from_lit| {
            let acc_f = em.accept_ident();
            let suffix_fn = em.emit_concat(from_lit, &acc_f);
            quote! {
                if #suffix_fn(bytes, &mut scratch, lp).is_none() {
                    at = lp + 1;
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

        let needle = literal_needle(em.bytes, &literal);
        let finder_cell = em.fresh("inner_substr");
        let finder = em.fresh("inner_finder");
        let (defs, prep, find) = if let [byte] = needle.as_slice() {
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
        let body = quote! {
            let mut at = start;
            loop {
                let lp = match #find {
                    ::core::option::Option::Some(l) => l,
                    ::core::option::Option::None => return ::core::option::Option::None,
                };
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
                    ::core::option::Option::None => { at = lp + 1; }
                }
            }
        };
        return NextStart::new_hoisted(defs, prep, body).via(SearchStrategy::ReverseInner {
            precheck: precheck_kept,
        });
    }

    if let Some((prefix, branches, literals, ci)) = detect_reverse_inner_set(root) {
        let acc_f = em.accept_ident();
        let confirmed_suffixes = (!ci && !em.bytes)
            .then(|| {
                branches
                    .iter()
                    .zip(&literals)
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
                (
                    quote! {
                        static INNER_SET: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
                    },
                    quote! {
                        let inner_set = INNER_SET.get_or_init(||
                            #rt::LiteralSet::new_nfa(&[ #( #literal_tokens ),* ], #ci)
                        );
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
                            .min_by_key(|&(_, byte)| byte_freq(byte))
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
                let stop_sets = stops
                    .chunks(3)
                    .map(Literal::byte_string)
                    .collect::<Vec<_>>();
                let scan_vars = (0..stop_sets.len())
                    .map(|index| format_ident!("inner_hit_{index}"))
                    .collect::<Vec<_>>();
                let initial_scans = scan_vars.iter().zip(&stop_sets).map(
                    |(var, stops)| quote! { let mut #var = #rt::scan_to(bytes, start, #stops); },
                );
                let minimum = scan_vars.iter().map(|var| quote! { .min(#var) });
                let advances = scan_vars
                    .iter()
                    .zip(&stop_sets)
                    .map(|(var, stops)| {
                        quote! {
                            if #var == hit {
                                #var = #rt::scan_to(bytes, hit + 1, #stops);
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
                    |(index, (literal, &(offset, _)))| {
                        let bit = Literal::u128_unsuffixed(1u128 << index);
                        let collision = collides[index];
                        let index = Literal::usize_unsuffixed(index);
                        let offset = Literal::usize_unsuffixed(offset);
                        let literal = Literal::byte_string(literal.as_bytes());
                        let untried = if collision {
                            quote! { tried & #bit == 0 && }
                        } else {
                            quote! {}
                        };
                        quote! {
                            if #untried hit >= #offset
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
                    quote! {},
                    quote! {},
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
        return NextStart::new_hoisted(defs, prep, body).via(SearchStrategy::ReverseInnerSet);
    }

    // Trailing class-pair anchor: for suffix `C1 C2`, scan C2 and reject hits whose
    // preceding byte is not in selective C1 before backward-prefix and forward checks.
    if let Some((prefix, c1_bytes, c2_bytes)) = detect_trailing_classpair(root) {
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
        return NextStart::plain_body(body).via(SearchStrategy::TrailingClassPair);
    }
    if let Some((first_ranges, second_ranges)) = leading_ascii_class_pair(root) {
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
        .via(SearchStrategy::FirstSet);
    }
    build_next_start(em, root, rt)
}
