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
    /// A scanner over the same `prep` for the count loop, which calls it once
    /// per match. Present only where its total work stays linear in the
    /// haystack across every call of one count.
    pub(super) count_body: Option<TokenStream>,
    /// The exact needle `count_body` searches for before anything else, so a
    /// count guard for the same needle repeats that search on short inputs.
    pub(super) count_first_literal: Option<Vec<u8>>,
    /// A byte that `body` searches for from `start` before anything else, so
    /// that it finds no start, for the cost of that one search, in a haystack
    /// without the byte.
    pub(super) first_byte: Option<u8>,
    /// Whether `body` crosses a long run with few candidates faster than a
    /// class scan does, so that a word-run skip may stop at a window and leave
    /// the rest of the run to `body`.
    pub(super) outpaces_class_scan: bool,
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
            count_body: None,
            count_first_literal: None,
            first_byte: None,
            outpaces_class_scan: true,
        }
    }

    fn new(defs: TokenStream, prep: TokenStream, body: TokenStream) -> Self {
        Self {
            strategy: SearchStrategy::None,
            required: RequiredFact::UNFILTERED,
            defs,
            prep,
            body,
            count_body: None,
            count_first_literal: None,
            first_byte: None,
            outpaces_class_scan: true,
        }
    }

    /// Attach a scanner for the count loop; see [`count_body`](Self::count_body).
    pub(super) fn with_count_body(mut self, count_body: Option<TokenStream>) -> Self {
        self.count_body = count_body;
        self
    }

    /// Record the needle the count scanner searches for first; see
    /// [`count_first_literal`](Self::count_first_literal).
    pub(super) fn with_count_first_literal(mut self, needle: Option<Vec<u8>>) -> Self {
        self.count_first_literal = needle.filter(|_| self.count_body.is_some());
        self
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
    if (mask >> b's') & 1 == 0 && (mask >> b'k') & 1 == 0 {
        return quote! {
            let #finder = |_: &[u8]| -> ::core::option::Option<&'static #rt::FoldedPrefilter> {
                ::core::option::Option::None
            };
        };
    }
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
    // Branches that need `\A` can start only at position 0. Past it, scan for
    // the starts of the other branches. A run scan is not taken, because the
    // matcher trusts that a run scan's candidate begins a run, and position 0
    // need not.
    if matches!(opt, StartOpt::FirstSet(_) | StartOpt::None)
        && let Some(rest) = without_input_start(root)
    {
        let later = if rest == Node::Nothing {
            StartOpt::AnchoredStart
        } else {
            compute_start_opt(&rest, outer.bytes)
        };
        if matches!(
            later,
            StartOpt::AnchoredStart
                | StartOpt::Literal(_)
                | StartOpt::Literals { .. }
                | StartOpt::FirstSet(_)
        ) {
            let mut scan = build_next_start_selected(outer, &rest, rt, later, required);
            let at_input_start = |body: TokenStream| {
                quote! {
                    if start == 0 {
                        return ::core::option::Option::Some(0);
                    }
                    #body
                }
            };
            let adjusted_body = at_input_start(scan.body);
            scan.body = adjusted_body;
            scan.count_body = scan.count_body.map(at_input_start);
            scan.first_byte = None;
            return scan;
        }
    }
    // Branches that open with a multiline `^` can start only at line starts.
    // Elsewhere, one scan finds the first byte that either opens another branch
    // or ends a line, and a line end yields the line start after it. One merged
    // scan, not two, so that repeated calls stay linear.
    let terminator = outer.line_terminator;
    if matches!(opt, StartOpt::None)
        && terminator.is_ascii()
        && let Some(rest) = without_leading_line_start(root)
    {
        if rest == Node::Nothing {
            return build_next_start_selected(outer, root, rt, StartOpt::LineStart, required);
        }
        let terminator_char = char::from(terminator);
        // Whether a line end can also open another branch, in which case its
        // own position stays a candidate.
        let terminator_opens_rest = first_chars(&rest).is_none_or(|classes| {
            classes
                .iter()
                .any(|class| class.has_ops() || class.contains(terminator_char))
        });
        let merged = Node::Alternate(vec![rest, Node::One(terminator_char)]);
        let later = compute_start_opt(&merged, outer.bytes);
        if matches!(
            later,
            StartOpt::Literal(_) | StartOpt::Literals { .. } | StartOpt::FirstSet(_)
        ) {
            let mut scan = build_next_start_selected(outer, &merged, rt, later, required);
            let line_terminator = Literal::u8_unsuffixed(terminator);
            let past_terminator = if terminator_opens_rest {
                quote! {}
            } else {
                quote! {
                    if bytes.get(candidate) == ::core::option::Option::Some(&#line_terminator) {
                        return ::core::option::Option::Some(candidate + 1);
                    }
                }
            };
            let at_line_start = |body: TokenStream| {
                quote! {
                    if start == 0 {
                        return ::core::option::Option::Some(0);
                    }
                    if start > bytes.len() {
                        return ::core::option::Option::None;
                    }
                    if bytes[start - 1] == #line_terminator {
                        return ::core::option::Option::Some(start);
                    }
                    let candidate = { #body }?;
                    #past_terminator
                    ::core::option::Option::Some(candidate)
                }
            };
            let adjusted_body = at_line_start(scan.body);
            scan.body = adjusted_body;
            scan.count_body = scan.count_body.map(at_line_start);
            scan.first_byte = None;
            return scan;
        }
    }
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
            let needle = literal_needle(em.bytes, &s);
            let raw = Literal::byte_string(&needle);
            let mut scan = NextStart::new(
                quote! {
                    static SUBSTR: #rt::OnceLock<#rt::Substring> = #rt::OnceLock::new();
                },
                quote! { let f = SUBSTR.get_or_init(|| #rt::Substring::new(#raw)); },
                quote! { f.find(bytes, start) },
            );
            if let [byte] = needle.as_slice() {
                scan.first_byte = Some(*byte);
            }
            scan
        }
        StartOpt::Literals { literals, ci } => {
            if literals.len() == 1 && ci && literals[0].len() == 1 {
                let bytes = em.bytes;
                let variants = crate::char_class::case_variants(char::from(literals[0].as_bytes()[0]))
                    .filter(|character| !bytes || character.is_ascii());
                let mut leads: Vec<u8> = variants
                    .clone()
                    .map(|character| character.encode_utf8(&mut [0; 4]).as_bytes()[0])
                    .collect();
                leads.sort_unstable();
                leads.dedup();
                let leads = leads.iter().map(|&byte| Literal::u8_unsuffixed(byte));
                if variants.clone().all(|character| character.is_ascii()) {
                    NextStart::plain(quote! {
                        #rt::find_byte_set(bytes, start, &[#(#leads),*])
                    })
                } else {
                    let read = em.read_char(&quote!(p));
                    let members = variants.map(Literal::character);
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
                let mut scan = NextStart::new(
                    quote! {
                        static PREFILTER: #rt::OnceLock<#rt::Prefilter> = #rt::OnceLock::new();
                    },
                    quote! {
                        let pf = PREFILTER.get_or_init(|| #rt::Prefilter::new(&[ #( #lits ),* ], #ci));
                    },
                    quote! { pf.find(bytes, start) },
                );
                scan.outpaces_class_scan = false;
                scan
            }
        }
        StartOpt::FirstSet(classes) => {
            let range_lit = |&(lo, hi): &(u8, u8)| {
                let lo = Literal::u8_suffixed(lo);
                let hi = Literal::u8_suffixed(hi);
                quote! { (#lo, #hi) }
            };
            // When every match is two characters or longer and the first is
            // ASCII, the byte after a candidate must also start a second
            // character. Candidates whose next byte cannot are passed over, by
            // a pair scan once they come dense.
            let pair = |first_ranges: &[(u8, u8)], find: TokenStream| {
                let (second, include_high) = firstset_ranges(&second_chars(root)?)?;
                if include_high || second.is_empty() {
                    return None;
                }
                let first_lits = first_ranges.iter().map(range_lit);
                let second_lits = second.iter().map(range_lit);
                Some(NextStart::new(
                    quote! {
                        static PAIR_FIRST: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                        static PAIR_SECOND: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    },
                    quote! {
                        let pair_first = PAIR_FIRST
                            .get_or_init(|| #rt::RangeScanner::new(&[ #( #first_lits ),* ], false));
                        let pair_second = PAIR_SECOND
                            .get_or_init(|| #rt::RangeScanner::new(&[ #( #second_lits ),* ], false));
                    },
                    quote! {
                        pair_first.find_pair_sparse(pair_second, bytes, start, #find)
                    },
                ))
            };
            // If the first set is ≤3 concrete ASCII bytes, scan for them with a
            // single SIMD memchr/2/3 instead of a byte-by-byte classifier loop.
            if let Some(bytes) = first_set_bytes(&classes) {
                let mut ranges = bytes.iter().map(|&byte| (byte, byte)).collect::<Vec<_>>();
                ranges.sort_unstable();
                let lits = bytes.iter().map(|b| Literal::u8_suffixed(*b));
                let find = quote! {
                    |bytes: &[u8], at: usize| {
                        let i = #rt::scan_to(bytes, at, &[ #( #lits ),* ]);
                        (i < bytes.len()).then_some(i)
                    }
                };
                if let Some(scan) = pair(&ranges, find) {
                    return scan;
                }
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
            if !em.bytes
                && let Some(leads) = firstset_utf8_lead_bytes(&classes, 3)
            {
                let lits = leads.iter().map(|b| Literal::u8_suffixed(*b));
                let tests: Vec<TokenStream> = classes
                    .iter()
                    .map(|cc| em.class_test(cc, &quote!(c)))
                    .collect();
                let cond = quote! { #( (#tests) )||* };
                return NextStart::plain(quote! {
                    let mut i = start;
                    while i < bytes.len() {
                        i = #rt::scan_to(bytes, i, &[ #( #lits ),* ]);
                        if i >= bytes.len() {
                            return ::core::option::Option::None;
                        }
                        if bytes[i] < 0x80 {
                            return ::core::option::Option::Some(i);
                        }
                        let (c, w) = #rt::decode_char(bytes, i);
                        if #cond {
                            return ::core::option::Option::Some(i);
                        }
                        i += w;
                    }
                    ::core::option::Option::None
                });
            }
            // SIMD range scan over ASCII members; high-byte candidates are decoded
            // and checked with the full class test.
            if let Some((ranges, include_high)) = firstset_ranges(&classes) {
                if !include_high
                    && let Some(scan) = pair(
                        &ranges,
                        quote! { |bytes: &[u8], at: usize| pair_first.find(bytes, at) },
                    )
                {
                    return scan;
                }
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
            let run_min = Literal::usize_unsuffixed(min as usize);
            let min = Literal::u32_unsuffixed(min);
            let found = if outer.fuse_run_end {
                quote! { ::core::option::Option::Some((s, p)) }
            } else {
                quote! { ::core::option::Option::Some(s) }
            };
            // A sparse class over a `&str` haystack first narrows by bytes. Every
            // byte of a member character is in the stop set: an ASCII member
            // exactly, a lead byte through [`class_lead_ranges`], and every
            // continuation byte. So a run of `min` member characters is at least
            // `min` consecutive stop bytes, and one SIMD run search crosses every
            // shorter run, which is where the character loop spends its time on
            // ASCII text. A byte run is only a candidate: its start is moved to
            // the next character boundary and the run is confirmed in decoded
            // characters, as before. The run search starts only from an ASCII
            // byte, so text of non-member characters whose lead bytes share the
            // stop set is still crossed one decode at a time, not one search a
            // character.
            let stops = (!em.bytes
                && class_membership_exact(&class)
                && plan::density_eligible(plan::class_member_rank(
                    |byte| class.contains(char::from(byte)),
                    false,
                )))
            .then(|| class_lead_ranges(&crate::dfa::class_ranges(&class)))
            .flatten();
            if let Some((ascii, mut high)) = stops {
                // `0xC0` and `0xC1` never occur in UTF-8, so the continuation
                // range may absorb them and merge with a lead range at `0xC2`.
                high.push((0x80, 0xC1));
                high.sort_unstable();
                let mut merged: Vec<(u8, u8)> = Vec::with_capacity(high.len());
                for (lo, hi) in high {
                    match merged.last_mut() {
                        Some(last) if u16::from(lo) <= u16::from(last.1) + 1 => {
                            last.1 = last.1.max(hi);
                        }
                        _ => merged.push((lo, hi)),
                    }
                }
                let scan_ranges = ascii.iter().chain(&merged).map(|&(lo, hi)| {
                    let lo = Literal::u8_suffixed(lo);
                    let hi = Literal::u8_suffixed(hi);
                    quote! { (#lo, #hi) }
                });
                return NextStart::new(
                    quote! {
                        static RUN_STOPS: #rt::OnceLock<#rt::RangeScanner> = #rt::OnceLock::new();
                    },
                    quote! {
                        let run_stops =
                            RUN_STOPS.get_or_init(|| #rt::RangeScanner::new(&[#(#scan_ranges),*], false));
                    },
                    quote! {
                        let mut s = start;
                        'outer: loop {
                            if s >= bytes.len() {
                                return ::core::option::Option::None;
                            }
                            if bytes[s] < 0x80 {
                                s = run_stops.find_run(bytes, s, #run_min)?;
                                while s < bytes.len() && (bytes[s] as i8) < -0x40 {
                                    s += 1;
                                }
                                if s >= bytes.len() {
                                    return ::core::option::Option::None;
                                }
                            }
                            #read_at_s
                            if !(#test) {
                                s += clen;
                                continue;
                            }
                            let mut p = s + clen;
                            let mut n = 1u32;
                            while n < #min {
                                if p >= bytes.len() {
                                    return ::core::option::Option::None;
                                }
                                #read_at_p
                                if !(#test) {
                                    s = p + clen;
                                    continue 'outer;
                                }
                                p += clen;
                                n += 1;
                            }
                            return #found;
                        }
                    },
                )
                .via(strategy, required);
            }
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
