//! The body of the `next_start` skip function, which decides which haystack
//! positions are worth attempting a match from.

use proc_macro2::{Ident, Literal, TokenStream};
use quote::quote;

use crate::ast::Node;

use super::*;

/// The three pieces of an emitted start scanner.
///
/// `prep` exists so that resolving a `OnceLock`-held prefilter -- an atomic
/// acquire load and an initialised check -- happens once per search rather than
/// once per candidate position. `run_forward` calls the scanner at every
/// candidate, so a probe left in `body` is paid on each one for a value that
/// cannot change during a search.
pub(super) struct NextStart {
    /// Which strategy produced this scanner, reported by whichever site built
    /// it so that the answer comes from the decision itself rather than from a
    /// second reading of the same predicates.
    pub(super) strategy: SearchStrategy,
    /// The normalized candidate fact that selected and produced this scanner.
    pub(super) required: RequiredFact,
    /// Module-level items, typically the `OnceLock` statics.
    pub(super) defs: TokenStream,
    /// Statements run once per search, before the candidate loop. May bind names
    /// that `body` uses.
    pub(super) prep: TokenStream,
    /// The scanner proper, over `bytes` and `start`.
    pub(super) body: TokenStream,
}

impl NextStart {
    /// A scanner with no module items and nothing to resolve up front, for use
    /// from the sibling [`prefilter`](super::prefilter) module.
    pub(super) fn plain_body(body: TokenStream) -> Self {
        Self::plain(body)
    }

    /// A scanner whose `OnceLock` probe is hoisted into `prep`, for use from the
    /// sibling [`prefilter`](super::prefilter) module.
    pub(super) fn new_hoisted(defs: TokenStream, prep: TokenStream, body: TokenStream) -> Self {
        Self::new(defs, prep, body)
    }

    /// A scanner with no module items and nothing to resolve up front.
    fn plain(body: TokenStream) -> Self {
        Self {
            // Overwritten by the site that knows; `None` is the honest default
            // for a scanner that narrows nothing.
            strategy: SearchStrategy::None,
            required: RequiredFact::UNFILTERED,
            defs: TokenStream::new(),
            prep: TokenStream::new(),
            body,
        }
    }

    fn new(defs: TokenStream, prep: TokenStream, body: TokenStream) -> Self {
        Self {
            strategy: SearchStrategy::None,
            required: RequiredFact::UNFILTERED,
            defs,
            prep,
            body,
        }
    }

    /// Record which strategy built this scanner.
    pub(super) fn via(mut self, strategy: SearchStrategy, required: RequiredFact) -> Self {
        self.strategy = strategy;
        self.required = required;
        self
    }
}

/// Prepare a scanner choice for repeated calls over one immutable haystack.
///
/// Each search builds a fresh factory before the haystack is available, so the
/// choice is initialized lazily. Inspecting the whole haystack keeps it valid
/// independently of the candidate offset.
pub(super) fn prepare_folded_ascii_finder(
    rt: &TokenStream,
    folded_cell: &Ident,
    finder: &Ident,
    literal: &str,
) -> TokenStream {
    let mask = literal.bytes().fold(0u128, |mask, byte| {
        mask | (1u128 << byte.to_ascii_lowercase())
    });
    let mask = Literal::u128_suffixed(mask);
    let literal = Literal::string(literal);
    quote! {
        let #finder = {
            let selected = ::core::cell::OnceCell::new();
            move |bytes: &[u8]| {
                *selected.get_or_init(|| {
                    if #rt::contains_folded_ascii_lead(bytes, #mask) {
                        ::core::option::Option::Some(
                            #folded_cell.get_or_init(|| #rt::FoldedPrefilter::new(#literal))
                        )
                    } else {
                        ::core::option::Option::None
                    }
                })
            }
        };
    }
}

