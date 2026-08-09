//! Assembly of the `next_start` skip function and the module items it needs,
//! including the backward prefix matcher for the reverse inner-literal path.

use proc_macro2::{Literal, TokenStream};
use quote::quote;

use crate::ast::Node;

use super::*;

/// Build module-level definitions and `next_start`, adding a backward prefix
/// matcher when the reverse inner-literal optimization applies.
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

        let prev_dir = em.dir;
        em.dir = Dir::Backward;
        let acc = em.accept_ident();
        let prefix_fn = em.emit_concat(prefix, &acc);
        em.dir = prev_dir;

        let needle = literal_needle(em.bytes, &literal);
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
                    static SUBSTR: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                },
                quote! { let f = SUBSTR.get_or_init(|| #rt::Substring::new(#raw)); },
                quote! { f.find(bytes, at) },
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
        let branch_fns: Vec<_> = branches
            .iter()
            .map(|branch| em.emit(branch, &acc_f))
            .collect();
        let branch_checks = branch_fns.iter().enumerate().map(|(index, branch_fn)| {
            let index = Literal::usize_unsuffixed(index);
            quote! { #index => #branch_fn(bytes, &mut scratch, lp).is_some(), }
        });
        let prev_dir = em.dir;
        em.dir = Dir::Backward;
        let acc = em.accept_ident();
        let prefix_fn = em.emit_concat(prefix, &acc);
        em.dir = prev_dir;

        let literal_tokens = literals.iter().map(|literal| Literal::string(literal));
        let defs = quote! {
            static INNER_SET: #rt::OnceLock<#rt::LiteralSet> = #rt::OnceLock::new();
        };
        let prep = quote! {
            let inner_set = INNER_SET.get_or_init(||
                #rt::LiteralSet::new_nfa(&[ #( #literal_tokens ),* ], #ci)
            );
        };
        let body = quote! {
            let mut at = start;
            loop {
                let (lp, _, pattern) = match inner_set.find_pattern(bytes, at) {
                    ::core::option::Option::Some(found) => found,
                    ::core::option::Option::None => return ::core::option::Option::None,
                };
                #scratch_decl
                let branch_matches = match pattern {
                    #( #branch_checks )*
                    _ => false,
                };
                if !branch_matches {
                    at = lp + 1;
                    continue;
                }
                match #prefix_fn(bytes, &mut scratch, lp) {
                    ::core::option::Option::Some(s) if s >= start => {
                        return ::core::option::Option::Some(s);
                    }
                    ::core::option::Option::Some(_) => {
                        return ::core::option::Option::Some(start);
                    }
                    ::core::option::Option::None => { at = lp + 1; }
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
    build_next_start(em, root, rt)
}
