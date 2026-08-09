//! Emission of a `RegexSet` type over hidden per-component matchers.

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use crate::ast::Node;

use super::*;

/// How generated code tests pattern `il`'s presence bit: a shift-and-test on the
/// bare word for a set that fits one, an index into the bitset otherwise.
fn present_test(n: usize, il: &Literal) -> TokenStream {
    if n <= 128 {
        quote! { present & (1u128 << #il) != 0 }
    } else {
        quote! { present.get(#il) }
    }
}

/// A pattern that has been parsed, reduced, and given an `EmitContext`, ready to be
/// emitted as a hidden component matcher of a [`RegexSet`].
pub(crate) struct SetComponent {
    /// The full emit context for this component (hidden type name, options, etc.).
    pub(crate) ctx: EmitContext,
    /// The reduced AST root (used both to emit the matcher and to extract a
    /// required-literal prefilter for the set).
    pub(crate) root: Node,
}

/// Everything needed to emit a `RegexSet` matcher.
pub(crate) struct SetEmitContext {
    /// The name of the generated set type/struct.
    pub(crate) type_name: String,
    /// Visibility of the generated set type.
    pub(crate) visibility: TokenStream,
    /// Outer attributes to place on the generated set type.
    pub(crate) attributes: TokenStream,
    /// Path to the runtime crate.
    pub(crate) runtime_path: TokenStream,
    /// The component patterns, in declaration order.
    pub(crate) components: Vec<SetComponent>,
    /// Whether the set matches byte haystacks rather than `&str`.
    pub(crate) bytes: bool,
}

/// How a set component relates to a leading-literal prefilter.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PatternKind {
    /// The whole pattern is a literal (alternation): a required literal occurring
    /// *is* a match, so no component scan is needed.
    Pure,
    /// Every match begins with a required literal, but the pattern is more than that
    /// literal: presence is necessary but the component must still verify.
    Leading,
    /// No extractable required literal: the component always runs.
    Always,
}

/// Per-component prefilter classification plus the shared needle table.
pub(super) struct SetLiteralInfo {
    pub(super) kind: Vec<PatternKind>,
    pub(super) needles: Vec<String>,
    /// Needle index -> owning pattern index.
    pub(super) needle_pattern: Vec<usize>,
    /// Whether any contributing pattern's literals are ASCII case-insensitive.
    pub(super) case_insensitive: bool,
}

/// Classify each component for the shared leading-literal prefilter (design B). A
/// pure-literal pattern is matched directly by literal presence; a pattern with a
/// required leading literal is gated on presence and then verified; anything else
/// always runs.
pub(super) fn set_literal_info(components: &[SetComponent]) -> SetLiteralInfo {
    // Classified in a first pass, because a pattern's classification depends on
    // the *set-wide* case sensitivity, which is not known until every component
    // has been seen.
    let mut classified: Vec<Option<(PatternKind, Vec<String>, bool)>> =
        Vec::with_capacity(components.len());
    let mut case_insensitive = false;

    for comp in components {
        // Pure literal: the whole (forward, capture-free) pattern is a literal set,
        // so literal presence is exactly a match. `as_pure_literal_set` already
        // guarantees a non-empty vec of non-empty needles, so no further `!is_empty`
        // filter is needed (such a filter would be an equivalent `&&`/`||` mutant).
        let pure = (!comp.ctx.right_to_left && comp.ctx.capture_count == 0)
            .then(|| as_pure_literal_set(&comp.root))
            .flatten();
        if let Some((lits, ci)) = pure
            && lits.iter().all(|l| literal_prefilter_ok(comp.ctx.bytes, l))
        {
            case_insensitive |= ci;
            classified.push(Some((PatternKind::Pure, lits, ci)));
            continue;
        }
        // Leading literal: every match begins with one of these (forward only).
        //
        // The shared `SetPrefilter` is `&str`-based, so it needs the byte-mode
        // restriction that `compute_start_opt` itself no longer applies: that
        // function now reports a byte-mode literal because its *own* consumer
        // (`Substring`) takes raw bytes. Feeding one to the set prefilter would
        // search for the literal's UTF-8 encoding instead, so a member gated on
        // `\xff` would be gated on a needle that never appears.
        let leading = if comp.ctx.right_to_left {
            None
        } else {
            match compute_start_opt(&comp.root, comp.ctx.bytes) {
                StartOpt::Literal(chars) => {
                    let s: String = chars.iter().collect();
                    (!s.is_empty() && literal_prefilter_ok(comp.ctx.bytes, &s))
                        .then_some((vec![s], false))
                }
                // `compute_start_opt` only yields `Literals` with a non-empty vec, so
                // an explicit `!literals.is_empty()` guard would be dead (its `&&`
                // mutation equivalent). Keep only the per-string emptiness check,
                // whose `!` mutation is killable (see `set_literal_info_*` tests).
                StartOpt::Literals { literals, ci } => literals
                    .iter()
                    .all(|s| !s.is_empty() && literal_prefilter_ok(comp.ctx.bytes, s))
                    .then_some((literals, ci)),
                _ => None,
            }
        };
        if let Some((lits, ci)) = leading {
            case_insensitive |= ci;
            classified.push(Some((PatternKind::Leading, lits, ci)));
            continue;
        }
        classified.push(None);
    }

    let mut kind = Vec::with_capacity(components.len());
    let mut needles = Vec::new();
    let mut needle_pattern = Vec::new();

    for (i, entry) in classified.into_iter().enumerate() {
        let Some((mut k, lits, ci)) = entry else {
            kind.push(PatternKind::Always);
            continue;
        };
        // The prefilter carries **one** case-sensitivity setting for all its
        // needles, so a case-sensitive pattern sharing a set with a
        // case-insensitive one has its needles matched more loosely than it
        // means. That is harmless for `Leading`, which verifies afterwards, but
        // `Pure` reports presence *as* the match — so `["(?i)abc", "abc"]` would
        // report both on `"ABC"`. Demote such a pattern to `Leading` and let its
        // own matcher have the last word; presence remains a sound
        // over-approximation of it.
        if k == PatternKind::Pure && ci != case_insensitive {
            k = PatternKind::Leading;
        }
        for l in lits {
            needles.push(l);
            needle_pattern.push(i);
        }
        kind.push(k);
    }

    SetLiteralInfo {
        kind,
        needles,
        needle_pattern,
        case_insensitive,
    }
}

/// Emit a complete `RegexSet` matcher: the hidden component matchers, a shared
/// leading-literal prefilter, and the set type implementing [`RegexSet`].
///
/// `is_match` ORs the components with short-circuiting, gating literal-bearing ones
/// on `any_present` (one SIMD pass rules out an all-negative haystack). `matches`
/// computes per-pattern literal presence in a single shared pass: a **pure-literal**
/// pattern is reported directly from its presence (no component scan), a
/// **leading-literal** pattern is verified only when present, and everything else
/// always runs.
pub(crate) fn emit_regex_set(ctx: &SetEmitContext) -> TokenStream {
    let set_ident = Ident::new(&ctx.type_name, Span::call_site());
    let set_module = Ident::new(
        &format!("__regexity_set_{}", ctx.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &ctx.visibility;
    let attrs = &ctx.attributes;
    let rt = &ctx.runtime_path;
    let n = ctx.components.len();
    let n_lit = Literal::usize_unsuffixed(n);
    // Byte sets implement `RegexSet<[u8]>`; text sets keep the default `str`.
    let hay = if ctx.bytes {
        quote! { [u8] }
    } else {
        quote! { str }
    };

    let lit = set_literal_info(&ctx.components);
    let has_prefilter = !lit.needles.is_empty();
    let has_pure = lit.kind.contains(&PatternKind::Pure);
    let all_pure = !lit.kind.is_empty() && lit.kind.iter().all(|kind| *kind == PatternKind::Pure);
    let filterable = |i: usize| lit.kind[i] != PatternKind::Always;

    let mut component_defs = Vec::with_capacity(n);
    let mut comp_idents = Vec::with_capacity(n);
    for (i, comp) in ctx.components.iter().enumerate() {
        if lit.kind[i] != PatternKind::Pure {
            component_defs.push(emit_regex(&comp.root, &comp.ctx));
        }
        comp_idents.push(Ident::new(&comp.ctx.type_name, Span::call_site()));
    }

    // Components with no usable literal are the ones that currently scan the
    // haystack once each. Where two or more of them are a plain bounded sequence
    // of ASCII classes, one Shift-And pass answers all of them together. Only
    // those components are offered: a component the shared prefilter can rule out
    // in a single SIMD pass must keep that path, which resolves a non-matching
    // haystack far faster than reading every byte.
    let sa = shift_and::plan(
        ctx.components
            .iter()
            .enumerate()
            .filter(|(i, _)| !filterable(*i))
            .map(|(i, c)| (i, &c.root)),
        ctx.bytes,
    );
    let packed = |i: usize| {
        sa.as_ref()
            .is_some_and(|p| p.patterns.iter().any(|pp| pp.index == i))
    };
    let (sa_module, sa_any, sa_matches) = match &sa {
        None => (quote! {}, quote! {}, quote! {}),
        Some(plan) => {
            let module = Ident::new(
                &format!("__regexity_sa_{}", ctx.type_name.to_lowercase()),
                Span::call_site(),
            );
            let entries = plan.table.iter().map(|m| Literal::u64_suffixed(*m));
            let init = Literal::u64_suffixed(plan.init);
            let ends = Literal::u64_suffixed(plan.ends());
            // A packing whose classes all stop at ASCII keeps the byte-stepped
            // pass; only one that reaches past ASCII pays for decoding, and then
            // `WIDE` answers just the characters `B` cannot.
            let (wide_fn, any_call, matches_call) = if plan.wide.is_empty() {
                (
                    quote! {},
                    quote! {
                        #rt::shift_and_any(
                            #rt::Haystack::as_bytes(h),
                            &#module::B,
                            #module::INIT,
                            #module::ENDS,
                        )
                    },
                    quote! {
                        let packed = #rt::shift_and_matches(
                            #rt::Haystack::as_bytes(h),
                            &#module::B,
                            #module::INIT,
                            #module::ENDS,
                        );
                    },
                )
            } else {
                let em = Emitter::new(rt.clone(), Dir::Forward, 0);
                let arms = plan.wide.iter().map(|(bit, cc)| {
                    let test = em.class_test(cc, &quote! { c });
                    let one = Literal::u64_suffixed(1u64 << bit);
                    quote! { if #test { m |= #one; } }
                });
                (
                    quote! {
                        #[inline]
                        pub fn wide(c: char) -> u64 {
                            let mut m = 0u64;
                            #( #arms )*
                            m
                        }
                    },
                    quote! {
                        #rt::shift_and_any_utf8(
                            h,
                            &#module::B,
                            #module::INIT,
                            #module::ENDS,
                            #module::wide,
                        )
                    },
                    quote! {
                        let packed = #rt::shift_and_matches_utf8(
                            h,
                            &#module::B,
                            #module::INIT,
                            #module::ENDS,
                            #module::wide,
                        );
                    },
                )
            };
            let gen_attr = generated_code_attr();
            (
                quote! {
                    #gen_attr
                    mod #module {
                        pub const B: [u64; 256] = [ #( #entries ),* ];
                        pub const INIT: u64 = #init;
                        pub const ENDS: u64 = #ends;
                        #wide_fn
                    }
                },
                any_call,
                matches_call,
            )
        }
    };

    // A hidden module holds the lazily-built shared prefilter, reused by both
    // `is_match` (coarse `any_present` gate) and `matches` (per-pattern `presence`).
    let prefilter_module = if has_prefilter {
        let needle_lits = lit.needles.iter().map(|s| Literal::string(s));
        let pat_lits = lit
            .needle_pattern
            .iter()
            .map(|&p| Literal::usize_unsuffixed(p));
        let ci = lit.case_insensitive;
        let gen_attr = generated_code_attr();
        quote! {
            #gen_attr
            mod #set_module {
                pub static PREFILTER: #rt::OnceLock<#rt::SetPrefilter> = #rt::OnceLock::new();
                #[inline]
                pub fn get() -> &'static #rt::SetPrefilter {
                    PREFILTER.get_or_init(|| #rt::SetPrefilter::new(
                        &[ #( #needle_lits ),* ],
                        &[ #( #pat_lits ),* ],
                        #n_lit,
                        #ci,
                    ))
                }
            }
        }
    } else {
        quote! {}
    };

    // is_match: OR of the components with short-circuiting; literal-bearing patterns
    // are gated on `any_present` so an all-negative haystack costs one SIMD pass.
    let is_match_init = if all_pure {
        quote! { let any_present = #set_module::get().any_present(#rt::Haystack::as_bytes(h)); }
    } else if has_pure && n <= 128 {
        quote! { let present = #set_module::get().presence_word(#rt::Haystack::as_bytes(h)); }
    } else if has_pure {
        quote! { let present = #set_module::get().presence(#rt::Haystack::as_bytes(h)); }
    } else if has_prefilter {
        quote! { let any_present = #set_module::get().any_present(#rt::Haystack::as_bytes(h)); }
    } else {
        quote! {}
    };
    let is_match_body = if all_pure {
        quote! { any_present }
    } else if comp_idents.is_empty() {
        quote! { false }
    } else {
        // The packed components answer together, so they contribute one term
        // rather than one each, and it goes last: the prefilter-gated terms are
        // the cheap ones on a non-matching haystack.
        let mut terms: Vec<TokenStream> = comp_idents
            .iter()
            .enumerate()
            .filter(|(i, _)| !packed(*i))
            .map(|(i, id)| {
                let il = Literal::usize_unsuffixed(i);
                match lit.kind[i] {
                    PatternKind::Pure => present_test(n, &il),
                    PatternKind::Leading if has_pure => {
                        let test = present_test(n, &il);
                        quote! { (#test && #rt::Regex::is_match(&#id, h)) }
                    }
                    PatternKind::Leading => {
                        quote! { (any_present && #rt::Regex::is_match(&#id, h)) }
                    }
                    PatternKind::Always => quote! { #rt::Regex::is_match(&#id, h) },
                }
            })
            .collect();
        if sa.is_some() {
            terms.push(sa_any);
        }
        quote! { #( #terms )||* }
    };

    // matches: one shared per-pattern presence pass drives the result.
    let matches_init = if has_prefilter {
        // A set that fits one word reads its presence bits from a register; a
        // larger one pays for a bitset it can index.
        if n <= 128 {
            quote! { let present = #set_module::get().presence_word(#rt::Haystack::as_bytes(h)); }
        } else {
            quote! { let present = #set_module::get().presence(#rt::Haystack::as_bytes(h)); }
        }
    } else {
        quote! {}
    };
    let match_stmts = comp_idents.iter().enumerate().map(|(i, id)| {
        let il = Literal::usize_unsuffixed(i);
        if let Some(plan) = &sa
            && let Some(pp) = plan.patterns.iter().find(|pp| pp.index == i)
        {
            let bit = Literal::u64_suffixed(1u64 << pp.end_bit);
            return quote! {
                if packed & #bit != 0 { out.set(#il); }
            };
        }
        match lit.kind[i] {
            PatternKind::Pure => {
                let test = present_test(n, &il);
                quote! { if #test { out.set(#il); } }
            }
            PatternKind::Leading => {
                let test = present_test(n, &il);
                quote! { if #test && #rt::Regex::is_match(&#id, h) { out.set(#il); } }
            }
            PatternKind::Always => quote! {
                if #rt::Regex::is_match(&#id, h) { out.set(#il); }
            },
        }
    });

    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_set(ctx.components.len()));
    quote! {
        #( #component_defs )*

        #prefilter_module

        #sa_module

        #doc
        #attrs
        #derives
        #vis struct #set_ident;

        #gen_attr
        impl #rt::RegexSet<#hay> for #set_ident {
            fn len(&self) -> usize {
                #n_lit
            }

            fn is_match(&self, haystack: impl ::core::convert::AsRef<#hay>) -> bool {
                let h = haystack.as_ref();
                #is_match_init
                #is_match_body
            }

            fn matches(&self, haystack: impl ::core::convert::AsRef<#hay>) -> #rt::SetMatches {
                let h = haystack.as_ref();
                #matches_init
                #sa_matches
                let mut out = #rt::SetMatches::new(#n_lit);
                #( #match_stmts )*
                out
            }
        }
    }
}