/// Build the module-level defs, the per-search preparation, and the body of the
/// `next_start` skip function.
pub(super) fn build_next_start_selected(
    outer: &Emitter,
    root: &Node,
    rt: &TokenStream,
    opt: StartOpt,
    required: RequiredFact,
) -> NextStart {
    // A scratch forward emitter for `class_test`, inheriting the byte mode that
    // decides how a candidate byte is read.
    let mut em = Emitter::new(rt.clone(), Dir::Forward, 0);
    em.bytes = outer.bytes;
    let line_terminator = Literal::u8_unsuffixed(outer.line_terminator);
    // Named once, from the same value the arms below are chosen by, so the
    // reported strategy cannot disagree with the emitted one.
    let strategy = match &opt {
        StartOpt::AnchoredStart => SearchStrategy::AnchoredStart,
        StartOpt::LineStart => SearchStrategy::LineStart,
        StartOpt::Literal(_) => SearchStrategy::Literal,
        StartOpt::Literals { .. } => SearchStrategy::Literals,
        StartOpt::FirstSet(_) => SearchStrategy::FirstSet,
        StartOpt::ClassRun { .. } => SearchStrategy::ClassRun,
        StartOpt::CharClassRun { .. } => SearchStrategy::CharClassRun,
        StartOpt::None => SearchStrategy::None,
    };
    match opt {
        StartOpt::AnchoredStart => NextStart::plain(quote! {
            if start == 0 {
                ::core::option::Option::Some(0)
            } else {
                ::core::option::Option::None
            }
        }),
        StartOpt::LineStart => NextStart::plain(quote! {
            if start == 0 {
                ::core::option::Option::Some(0)
            } else {
                let line_end = #rt::scan_to(bytes, start - 1, &[#line_terminator]);
                (line_end < bytes.len()).then_some(line_end + 1)
            }
        }),
        StartOpt::Literal(lit) => {
            // SIMD substring search via a reused memmem Finder (built once).
            // `Substring` searches raw bytes, so a byte-mode literal is encoded as
            // the bytes it means rather than as UTF-8 — which is what lets a
            // non-ASCII byte-mode literal (`\x89PNG`) have a prefilter at all.
            let s: String = lit.iter().collect();
            let raw = Literal::byte_string(&literal_needle(em.bytes, &s));
            NextStart::new(
                quote! {
                    static SUBSTR: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                },
                quote! { let f = SUBSTR.get_or_init(|| #rt::Substring::new(#raw)); },
                quote! { f.find(bytes, start) },
            )
        }
        StartOpt::Literals { literals, ci } => {
            if literals.len() == 1 && ci && literals[0].len() == 1 {
                let mut variants = crate::char_class::case_variants(char::from(literals[0].as_bytes()[0]));
                if em.bytes {
                    variants.retain(char::is_ascii);
                }
                let mut leads: Vec<u8> = variants
                    .iter()
                    .map(|character| character.encode_utf8(&mut [0; 4]).as_bytes()[0])
                    .collect();
                leads.sort_unstable();
                leads.dedup();
                let leads = leads.iter().map(|&byte| Literal::u8_unsuffixed(byte));
                if variants.iter().all(char::is_ascii) {
                    NextStart::plain(quote! {
                        #rt::find_byte_set(bytes, start, &[#(#leads),*])
                    })
                } else {
                    let read = em.read_char(&quote!(p));
                    let members = variants.iter().map(|&character| Literal::character(character));
                    NextStart::plain(quote! {
                        let mut probe = start;
                        loop {
                            let p = #rt::find_byte_set(bytes, probe, &[#(#leads),*])?;
                            #read
                            if matches!(ch, #(#members)|*) {
                                return ::core::option::Option::Some(p);
                            }
                            probe = p + clen;
                        }
                    })
                }
            } else if literals.len() == 1 && ci && literals[0].is_ascii() {
                // Single case-insensitive literal: two-probe SIMD scan on rare needle
                // positions, followed by ASCII case-insensitive verification. `k`
                // and `s` also fold to non-ASCII scalars, so switch to the complete
                // folded scanner only when the haystack actually contains one.
                // Cache that immutable choice across verifier retries.
                let lit = Literal::string(&literals[0]);
                let folded_cell = em.fresh("folded_find");
                let folded_finder = em.fresh("folded_finder");
                let folded_prep =
                    prepare_folded_ascii_finder(rt, &folded_cell, &folded_finder, &literals[0]);
                NextStart::new(
                    quote! {
                        static CIFIND: #rt::OnceLock<#rt::CiSubstring> = #rt::OnceLock::new();
                        static #folded_cell: #rt::OnceLock<#rt::FoldedPrefilter> =
                            #rt::OnceLock::new();
                    },
                    quote! {
                        let f = CIFIND.get_or_init(|| #rt::CiSubstring::new(#lit));
                        #folded_prep
                    },
                    quote! {
                        bytes.get(start..)?;
                        match #folded_finder(bytes) {
                            ::core::option::Option::Some(folded) => folded.find(bytes, start),
                            ::core::option::Option::None => f.find(bytes, start),
                        }
                    },
                )
            } else if literals.len() == 1 && ci {
                let lit = Literal::string(&literals[0]);
                NextStart::new(
                    quote! {
                        static FOLDED_FIND: #rt::OnceLock<#rt::FoldedPrefilter> =
                            #rt::OnceLock::new();
                    },
                    quote! {
                        let f = FOLDED_FIND
                            .get_or_init(|| #rt::FoldedPrefilter::new(#lit));
                    },
                    quote! { f.find(bytes, start) },
                )
            } else {
                // Multiple leading literals: Aho-Corasick/Teddy prefilter, built once.
                let lits = literals.iter().map(|s| Literal::string(s));
                NextStart::new(
                    quote! {
                        static PREFILTER: #rt::OnceLock<#rt::Prefilter> = #rt::OnceLock::new();
                    },
                    quote! {
                        let pf = PREFILTER.get_or_init(|| #rt::Prefilter::new(&[ #( #lits ),* ], #ci));
                    },
                    quote! { pf.find(bytes, start) },
                )
            }
        }
        StartOpt::FirstSet(classes) => {
            // If the first set is ≤3 concrete ASCII bytes, scan for them with a
            // single SIMD memchr/2/3 instead of a byte-by-byte classifier loop.
            if let Some(bytes) = first_set_bytes(&classes) {
                let lits = bytes.iter().map(|b| Literal::u8_suffixed(*b));
                return NextStart::plain(quote! {
                        let i = #rt::scan_to(bytes, start, &[ #( #lits ),* ]);
                        if i < bytes.len() {
                            ::core::option::Option::Some(i)
                        } else {
                            ::core::option::Option::None
                        }
                });
            }
            // A wholly non-ASCII set has no ASCII ranges to scan, so the range
            // scanner below would reduce to "stop at every high byte" and decode
            // one character per candidate. Search for the members' UTF-8
            // encodings instead, which narrows on real bytes rather than on "is
            // not ASCII".
            //
            // The result needs no verification. `firstset_utf8_needles` returns
            // the *exact* members — single characters only, no negation, no set
            // operations, no builtins — so each needle is one member's encoding
            // and a hit at `p` is that member occurring at `p`. That holds in
            // byte mode too: the needle bytes are themselves a well-formed
            // encoding, so whatever surrounds them cannot make the hit mean
            // something else. An earlier revision decoded and re-tested the
            // class here to be conservative; the branch turned out to be
            // unreachable, and an unreachable branch is worse than none.
            if !em.bytes
                && let Some(needles) = firstset_utf8_needles(&classes).filter(|needles| {
                    crate::reduce::min_length(root) >= MIN_LEN_FOR_UTF8_NEEDLES
                        || needles.len() <= 3
                })
            {
                let lits = needles.iter().map(|s| Literal::string(s));
                let defs = quote! {
                    static NEEDLES: #rt::OnceLock<#rt::Prefilter> = #rt::OnceLock::new();
                };
                return NextStart::new(
                    defs,
                    quote! {
                        let pf = NEEDLES.get_or_init(|| #rt::Prefilter::new(&[ #( #lits ),* ], false));
                    },
                    quote! { pf.find(bytes, start) },
                );
            }
            // SIMD range scan over ASCII members; high-byte candidates are decoded
            // and checked with the full class test.
            if let Some((ranges, include_high)) = firstset_ranges(&classes) {
                let range_lit = |(lo, hi): &(u8, u8)| {
                    let lo = Literal::u8_suffixed(*lo);
                    let hi = Literal::u8_suffixed(*hi);
                    quote! { (#lo, #hi) }
                };
                let range_lits2 = ranges.iter().map(range_lit);
                let range_lits = ranges.iter().map(|(lo, hi)| {
                    let lo = Literal::u8_suffixed(*lo);
                    let hi = Literal::u8_suffixed(*hi);
                    quote! { (#lo, #hi) }
                });
                let defs = quote! {
                    static SCANNER: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                };
                let prep = quote! {
                    let sc = SCANNER.get_or_init(|| #rt::RangeScanner::new(&[ #( #range_lits ),* ], #include_high));
                };
                if !include_high {
                    // ASCII-only class: every scanner hit is an exact member.
                    return NextStart::new(defs, prep, quote! { sc.find(bytes, start) });
                }
                // Unlike the literal arms, the high-byte scanner is *not* hoisted
                // into `prep`: it drives an inner loop, so the probe is already
                // paid once per call rather than once per candidate, and moving
                // it into a closure capture cost `class/nonascii-*` and
                // `class/range-high` 3% in retired instructions -- the capture
                // is an indirection where the local was a value the optimiser
                // could keep in a register.
                let prep = TokenStream::new();
                let init = quote! {
                    let sc = SCANNER.get_or_init(|| #rt::RangeScanner::new(&[ #( #range_lits2 ),* ], #include_high));
                };
                let tests = classes.iter().map(|cc| em.class_test(cc, &quote!(ch)));
                let test = quote! { #( (#tests) )||* };
                let read_at_p = em.read_char(&quote!(p));
                return NextStart::new(
                    defs,
                    prep,
                    quote! {
                        #init
                        let mut s = start;
                        loop {
                            match sc.find(bytes, s) {
                                ::core::option::Option::Some(p) => {
                                    let b = bytes[p];
                                    if b < 0x80 {
                                        return ::core::option::Option::Some(p);
                                    }
                                    #read_at_p
                                    if #test {
                                        return ::core::option::Option::Some(p);
                                    }
                                    s = p + clen;
                                }
                                ::core::option::Option::None => return ::core::option::Option::None,
                            }
                        }
                    },
                );
            }
            let tests = classes.iter().map(|cc| em.class_test(cc, &quote!(ch)));
            let test = quote! { #( (#tests) )||* };
            let read_at_s = em.read_char(&quote!(s));
            NextStart::plain(quote! {
                    let mut s = start;
                    while s < bytes.len() {
                        #read_at_s
                        if #test {
                            return ::core::option::Option::Some(s);
                        }
                        s += clen;
                    }
                    ::core::option::Option::None
            })
        }
        StartOpt::CharClassRun { class, min } => {
            // A run scan in decoded characters, for the class the byte scan
            // refused.
            //
            // The whole value is in the skip. If the member run that starts at
            // `s` is `n < min` characters long, then the run starting at any
            // character inside it is shorter still, so every one of those
            // positions fails for the same reason and the next candidate is the
            // character *after* the one that stopped it. That is what makes the
            // scan visit each character a bounded number of times where the
            // unscanned search visits it `min` times.
            //
            // The count is bounded at `min` for the same reason the byte scan
            // bounds its window: counting a run to its true end would be
            // quadratic on a haystack that is one long run, and nothing is lost
            // by stopping, because the only outcome that skips is a short run
            // and a short run ends within the bound.
            //
            let unicode_letter = is_unicode_letter_class(&class);
            let test = if unicode_letter {
                quote! { is_letter }
            } else {
                em.class_test(&class, &quote!(ch))
            };
            let read_at_s = if unicode_letter {
                quote! {
                    let (is_letter, clen) = #rt::classify_unicode_letter(bytes, s);
                }
            } else {
                em.read_char(&quote!(s))
            };
            let read_at_p = if unicode_letter {
                quote! {
                    let (is_letter, clen) = #rt::classify_unicode_letter(bytes, p);
                }
            } else {
                em.read_char(&quote!(p))
            };
            let min = Literal::u32_unsuffixed(min);
            let found = if outer.fuse_run_end {
                quote! { ::core::option::Option::Some((s, p)) }
            } else {
                quote! { ::core::option::Option::Some(s) }
            };
            NextStart::plain(quote! {
                let mut s = start;
                'outer: while s < bytes.len() {
                    #read_at_s
                    if !(#test) {
                        s += clen;
                        continue;
                    }
                    // `s` opens a run. Count up to `min` characters of it.
                    let mut p = s + clen;
                    let mut n = 1u32;
                    while n < #min {
                        if p >= bytes.len() {
                            // The haystack ends inside a run that is too short,
                            // and every later start is shorter again.
                            return ::core::option::Option::None;
                        }
                        #read_at_p
                        if !(#test) {
                            // Short run: skip the whole of it and the character
                            // that ended it.
                            s = p + clen;
                            continue 'outer;
                        }
                        p += clen;
                        n += 1;
                    }
                    return #found;
                }
                ::core::option::Option::None
            })
        }
        StartOpt::ClassRun {
            ranges,
            include_high,
            min,
            variable,
        } => {
            let range_lits = ranges.iter().map(|(lo, hi)| {
                let lo = Literal::u8_suffixed(*lo);
                let hi = Literal::u8_suffixed(*hi);
                quote! { (#lo, #hi) }
            });
            // Membership inline rather than as a call into the scanner, because
            // the overwhelmingly common case is that the byte already in hand is
            // a member: in prose and in log traffic almost every rejected run is
            // followed within a byte or two by the next one.
            //
            // Inline, but as a 256-byte lookup table rather than as a chain of
            // range compares. The ranges are known here, so the table is a
            // `static` with no initialisation cost, and the test is one load and
            // one branch however many ranges the class has. That matters because
            // this scan spends nearly all its time on this one test -- the
            // window walk crosses members a byte at a time by construction, so
            // its cost is exactly the per-byte membership cost. Replacing the
            // chain with the table halved or better every `run/*` case and took
            // `rebar/words-long-en` (`\b[0-9A-Za-z_]{12,}\b` over English
            // prose, four ranges, nearly every byte a member) down 60.6%.
            //
            // The table is 256 bytes of read-only data per class, and it is not
            // a `.text` cost: it made `run/min-8` 160 bytes *smaller* there than
            // the compare chain did.
            let table = (0u16..256).map(|b| {
                let b = b as u8;
                let is = if include_high && b >= 0x80 {
                    true
                } else {
                    ranges.iter().any(|(lo, hi)| b >= *lo && b <= *hi)
                };
                quote! { #is }
            });
            let member_decl = quote! {
                static MEMBER: [bool; 256] = [ #( #table ),* ];
            };
            let member = quote! { |b: u8| MEMBER[b as usize] };
            let use_vector_run = variable && min >= 8;
            let min = Literal::usize_unsuffixed(min as usize);
            let defs = if use_vector_run {
                quote! {
                    static RUN: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                }
            } else {
                quote! {
                    static RUN: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    #member_decl
                }
            };
            let body = if use_vector_run {
                quote! {
                    run.find_run(bytes, start, #min)
                }
            } else {
                quote! {
                    let member = #member;
                    let mut i = start;
                    loop {
                        let s = if i < bytes.len() && member(bytes[i]) {
                            i
                        } else {
                            match run.find(bytes, i) {
                                ::core::option::Option::Some(p) => p,
                                ::core::option::Option::None => {
                                    return ::core::option::Option::None;
                                }
                            }
                        };
                        match bytes.get(s..s + #min) {
                            ::core::option::Option::Some(w) => {
                                match w.iter().position(|&b| !member(b)) {
                                    ::core::option::Option::Some(k) => i = s + k + 1,
                                    ::core::option::Option::None => {
                                        return ::core::option::Option::Some(s);
                                    }
                                }
                            }
                            ::core::option::Option::None => {
                                return ::core::option::Option::None;
                            }
                        }
                    }
                }
            };
            NextStart::new(
                defs,
                quote! {
                    let run = RUN.get_or_init(|| #rt::RangeScanner::new(&[ #( #range_lits ),* ], #include_high));
                },
                // Two searches, and each byte of the haystack falls into at most
                // one of them: the SIMD `find` crosses the non-members, the
                // inline window scan crosses the members. A run shorter than the
                // minimum rules out every position inside it, so the next
                // candidate is past its end -- that skip is what the whole arm
                // exists for, and it is what makes the scan linear where the
                // unscanned form is `min` times the haystack.
                //
                // The window is a fixed `#min` bytes, and both halves of that
                // matter. *Bounded* because scanning a run to its true end is
                // quadratic on a haystack that is one long run -- every
                // candidate would re-scan to the far end to learn what it knew
                // after `#min` bytes, measured at 104,958,884 instructions
                // against 1,576,612 for the unscanned form on `run/dense-hit`.
                // Nothing is lost by bounding, because the only outcome that
                // skips is a short run and a short run ends inside the window.
                // *Fixed* because `bytes.get(s..s + #min)` gives the optimiser a
                // constant length where a `min(len, s + #min)` limit does not:
                // that difference alone was 885,651 against 1,043,297 on
                // `run/min-32`, and it is also why this scan is inline rather
                // than a second `RangeScanner` call, which cost 300
                // instructions where the window costs a few per byte.
                //
                // Exactly `#min` bytes, no more and no fewer, is also what the
                // matcher is told it may skip: the emitter gives `run_forward` a
                // copy of that loop which starts `#min` characters in. Changing
                // the window's length silently changes what that copy trusts.
                body,
            )
        }
        StartOpt::None => NextStart::plain(quote! {
            if start <= bytes.len() {
                ::core::option::Option::Some(start)
            } else {
                ::core::option::Option::None
            }
        }),
    }
    .via(strategy, required)
}

#[cfg(test)]
pub(super) fn build_next_start(outer: &Emitter, root: &Node, rt: &TokenStream) -> NextStart {
    let facts = RequiredFacts::analyze(root, outer.bytes, true);
    match facts.selected {
        RequiredCandidate::Forward { fact, start, .. } => {
            build_next_start_selected(outer, root, rt, start, fact)
        }
        RequiredCandidate::Unfiltered(fact) => {
            build_next_start_selected(outer, root, rt, StartOpt::None, fact)
        }
        _ => build_next_start_selected(
            outer,
            root,
            rt,
            compute_start_opt(root, outer.bytes),
            facts.selected.fact(),
        ),
    }
}
