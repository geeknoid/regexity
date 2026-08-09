//! Loop emitters, where nearly all of the generated code's speed lives.
//!
//! A single-character loop becomes a scan; a general loop becomes an unrolled
//! or counted walk with an explicit progress guard.

use std::ptr;

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use crate::ast::{INFINITE, LoopKind, Node, SingleUnit};
use crate::emit::*;
use crate::fast_hash::FastHashSet;
use crate::reduce::{classes_disjoint, unit_to_class};

impl Emitter {
    #[cfg(test)]
    pub(in crate::emit) fn emit_single_loop(
        &mut self,
        unit: &SingleUnit,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Ident {
        self.emit_single_loop_with_candidates(
            unit, min, max, kind, cont, None, None, false, None, None,
        )
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
    )]
    pub(in crate::emit) fn emit_single_loop_with_candidates(
        &mut self,
        unit: &SingleUnit,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
        candidates: Option<&[u8]>,
        candidate_ranges: Option<&(Vec<(u8, u8)>, bool)>,
        candidates_forward: bool,
        lazy_line_end_triggers: Option<&[u8]>,
        forward_literal: Option<&[u8]>,
    ) -> Ident {
        let ascii_only = match unit {
            SingleUnit::One(c) => c.is_ascii(),
            SingleUnit::Set(cc) => !cc.negated && ascii_bitmap(cc).is_some(),
            SingleUnit::Notone(_) => false,
        };
        // Forward negated/any loops use one SIMD scan, capped when bounded.
        if self.dir == Dir::Forward
            && (min <= 1 || ascii_only)
            && (matches!(kind, LoopKind::Atomic)
                || (!self.trampoline && matches!(kind, LoopKind::Greedy)))
            && let Some(scan) = loop_scan(unit)
        {
            let name = self.emit_vectorized_loop_with_candidates(
                scan,
                min,
                max,
                kind,
                cont,
                candidates,
                candidate_ranges,
                candidates_forward,
            );
            let fusable = self.fused.is_none()
                && min == max
                && match (self.fuse_run, unit) {
                    (Some((cc_ptr, run_min)), SingleUnit::Set(cc)) => {
                        ptr::eq(cc_ptr, cc) && run_min == min
                    }
                    _ => false,
                };
            if fusable {
                let min = Literal::usize_unsuffixed(min as usize);
                let fused_call = self.tail_call(cont, quote! { pos + #min });
                let fused = self.push_fn("sloop_run", fused_call);
                self.fused = Some((name.clone(), fused, self.funcs.len() - 1));
            }
            return name;
        }

        let test = self.unit_test(unit, &quote!(ch));
        let unicode_letter = self.fuse_run_end
            && matches!(
                unit,
                SingleUnit::Set(cc) if super::class_test::is_unicode_letter_class(cc)
            );
        let forward_test = if unicode_letter {
            quote! { is_letter }
        } else {
            test.clone()
        };
        let rt = self.rt.clone();
        let ascii_backward_step = self.dir == Dir::Backward || max == INFINITE;
        let prev_from_start = self.prev_start_of(&quote!(start), ascii_backward_step);
        let prev_from_p = self.prev_start_of(&quote!(p), ascii_backward_step);
        let len_at_p = self.char_len_at(&quote!(p));
        let read_s = self.read_char(&quote!(s));
        let min_lit = Literal::u32_unsuffixed(min);
        let min_usize = Literal::usize_unsuffixed(min as usize);
        let none = self.ret_none();
        let max_break = if max == INFINITE {
            quote! {}
        } else {
            let m = Literal::u32_unsuffixed(max);
            quote! { if count >= #m { break; } }
        };
        let max_stop = if max == INFINITE {
            quote! {}
        } else {
            let m = Literal::u32_unsuffixed(max);
            quote! { if count == #m { return #none; } }
        };
        let max_stop_usize = if max == INFINITE {
            quote! {}
        } else {
            let m = Literal::usize_unsuffixed(max as usize);
            quote! { if count == #m { return #none; } }
        };
        let lazy_line_end_skip = lazy_line_end_triggers.map_or_else(TokenStream::new, |triggers| {
            let triggers = triggers.iter().map(|byte| Literal::u8_unsuffixed(*byte));
            let terminator = Literal::u8_unsuffixed(self.line_terminator);
            quote! {
                let mut candidate = p;
                while candidate < bytes.len()
                    && bytes[candidate] != #terminator
                    && !matches!(bytes[candidate], #( #triggers )|*)
                {
                    candidate += 1;
                }
                if candidate > p {
                    p = candidate;
                    continue;
                }
            }
        });
        let min_check = if min > 0 {
            quote! { if count < #min_lit { return #none; } }
        } else {
            quote! {}
        };
        let bytes_mode = self.bytes;

        let ascii_fast_mask: Option<u128> = if !bytes_mode && !ascii_only && !unicode_letter {
            match unit {
                SingleUnit::Set(cc) => {
                    let mut mask = 0u128;
                    for b in 0u8..128 {
                        if cc.contains(char::from(b)) {
                            mask |= 1u128 << b;
                        }
                    }
                    Some(mask)
                }
                SingleUnit::Notone(ch) => {
                    let mask = if ch.is_ascii() {
                        u128::MAX ^ (1u128 << (*ch as u8))
                    } else {
                        u128::MAX
                    };
                    Some(mask)
                }
                SingleUnit::One(_) => None,
            }
        } else {
            None
        };
        let ascii_mask_test = |mask: u128| {
            let lo = Literal::u64_suffixed(mask as u64);
            let hi = Literal::u64_suffixed((mask >> 64) as u64);
            quote! {
                ((if byte < 64 { #lo } else { #hi }) >> (byte & 63)) & 1 == 0
            }
        };
        let fwd_ascii_step = |cursor: TokenStream, on_fail: TokenStream, on_match: TokenStream| {
            ascii_fast_mask.map(|mask| {
                let miss = ascii_mask_test(mask);
                quote! {
                    let byte = bytes[#cursor];
                    if byte < 0x80 {
                        if #miss { #on_fail }
                        #cursor += 1;
                        count += 1;
                        #on_match
                    }
                }
            })
        };
        let bwd_ascii_step = |cursor: TokenStream| {
            ascii_fast_mask.map(|mask| {
                let miss = ascii_mask_test(mask);
                quote! {
                    let byte = bytes[#cursor - 1];
                    if byte < 0x80 {
                        if #miss { break; }
                        #cursor -= 1;
                        count += 1;
                        continue;
                    }
                }
            })
        };

        // Read one char forward at byte `e` into (ch, clen): a decode with an
        // inlined ASCII fast path, or a plain byte load in byte mode.
        let read_fwd = |e: TokenStream| {
            if unicode_letter {
                quote! {
                    let (is_letter, clen) = #rt::classify_unicode_letter(bytes, #e);
                }
            } else if bytes_mode || ascii_only {
                quote! { let (ch, clen) = (bytes[#e] as char, 1usize); }
            } else {
                quote! { let (ch, clen) = #rt::decode_char(bytes, #e); }
            }
        };

        // Whether `next_start`'s leading-run scan has already confirmed this very
        // loop's first `min` characters, so the emitted body may start counting
        // from there instead of re-reading what the scan just read.
        let dir = self.dir;
        let fusable = self.fused.is_none()
            && dir == Dir::Forward
            && match (self.fuse_run, unit) {
                (Some((cc_ptr, run_min)), SingleUnit::Set(cc)) => {
                    ptr::eq(cc_ptr, cc) && run_min == min
                }
                _ => false,
            };
        // The prologue is the whole of the difference between the two forms: the
        // fused one enters the loop with `min` characters already consumed.
        let fuse_run_end = self.fuse_run_end;
        let forward_prologue = |cursor: TokenStream, fused: bool| {
            if fused {
                if fuse_run_end {
                    quote! {
                        let mut #cursor = pos;
                        let mut count: u32 = #min_lit;
                    }
                } else {
                    quote! {
                        let mut #cursor = pos + #min_lit;
                        let mut count: u32 = #min_lit;
                    }
                }
            } else {
                quote! {
                    let mut #cursor = pos;
                    let mut count: u32 = 0;
                }
            }
        };
        let suffix_candidate = if let Some(candidates) = candidates {
            let candidates = candidates.iter().map(|b| Literal::u8_suffixed(*b));
            quote! {
                bytes.get(p).is_some_and(|byte| [ #( #candidates ),* ].contains(byte))
            }
        } else if let Some((ranges, include_high)) = candidate_ranges {
            let tests = ranges.iter().map(|&(lo, hi)| {
                let lo = Literal::u8_suffixed(lo);
                let hi = Literal::u8_suffixed(hi);
                quote! { (#lo..=#hi).contains(&byte) }
            });
            quote! {
                bytes.get(p).is_some_and(|&byte|
                    (#include_high && byte >= 0x80) #( || #tests )*
                )
            }
        } else {
            quote! { true }
        };
        let trampoline = self.trampoline;
        let trampoline_resume = if trampoline {
            match (dir, kind) {
                (Dir::Forward, LoopKind::Greedy) => {
                    let resume = self.fresh("sloop_res");
                    let ctx = self.ctx_ty();
                    let step = self.step_guard();
                    self.funcs.push(quote! {
                        #[inline]
                        fn #resume(
                            bytes: &[u8],
                            caps: &mut #ctx,
                            tr: &mut Trampoline,
                            a: usize,
                            b: usize,
                            _c: usize,
                            result: ::core::option::Option<usize>,
                        ) -> Step {
                            let _ = caps;
                            #step
                            if result.is_some() {
                                return Step::Return(result);
                            }
                            let mut p = a;
                            let mut c = b;
                            while c > #min_usize {
                                p = #prev_from_p;
                                c -= 1;
                                if #suffix_candidate {
                                    if c > #min_usize {
                                        tr.stack.push(Frame::Loop {
                                            resume: #resume,
                                            a: p,
                                            b: c,
                                            c: 0,
                                        });
                                    }
                                    return Step::Call(#cont, p);
                                }
                            }
                            Step::Return(::core::option::Option::None)
                        }
                    });
                    Some(resume)
                }
                (Dir::Forward, LoopKind::Lazy) => {
                    let read2 = read_fwd(quote!(p));
                    let resume = self.fresh("sloop_res");
                    let skip_then_call =
                        lazy_line_end_triggers.map_or_else(TokenStream::new, |triggers| {
                            let triggers =
                                triggers.iter().map(|byte| Literal::u8_unsuffixed(*byte));
                            let terminator = Literal::u8_unsuffixed(self.line_terminator);
                            quote! {
                                let mut candidate = p;
                                while candidate < bytes.len()
                                    && bytes[candidate] != #terminator
                                    && !matches!(bytes[candidate], #( #triggers )|*)
                                {
                                    candidate += 1;
                                }
                                if candidate > p {
                                    p = candidate;
                                    tr.stack.push(Frame::Loop {
                                        resume: #resume,
                                        a: p,
                                        b: count,
                                        c: 0,
                                    });
                                    return Step::Call(#cont, p);
                                }
                            }
                        });
                    let ctx = self.ctx_ty();
                    let step = self.step_guard();
                    self.funcs.push(quote! {
                        #[inline]
                        fn #resume(
                            bytes: &[u8],
                            caps: &mut #ctx,
                            tr: &mut Trampoline,
                            a: usize,
                            b: usize,
                            _c: usize,
                            result: ::core::option::Option<usize>,
                        ) -> Step {
                            let _ = caps;
                            #step
                            if result.is_some() {
                                return Step::Return(result);
                            }
                            let mut p = a;
                            let mut count = b;
                            #skip_then_call
                            #max_stop_usize
                            if p >= bytes.len() {
                                return Step::Return(::core::option::Option::None);
                            }
                            #read2
                            if !(#forward_test) {
                                return Step::Return(::core::option::Option::None);
                            }
                            p += clen;
                            count += 1;
                            tr.stack.push(Frame::Loop {
                                resume: #resume,
                                a: p,
                                b: count,
                                c: 0,
                            });
                            Step::Call(#cont, p)
                        }
                    });
                    Some(resume)
                }
                (Dir::Backward, LoopKind::Greedy) => {
                    let resume = self.fresh("sloop_res");
                    let ctx = self.ctx_ty();
                    let step = self.step_guard();
                    self.funcs.push(quote! {
                        #[inline]
                        fn #resume(
                            bytes: &[u8],
                            caps: &mut #ctx,
                            tr: &mut Trampoline,
                            a: usize,
                            b: usize,
                            _c: usize,
                            result: ::core::option::Option<usize>,
                        ) -> Step {
                            let _ = caps;
                            #step
                            if result.is_some() {
                                return Step::Return(result);
                            }
                            let mut p = a;
                            let mut c = b;
                            if c == #min_usize {
                                return Step::Return(::core::option::Option::None);
                            }
                            p += #len_at_p;
                            c -= 1;
                            if c > #min_usize {
                                tr.stack.push(Frame::Loop {
                                    resume: #resume,
                                    a: p,
                                    b: c,
                                    c: 0,
                                });
                            }
                            Step::Call(#cont, p)
                        }
                    });
                    Some(resume)
                }
                (Dir::Backward, LoopKind::Lazy) => {
                    let resume = self.fresh("sloop_res");
                    let ctx = self.ctx_ty();
                    let step = self.step_guard();
                    self.funcs.push(quote! {
                        #[inline]
                        fn #resume(
                            bytes: &[u8],
                            caps: &mut #ctx,
                            tr: &mut Trampoline,
                            a: usize,
                            b: usize,
                            _c: usize,
                            result: ::core::option::Option<usize>,
                        ) -> Step {
                            let _ = caps;
                            #step
                            if result.is_some() {
                                return Step::Return(result);
                            }
                            let p = a;
                            let count = b;
                            #max_stop_usize
                            if p == 0 {
                                return Step::Return(::core::option::Option::None);
                            }
                            let s = #prev_from_p;
                            #read_s
                            if !(#test) {
                                return Step::Return(::core::option::Option::None);
                            }
                            tr.stack.push(Frame::Loop {
                                resume: #resume,
                                a: s,
                                b: count + 1,
                                c: 0,
                            });
                            Step::Call(#cont, s)
                        }
                    });
                    Some(resume)
                }
                _ => None,
            }
        } else {
            None
        };
        let call_end = self.tail_call(cont, quote! { end });
        let call_start = self.tail_call(cont, quote! { start });
        let build = |fused: bool| match (dir, kind) {
            (Dir::Forward, LoopKind::Atomic) => {
                let read = read_fwd(quote!(end));
                let ascii_step = fwd_ascii_step(quote!(end), quote!(break;), quote!(continue;));
                let prologue = forward_prologue(quote!(end), fused);
                quote! {
                    #prologue
                    loop {
                        #max_break
                        if end >= bytes.len() { break; }
                        #ascii_step
                        #read
                        if !(#forward_test) { break; }
                        end += clen;
                        count += 1;
                    }
                    #min_check
                    #call_end
                }
            }
            (Dir::Forward, LoopKind::Greedy) => {
                let read = read_fwd(quote!(end));
                let ascii_step = fwd_ascii_step(quote!(end), quote!(break;), quote!(continue;));
                let prologue = forward_prologue(quote!(end), fused);
                if let Some(resume) = &trampoline_resume {
                    quote! {
                        #prologue
                        loop {
                            #max_break
                            if end >= bytes.len() { break; }
                            #ascii_step
                            #read
                            if !(#forward_test) { break; }
                            end += clen;
                            count += 1;
                        }
                        #min_check
                        let c = count as usize;
                        if c > #min_usize {
                            tr.stack.push(Frame::Loop {
                                resume: #resume,
                                a: end,
                                b: c,
                                c: 0,
                            });
                        }
                        Step::Call(#cont, end)
                    }
                } else {
                    quote! {
                        #prologue
                        loop {
                            #max_break
                            if end >= bytes.len() { break; }
                            #ascii_step
                            #read
                            if !(#forward_test) { break; }
                            end += clen;
                            count += 1;
                        }
                        #min_check
                        let mut p = end;
                        let mut c = count;
                        loop {
                            // Keep the initial end attempt; filter only impossible suffix starts.
                            if (p == end || #suffix_candidate)
                                && let ::core::option::Option::Some(e) = #cont(bytes, caps, p)
                            {
                                return ::core::option::Option::Some(e);
                            }
                            if c == #min_lit { return ::core::option::Option::None; }
                            p = #prev_from_p;
                            c -= 1;
                        }
                    }
                }
            }
            (Dir::Forward, LoopKind::Lazy) => {
                let read1 = read_fwd(quote!(p));
                let read2 = read_fwd(quote!(p));
                let ascii_min_step_tr = fwd_ascii_step(
                    quote!(p),
                    quote!(return Step::Return(::core::option::Option::None);),
                    quote!(continue;),
                );
                let ascii_min_step = fwd_ascii_step(
                    quote!(p),
                    quote!(return ::core::option::Option::None;),
                    quote!(continue;),
                );
                let ascii_lazy_step = fwd_ascii_step(
                    quote!(p),
                    quote!(return ::core::option::Option::None;),
                    quote!(continue;),
                );
                let prologue = forward_prologue(quote!(p), fused);
                if let Some(resume) = &trampoline_resume {
                    quote! {
                        #prologue
                        while count < #min_lit {
                            if p >= bytes.len() { return Step::Return(::core::option::Option::None); }
                            #ascii_min_step_tr
                            #read1
                            if !(#forward_test) { return Step::Return(::core::option::Option::None); }
                            p += clen;
                            count += 1;
                        }
                        tr.stack.push(Frame::Loop {
                            resume: #resume,
                            a: p,
                            b: count as usize,
                            c: 0,
                        });
                        Step::Call(#cont, p)
                    }
                } else if max == INFINITE
                    && lazy_line_end_triggers.is_none()
                    && let Some(cands) = candidates
                    && !cands.is_empty()
                    && let Some(fast_lazy) =
                        forward_lazy_candidate_loop(&rt, unit, cands, forward_literal, cont)
                {
                    let min_loop = if min == 0 {
                        TokenStream::new()
                    } else {
                        quote! {
                            while count < #min_lit {
                                if p >= bytes.len() { return ::core::option::Option::None; }
                                #ascii_min_step
                                #read1
                                if !(#forward_test) { return ::core::option::Option::None; }
                                p += clen;
                                count += 1;
                            }
                        }
                    };
                    quote! {
                        #prologue
                        #min_loop
                        #fast_lazy
                    }
                } else {
                    quote! {
                        #prologue
                        while count < #min_lit {
                            if p >= bytes.len() { return ::core::option::Option::None; }
                            #ascii_min_step
                            #read1
                            if !(#forward_test) { return ::core::option::Option::None; }
                            p += clen;
                            count += 1;
                        }
                        loop {
                            if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                                return ::core::option::Option::Some(e);
                            }
                            #lazy_line_end_skip
                            #max_stop
                            if p >= bytes.len() { return ::core::option::Option::None; }
                            #ascii_lazy_step
                            #read2
                            if !(#forward_test) { return ::core::option::Option::None; }
                            p += clen;
                            count += 1;
                        }
                    }
                }
            }
            (Dir::Backward, LoopKind::Atomic) => {
                let ascii_step = bwd_ascii_step(quote!(start));
                quote! {
                    let mut start = pos;
                    let mut count: u32 = 0;
                    loop {
                        #max_break
                        if start == 0 { break; }
                        #ascii_step
                        let s = #prev_from_start;
                        #read_s
                        if !(#test) { break; }
                        start = s;
                        count += 1;
                    }
                    #min_check
                    #call_start
                }
            }
            (Dir::Backward, LoopKind::Greedy) => {
                let ascii_step = bwd_ascii_step(quote!(start));
                if let Some(resume) = &trampoline_resume {
                    quote! {
                        let mut start = pos;
                        let mut count: u32 = 0;
                        loop {
                            #max_break
                            if start == 0 { break; }
                            #ascii_step
                            let s = #prev_from_start;
                            #read_s
                            if !(#test) { break; }
                            start = s;
                            count += 1;
                        }
                        #min_check
                        let c = count as usize;
                        if c > #min_usize {
                            tr.stack.push(Frame::Loop {
                                resume: #resume,
                                a: start,
                                b: c,
                                c: 0,
                            });
                        }
                        Step::Call(#cont, start)
                    }
                } else {
                    quote! {
                        let mut start = pos;
                        let mut count: u32 = 0;
                        loop {
                            #max_break
                            if start == 0 { break; }
                            #ascii_step
                            let s = #prev_from_start;
                            #read_s
                            if !(#test) { break; }
                            start = s;
                            count += 1;
                        }
                        #min_check
                        let mut p = start;
                        let mut c = count;
                        loop {
                            if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                                return ::core::option::Option::Some(e);
                            }
                            if c == #min_lit { return ::core::option::Option::None; }
                            p += #len_at_p;
                            c -= 1;
                        }
                    }
                }
            }
            (Dir::Backward, LoopKind::Lazy) => {
                if let Some(resume) = &trampoline_resume {
                    quote! {
                        let mut p = pos;
                        let mut count: u32 = 0;
                        while count < #min_lit {
                            if p == 0 { return Step::Return(::core::option::Option::None); }
                            let s = #prev_from_p;
                            #read_s
                            if !(#forward_test) { return Step::Return(::core::option::Option::None); }
                            p = s;
                            count += 1;
                        }
                        tr.stack.push(Frame::Loop {
                            resume: #resume,
                            a: p,
                            b: count as usize,
                            c: 0,
                        });
                        Step::Call(#cont, p)
                    }
                } else {
                    quote! {
                        let mut p = pos;
                        let mut count: u32 = 0;
                        while count < #min_lit {
                            if p == 0 { return ::core::option::Option::None; }
                            let s = #prev_from_p;
                            #read_s
                            if !(#forward_test) { return ::core::option::Option::None; }
                            p = s;
                            count += 1;
                        }
                        loop {
                            if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                                return ::core::option::Option::Some(e);
                            }
                            #max_stop
                            if p == 0 { return ::core::option::Option::None; }
                            let s = #prev_from_p;
                            #read_s
                            if !(#test) { return ::core::option::Option::None; }
                            p = s;
                            count += 1;
                        }
                    }
                }
            }
        };
        let name = self.push_fn("sloop", build(false));
        if fusable {
            let fused = self.push_fn("sloop_run", build(true));
            self.fused = Some((name.clone(), fused, self.funcs.len() - 1));
        }
        name
    }

    /// Emit an unbounded backward loop whose run is found with one reverse scan
    /// instead of a char-by-char walk, and which tries only the give-back
    /// positions its continuation can match at.
    ///
    /// `None` means the loop does not qualify and the general emitter must
    /// handle it.
    pub(in crate::emit) fn emit_scanned_backward_loop(
        &mut self,
        unit: &SingleUnit,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
        suffix: &BackwardSuffix,
    ) -> Option<Ident> {
        if self.trampoline || self.dir != Dir::Backward || max != INFINITE {
            return None;
        }
        let scan = loop_scan(unit);
        if scan.is_none() && mixed_run_members(unit, self.bytes).is_none() {
            return None;
        }
        // When no byte the continuation can end with is a loop member, only the
        // whole run can be given to the continuation.
        let disjoint = suffix
            .bytes
            .as_deref()
            .is_some_and(|c| !c.is_empty() && c.iter().all(|&b| !unit_admits_ascii(unit, b)))
            || suffix
                .edge
                .as_ref()
                .is_some_and(|edge| classes_disjoint(&unit_to_class(unit), edge));
        if kind == LoopKind::Lazy {
            return self.emit_scanned_backward_lazy_loop(
                unit,
                min,
                cont,
                suffix,
                scan.as_ref(),
                disjoint,
            );
        }
        let rt = self.rt.clone();
        let start = self.backward_run_start(unit, scan.as_ref(), &quote!(pos));
        let ascii_unit = match unit {
            SingleUnit::One(c) => c.is_ascii(),
            SingleUnit::Set(cc) => !cc.negated && ascii_bitmap(cc).is_some(),
            SingleUnit::Notone(_) => false,
        };
        let min_lit = Literal::usize_suffixed(min as usize);
        // `limit` is the last give-back position: `min` chars before `pos`.
        let limit = if min == 0 {
            quote! { let limit = pos; }
        } else if self.bytes || ascii_unit {
            quote! {
                if pos - start < #min_lit {
                    return ::core::option::Option::None;
                }
                let limit = pos - #min_lit;
            }
        } else {
            let prev = self.prev_start_of(&quote!(limit), true);
            quote! {
                if pos - start < #min_lit {
                    return ::core::option::Option::None;
                }
                let mut limit = pos;
                for _ in 0..#min_lit {
                    if limit <= start {
                        return ::core::option::Option::None;
                    }
                    limit = #prev;
                }
            }
        };
        let try_start = quote! {
            if let ::core::option::Option::Some(e) = #cont(bytes, caps, start) {
                return ::core::option::Option::Some(e);
            }
        };
        let give_back = match (kind, &suffix.literal, suffix.bytes.as_deref()) {
            _ if kind == LoopKind::Atomic || disjoint => {
                quote! {
                    let _ = limit;
                    #cont(bytes, caps, start)
                }
            }
            (_, Some(literal), _) => {
                let needle = Literal::byte_string(literal);
                let finder = self.push_static(
                    quote! { #rt::Substring },
                    quote! { #rt::Substring::new(#needle) },
                );
                let len = Literal::usize_suffixed(literal.len());
                quote! {
                    #try_start
                    let finder = #finder();
                    // An occurrence that ends after `start` begins at or after this.
                    let mut from = (start + 1).saturating_sub(#len);
                    while let ::core::option::Option::Some(at) = finder.find(&bytes[..limit], from) {
                        if let ::core::option::Option::Some(e) = #cont(bytes, caps, at + #len) {
                            return ::core::option::Option::Some(e);
                        }
                        from = at + 1;
                    }
                    ::core::option::Option::None
                }
            }
            (_, None, Some(candidates)) if !candidates.is_empty() && candidates.len() <= 3 => {
                let candidates = candidates.iter().map(|b| Literal::u8_suffixed(*b));
                quote! {
                    #try_start
                    let mut p = start;
                    loop {
                        let j = #rt::scan_to(&bytes[..limit], p, &[ #( #candidates ),* ]);
                        if j >= limit {
                            return ::core::option::Option::None;
                        }
                        p = j + 1;
                        if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                            return ::core::option::Option::Some(e);
                        }
                    }
                }
            }
            // Candidates are ASCII, so stepping bytes instead of chars only
            // ever tries positions that follow a whole char. A vector scan
            // passes the bytes between candidates.
            (_, None, Some(candidates))
                if !candidates.is_empty() && candidates.iter().all(u8::is_ascii) =>
            {
                let mask = candidates
                    .iter()
                    .fold(0u128, |mask, &byte| mask | 1 << byte);
                let mask = Literal::u128_suffixed(mask);
                quote! {
                    #try_start
                    static CANDIDATES: #rt::ByteClass = #rt::ByteClass::new(#mask, 0);
                    let mut found = ::core::option::Option::None;
                    let _ = CANDIDATES.find_where::<false, 1>(&bytes[..limit], start, |j| {
                        found = #cont(bytes, caps, j + 1);
                        found.is_some()
                    });
                    found
                }
            }
            (_, None, Some(candidates)) if !candidates.is_empty() => {
                let candidates = candidates.iter().map(|b| Literal::u8_suffixed(*b));
                quote! {
                    #try_start
                    let mut j = start;
                    while j < limit {
                        if matches!(bytes[j], #( #candidates )|*)
                            && let ::core::option::Option::Some(e) = #cont(bytes, caps, j + 1)
                        {
                            return ::core::option::Option::Some(e);
                        }
                        j += 1;
                    }
                    ::core::option::Option::None
                }
            }
            _ => {
                let len_at_p = self.char_len_at(&quote!(p));
                quote! {
                    let mut p = start;
                    loop {
                        if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                            return ::core::option::Option::Some(e);
                        }
                        if p >= limit {
                            return ::core::option::Option::None;
                        }
                        p += #len_at_p;
                    }
                }
            }
        };
        Some(self.push_fn(
            "sloop",
            quote! {
                let start = #start;
                #limit
                #give_back
            },
        ))
    }

    /// The expression for the start of the run of `unit` members that ends at
    /// `from`, found with `scan` when there is one.
    fn backward_run_start(
        &mut self,
        unit: &SingleUnit,
        scan: Option<&ScanKind>,
        from: &TokenStream,
    ) -> TokenStream {
        let rt = self.rt.clone();
        let Some(scan) = scan else {
            return self.backward_mixed_run_start(unit, from);
        };
        match scan {
            ScanKind::All => quote! { 0usize },
            ScanKind::Stops(stops) => {
                let stops = stops.iter().map(|b| Literal::u8_suffixed(*b));
                quote! { #rt::scan_back_to(bytes, 0, #from, &[ #( #stops ),* ]).map_or(0, |i| i + 1) }
            }
            ScanKind::Ranges {
                ranges,
                complement: false,
            } => {
                let range_lits = ranges.iter().map(|(lo, hi)| {
                    let lo = Literal::u8_suffixed(*lo);
                    let hi = Literal::u8_suffixed(*hi);
                    quote! { (#lo, #hi) }
                });
                let scanner = self.push_static_scanner(quote! {
                    #rt::RangeScanner::new(&[ #( #range_lits ),* ], false)
                });
                quote! { #scanner().rfind(bytes, 0, #from).map_or(0, |i| i + 1) }
            }
            // Members are ASCII bytes, so a byte walk stays on char boundaries.
            // A run longer than the walk's first stretch goes on with a reverse
            // scan for the bytes outside the class, high bytes included.
            ScanKind::Ranges {
                ranges,
                complement: true,
            } => {
                let tests = ranges.iter().map(|&(lo, hi)| {
                    let lo = Literal::u8_suffixed(lo);
                    let hi = Literal::u8_suffixed(hi);
                    quote! { #lo..=#hi }
                });
                let stops =
                    ascii_member_ranges(|b| !ranges.iter().any(|&(lo, hi)| (lo..=hi).contains(&b)))
                        .into_iter()
                        .map(|(lo, hi)| {
                            let lo = Literal::u8_suffixed(lo);
                            let hi = Literal::u8_suffixed(hi);
                            quote! { (#lo, #hi) }
                        })
                        .collect::<Vec<_>>();
                let scanner = self.push_static_scanner(quote! {
                    #rt::RangeScanner::new(&[ #( #stops ),* ], true)
                });
                quote! {{
                    let mut s = #from;
                    let floor = s.saturating_sub(32);
                    while s > floor && matches!(bytes[s - 1], #( #tests )|*) {
                        s -= 1;
                    }
                    if s == floor && s > 0 {
                        s = #scanner().rfind(bytes, 0, s).map_or(0, |i| i + 1);
                    }
                    s
                }}
            }
        }
    }

    /// The start of the run that ends at `from` for a class whose high members
    /// need a decode: a scalar walk over ASCII members, a vector scan once the
    /// run is long, and a decode at each high byte.
    fn backward_mixed_run_start(&mut self, unit: &SingleUnit, from: &TokenStream) -> TokenStream {
        let rt = self.rt.clone();
        let members = mixed_run_members(unit, self.bytes).unwrap_or_default();
        let SingleUnit::Set(cc) = unit else {
            unreachable!("mixed runs are only built for classes");
        };
        let stops = ascii_member_ranges(|b| !cc.contains(b as char))
            .into_iter()
            .map(|(lo, hi)| {
                let lo = Literal::u8_suffixed(lo);
                let hi = Literal::u8_suffixed(hi);
                quote! { (#lo, #hi) }
            })
            .collect::<Vec<_>>();
        let scanner = self.push_static_scanner(quote! {
            #rt::RangeScanner::new(&[ #( #stops ),* ], true)
        });
        let is_member = if members.is_empty() {
            quote! { false }
        } else {
            let members = members.iter().map(|&(lo, hi)| {
                let lo = Literal::u8_suffixed(lo);
                let hi = Literal::u8_suffixed(hi);
                quote! { #lo..=#hi }
            });
            quote! { matches!(b, #( #members )|*) }
        };
        let test = self.unit_test(unit, &quote!(ch));
        quote! {{
            let mut s = #from;
            let mut budget = 32u32;
            let mut scanner: ::core::option::Option<&'static #rt::RangeScanner> =
                ::core::option::Option::None;
            loop {
                if s == 0 {
                    break 0;
                }
                let b = bytes[s - 1];
                if b < 0x80 {
                    if !#is_member {
                        break s;
                    }
                    s -= 1;
                    budget -= 1;
                    if budget == 0 {
                        budget = 32;
                        // The scanner stops at ASCII non-members and at every high byte.
                        let scanner = *scanner.get_or_insert_with(#scanner);
                        s = scanner.rfind(bytes, 0, s).map_or(0, |j| j + 1);
                    }
                } else {
                    let c = #rt::prev_char_boundary(bytes, s - 1);
                    let (ch, _) = #rt::decode_char(bytes, c);
                    if !(#test) {
                        break s;
                    }
                    s = c;
                }
            }
        }}
    }

    /// Emit an unbounded lazy backward loop that tries only the positions its
    /// continuation can match at, found by reverse scans.
    fn emit_scanned_backward_lazy_loop(
        &mut self,
        unit: &SingleUnit,
        min: u32,
        cont: &Ident,
        suffix: &BackwardSuffix,
        scan: Option<&ScanKind>,
        disjoint: bool,
    ) -> Option<Ident> {
        let rt = self.rt.clone();
        let try_first = quote! {
            if let ::core::option::Option::Some(e) = #cont(bytes, caps, first) {
                return ::core::option::Option::Some(e);
            }
        };
        let search = if disjoint {
            let start = self.backward_run_start(unit, scan, &quote!(first));
            quote! {
                let start = #start;
                #cont(bytes, caps, start)
            }
        } else if let Some(literal) = &suffix.literal {
            let start = self.backward_run_start(unit, scan, &quote!(first));
            let needle = Literal::byte_string(literal);
            let finder = self.push_static(
                quote! { #rt::SubstringRev },
                quote! { #rt::SubstringRev::new(#needle) },
            );
            let len = Literal::usize_suffixed(literal.len());
            quote! {
                #try_first
                let start = #start;
                let finder = #finder();
                // An occurrence that ends at or after `start` begins at or after this.
                let floor = start.saturating_sub(#len);
                let mut before = first.saturating_sub(1);
                while let ::core::option::Option::Some(at) = finder.rfind(bytes, floor, before) {
                    if let ::core::option::Option::Some(e) = #cont(bytes, caps, at + #len) {
                        return ::core::option::Option::Some(e);
                    }
                    before = at + #len - 1;
                }
                ::core::option::Option::None
            }
        } else {
            let candidates = suffix.bytes.as_deref().filter(|c| !c.is_empty())?;
            let stops: &[u8] = match scan? {
                ScanKind::All => &[],
                ScanKind::Stops(stops) => stops,
                ScanKind::Ranges { .. } => return None,
            };
            let mut union = candidates.to_vec();
            for &stop in stops {
                if !union.contains(&stop) {
                    union.push(stop);
                }
            }
            if union.len() > 3 {
                return None;
            }
            let union = union.iter().map(|b| Literal::u8_suffixed(*b));
            let candidates = candidates.iter().map(|b| Literal::u8_suffixed(*b));
            let is_stop = if stops.is_empty() {
                quote! { false }
            } else {
                let stops = stops.iter().map(|b| Literal::u8_suffixed(*b));
                quote! { matches!(byte, #( #stops )|*) }
            };
            quote! {
                #try_first
                let mut before = first;
                // Every byte between a hit and `before` is a member that is not a
                // candidate, so only the position just after a hit can match.
                while let ::core::option::Option::Some(j) =
                    #rt::scan_back_to(bytes, 0, before, &[ #( #union ),* ])
                {
                    let byte = bytes[j];
                    if j + 1 < first
                        && matches!(byte, #( #candidates )|*)
                        && let ::core::option::Option::Some(e) = #cont(bytes, caps, j + 1)
                    {
                        return ::core::option::Option::Some(e);
                    }
                    if #is_stop {
                        return ::core::option::Option::None;
                    }
                    before = j;
                }
                ::core::option::Option::None
            }
        };
        let test = self.unit_test(unit, &quote!(ch));
        let prev = self.prev_start_of(&quote!(p), true);
        let read_s = self.read_char(&quote!(s));
        let min_lit = Literal::usize_suffixed(min as usize);
        Some(self.push_fn(
            "sloop",
            quote! {
                let mut p = pos;
                for _ in 0..#min_lit {
                    if p == 0 {
                        return ::core::option::Option::None;
                    }
                    let s = #prev;
                    #read_s
                    if !(#test) {
                        return ::core::option::Option::None;
                    }
                    p = s;
                }
                let first = p;
                #search
            },
        ))
    }

    /// Emit a forward SIMD single-char loop that scans to the loop end, then
    /// backtracks greedily or commits atomically.
    #[cfg(test)]
    pub(in crate::emit) fn emit_vectorized_loop(
        &mut self,
        scan: ScanKind,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Ident {
        self.emit_vectorized_loop_with_candidates(scan, min, max, kind, cont, None, None, false)
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "generated grammar fields stay explicit to preserve the specialized calling convention"
    )]
    fn emit_vectorized_loop_with_candidates(
        &mut self,
        scan: ScanKind,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
        candidates: Option<&[u8]>,
        candidate_ranges: Option<&(Vec<(u8, u8)>, bool)>,
        candidates_forward: bool,
    ) -> Ident {
        let rt = self.rt.clone();
        let len_at_e = self.char_len_at(&quote!(e));
        let len_at_pos = self.char_len_at(&quote!(pos));
        let prev_from_p =
            self.prev_start_of(&quote!(p), self.dir == Dir::Backward || max == INFINITE);
        let scan_ascii_only = self.bytes
            || matches!(
                &scan,
                ScanKind::Ranges {
                    complement: true,
                    ..
                }
            );
        let candidate_guard = if max != INFINITE
            && !scan_ascii_only
            && kind == LoopKind::Greedy
            && !self.bounded_suffix_admitted
        {
            candidates.map_or_else(TokenStream::new, |candidates| {
                let candidates = candidates.iter().map(|b| Literal::u8_suffixed(*b));
                let min = Literal::usize_suffixed(min as usize);
                let max = Literal::usize_suffixed(max as usize);
                // A suffix byte must lie within the repetition's UTF-8 byte
                // envelope. Reject misses before scanning and counting its units.
                quote! {
                    let candidate_limit = bytes.len()
                        .min(pos.saturating_add(#max.saturating_mul(4usize)).saturating_add(1));
                    let candidate_floor = pos.saturating_add(#min);
                    if candidate_floor >= candidate_limit
                        || #rt::scan_to(&bytes[..candidate_limit], candidate_floor, &[ #( #candidates ),* ])
                            == candidate_limit
                    {
                        return ::core::option::Option::None;
                    }
                }
            })
        } else {
            quote! {}
        };
        let fused_forward_stops = if candidates_forward && min == 0 {
            match &scan {
                ScanKind::All => Some(Vec::new()),
                ScanKind::Stops(stops) => Some(stops.clone()),
                ScanKind::Ranges { .. } => None,
            }
        } else {
            None
        };
        let single_byte_scan = max == 1 && scan_ascii_only && !matches!(&scan, ScanKind::All);
        let initial_unit_guard =
            if (min > 0 || kind == LoopKind::Atomic || max != INFINITE) && !single_byte_scan {
                if let ScanKind::Ranges {
                    ranges,
                    complement: true,
                } = &scan
                    && !ranges.is_empty()
                    && (((max != INFINITE || min > 0) && ranges.len() == 1)
                        || ranges
                            .iter()
                            .map(|&(lo, hi)| usize::from(hi) + 1 - usize::from(lo))
                            .sum::<usize>()
                            <= 8)
                {
                    let tests = ranges.iter().map(|&(lo, hi)| {
                        let lo = Literal::u8_suffixed(lo);
                        let hi = Literal::u8_suffixed(hi);
                        quote! { (#lo..=#hi).contains(&byte) }
                    });
                    let rejected = if min == 0 {
                        let call = self.tail_call(cont, quote! { pos });
                        quote! { return #call; }
                    } else {
                        let none = self.ret_none();
                        quote! { return #none; }
                    };
                    quote! {
                        if pos >= bytes.len() {
                            #rejected
                        }
                        let byte = bytes[pos];
                        if !( #( #tests )||* ) {
                            #rejected
                        }
                    }
                } else {
                    quote! {}
                }
            } else {
                quote! {}
            };
        let bounded_scan = max != INFINITE && !matches!(&scan, ScanKind::All);
        let scan_bytes = if bounded_scan {
            quote! { scan_bytes }
        } else {
            quote! { bytes }
        };
        let scan_prep = if bounded_scan {
            let max = Literal::usize_suffixed(max as usize);
            let width = Literal::usize_suffixed(if scan_ascii_only { 1 } else { 4 });
            // Keep a vector-sized prefix; character reads and assertions retain
            // the full haystack. Small whole inputs need no clipped view.
            quote! {
                let scan_budget = #max.saturating_mul(#width).max(32usize);
                let scan_bytes = if bytes.len() > scan_budget.saturating_mul(2usize)
                    && bytes.len().saturating_sub(pos) > scan_budget
                {
                    &bytes[..pos + scan_budget]
                } else {
                    bytes
                };
            }
        } else {
            quote! {}
        };
        // The position of the first unit that does NOT match (or end of input).
        let unit_test = single_byte_scan.then(|| match &scan {
            ScanKind::Stops(stops) => {
                let stops = stops.iter().map(|b| Literal::u8_suffixed(*b));
                quote! { !(false #( || byte == #stops )*) }
            }
            ScanKind::Ranges { ranges, complement } => {
                let tests = ranges.iter().map(|&(lo, hi)| {
                    let lo = Literal::u8_suffixed(lo);
                    let hi = Literal::u8_suffixed(hi);
                    quote! { (#lo..=#hi).contains(&byte) }
                });
                let in_ranges = quote! { (false #( || #tests )*) };
                if *complement {
                    in_ranges
                } else {
                    quote! { !#in_ranges }
                }
            }
            ScanKind::All => unreachable!(),
        });
        let scan_expr = if let Some(test) = unit_test {
            quote! {
                if pos < bytes.len() && {
                    let byte = bytes[pos];
                    #test
                } {
                    pos + 1
                } else {
                    pos
                }
            }
        } else {
            match scan {
                ScanKind::All => quote! { bytes.len() },
                ScanKind::Stops(stops) => {
                    let bs = stops.iter().map(|b| Literal::u8_suffixed(*b));
                    quote! { #rt::scan_to(#scan_bytes, pos, &[ #( #bs ),* ]) }
                }
                ScanKind::Ranges { ranges, complement } => {
                    let range_lits = ranges.iter().map(|(lo, hi)| {
                        let lo = Literal::u8_suffixed(*lo);
                        let hi = Literal::u8_suffixed(*hi);
                        quote! { (#lo, #hi) }
                    });
                    let scanner = self.push_static_scanner(quote! {
                        #rt::RangeScanner::new(&[ #( #range_lits ),* ], false)
                    });
                    let call = if complement {
                        quote! { find_complement }
                    } else {
                        quote! { find }
                    };
                    // A `None` means no byte ended the run, i.e. it reaches the end of
                    // the haystack.
                    quote! {
                        #scanner()
                            .#call(#scan_bytes, pos)
                            .unwrap_or(#scan_bytes.len())
                    }
                }
            }
        };
        // Bounded loops accept the scan result when its byte length is within `max`;
        // only longer matching runs need a capped char walk.
        let find_end = if single_byte_scan {
            quote! { let end = #scan_expr; }
        } else if max == INFINITE {
            quote! {
                #scan_prep
                let end = #scan_expr;
            }
        } else if bounded_scan && scan_ascii_only {
            let max = Literal::usize_suffixed(max as usize);
            quote! {
                #scan_prep
                let end = #scan_expr.min(pos.saturating_add(#max));
            }
        } else {
            let m = Literal::usize_unsuffixed(max as usize);
            quote! {
                #scan_prep
                let scan_end = #scan_expr;
                let end = if scan_end - pos <= #m {
                    scan_end
                } else if bytes[pos..pos + #m].is_ascii() {
                    pos + #m
                } else {
                    let mut e = pos;
                    let mut c = 0usize;
                    while c < #m && e < scan_end {
                        e += #len_at_e;
                        c += 1;
                    }
                    e
                };
            }
        };
        let first_unit_proven = min == 1 && max >= 1 && !initial_unit_guard.is_empty();
        let min_guard = if min > 0 && !first_unit_proven {
            let none = self.ret_none();
            let min = Literal::usize_unsuffixed(min as usize);
            if scan_ascii_only {
                quote! { if end - pos < #min { return #none; } }
            } else {
                quote! { if end == pos { return #none; } }
            }
        } else {
            quote! {}
        };
        debug_assert!(
            !matches!(kind, LoopKind::Lazy),
            "a lazy single-char loop is emitted by `emit_general_loop`, not vectorized"
        );
        let call_end = self.tail_call(cont, quote! { end });
        let body = match kind {
            LoopKind::Atomic => quote! {
                #find_end
                #min_guard
                #call_end
            },
            LoopKind::Greedy | LoopKind::Lazy => {
                // Lowest position the greedy loop may give back to.
                let floor = if min > 0 {
                    let min = Literal::usize_unsuffixed(min as usize);
                    if scan_ascii_only {
                        quote! { let floor = pos + #min; }
                    } else {
                        quote! {
                            let floor = pos + #len_at_pos;
                        }
                    }
                } else {
                    quote! { let floor = pos; }
                };
                if let Some(candidates) = candidates {
                    let candidate_bytes = candidates;
                    let candidates: Vec<_> = candidate_bytes
                        .iter()
                        .map(|b| Literal::u8_suffixed(*b))
                        .collect();
                    if let Some(stops) = fused_forward_stops.filter(|stops| {
                        let mut all = stops.clone();
                        all.extend_from_slice(candidate_bytes);
                        all.sort_unstable();
                        all.dedup();
                        all.len() <= 3
                    }) {
                        let mut scan_bytes = stops.clone();
                        scan_bytes.extend_from_slice(candidate_bytes);
                        scan_bytes.sort_unstable();
                        scan_bytes.dedup();
                        let scan_bytes = scan_bytes.iter().map(|b| Literal::u8_suffixed(*b));
                        let hit_stop = if stops.is_empty() {
                            quote! { false }
                        } else {
                            let stops = stops.iter().map(|b| Literal::u8_suffixed(*b));
                            quote! { [ #( #stops ),* ].contains(&bytes[p]) }
                        };
                        quote! {
                            let mut from = pos;
                            loop {
                                let p = #rt::scan_to(bytes, from, &[ #( #scan_bytes ),* ]);
                                if p == bytes.len() || #hit_stop {
                                    return ::core::option::Option::None;
                                }
                                if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                                    return ::core::option::Option::Some(e);
                                }
                                from = p + 1;
                            }
                        }
                    } else if candidates_forward {
                        quote! {
                            #find_end
                            #min_guard
                            #floor
                            let mut from = floor;
                            loop {
                                let p = #rt::scan_to(bytes, from, &[ #( #candidates ),* ]);
                                if p == bytes.len() || p > end {
                                    return ::core::option::Option::None;
                                }
                                if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                                    return ::core::option::Option::Some(e);
                                }
                                from = p + 1;
                            }
                        }
                    } else {
                        quote! {
                            #find_end
                            #min_guard
                            #floor
                            if let ::core::option::Option::Some(e) = #cont(bytes, caps, end) {
                                return ::core::option::Option::Some(e);
                            }
                            let mut before = end;
                            loop {
                                let ::core::option::Option::Some(p) =
                                    #rt::scan_back_to(bytes, floor, before, &[ #( #candidates ),* ])
                                else {
                                    return ::core::option::Option::None;
                                };
                                if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                                    return ::core::option::Option::Some(e);
                                }
                                before = p;
                            }
                        }
                    }
                } else if let Some((ranges, include_high)) = candidate_ranges {
                    let range_lits = ranges.iter().map(|(lo, hi)| {
                        let lo = Literal::u8_suffixed(*lo);
                        let hi = Literal::u8_suffixed(*hi);
                        quote! { (#lo, #hi) }
                    });
                    let scanner = self.push_static_scanner(quote! {
                        #rt::RangeScanner::new(&[ #( #range_lits ),* ], #include_high)
                    });
                    let align = if self.bytes {
                        quote! {}
                    } else {
                        quote! {
                            if bytes[p] >= 0x80 {
                                p = #rt::prev_char_boundary(bytes, p + 1);
                                if p < floor {
                                    return ::core::option::Option::None;
                                }
                            }
                        }
                    };
                    quote! {
                        #find_end
                        #min_guard
                        #floor
                        if let ::core::option::Option::Some(e) = #cont(bytes, caps, end) {
                            return ::core::option::Option::Some(e);
                        }
                        let scanner = #scanner();
                        let mut before = end;
                        loop {
                            let ::core::option::Option::Some(mut p) =
                                scanner.rfind(bytes, floor, before)
                            else {
                                return ::core::option::Option::None;
                            };
                            #align
                            if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                                return ::core::option::Option::Some(e);
                            }
                            before = p;
                        }
                    }
                } else {
                    quote! {
                        #find_end
                        #min_guard
                        #floor
                        let mut p = end;
                        loop {
                            if let ::core::option::Option::Some(e) = #cont(bytes, caps, p) {
                                return ::core::option::Option::Some(e);
                            }
                            if p == floor { return ::core::option::Option::None; }
                            p = #prev_from_p;
                        }
                    }
                }
            }
        };
        self.push_fn(
            "vloop",
            quote! { #initial_unit_guard #candidate_guard #body },
        )
    }

    pub(in crate::emit) fn emit_general_loop(
        &mut self,
        child: &Node,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Ident {
        if kind == LoopKind::Atomic {
            return self.emit_atomic_general_loop(child, min, max, cont);
        }
        if max == INFINITE {
            self.emit_unbounded_general_loop(child, min, kind, cont)
        } else {
            self.emit_bounded_general_loop(child, min, max, kind, cont)
        }
    }

    /// Drive a general loop by iteration instead of recursion, when the body
    /// allows it.
    ///
    /// The recursive form exists to keep the body's frame alive: the body calls
    /// the loop's continuation, so if that continuation fails the body is still
    /// on the stack, ready to offer its next answer. Native stack depth is
    /// therefore linear in the iteration count, which is linear in the haystack
    /// — `^(?:ab|abc)+$` aborts the process on a 900 KB input.
    ///
    /// A body with no choice point has no next answer to offer, so nothing needs
    /// the frame, and the loop becomes three `while`s: run the forced minimum,
    /// extend as far as it will go, then walk back one iteration at a time
    /// offering each position to the continuation. Depth is O(1) whatever the
    /// haystack.
    ///
    /// The walk back is arithmetic when the body has a fixed byte width: the
    /// iteration that ended at `p` began at `p - width`, and nothing has to be
    /// remembered. That path is allocation-free, which matters — the crate pins
    /// its zero-allocation matching in `tests/api_allocation.rs` — and it is the one
    /// every pattern that already reached here takes, byte for byte. A lazy loop
    /// needs no walk back at all, since it offers each position on the way out,
    /// so it does not need a width either.
    ///
    /// A greedy body that can match more than one width has no such rule:
    /// `(?:a|bb)+` reaches position 4 five different ways and which boundaries
    /// lie behind it depends on the text. Those loops record their boundaries in
    /// a [`Trail`](../../../regexity/helpers/struct.Trail.html) as they extend
    /// and pop them as they walk back. That costs one `usize` per iteration —
    /// the first 32 of them inline, so only a run long enough to have been a
    /// depth problem reaches the heap at all — and it buys the same O(1) native
    /// depth, which is the trade, since the alternative is O(n) *stack* and that
    /// aborts the process rather than growing.
    ///
    /// `max` is [`INFINITE`] for an unbounded loop; a finite one differs only in
    /// stopping the extend phase at the count, which is why the counted form
    /// shares this rather than growing a second copy of the same three `while`s.
    ///
    /// `None` means the body did not qualify and the caller should emit the
    /// recursive form.
    fn emit_iterative_general_loop(
        &mut self,
        child: &Node,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Option<Ident> {
        // A nullable body needs the progress bookkeeping the recursive form
        // carries in a scratch slot, and its "an empty iteration stops the loop"
        // rule; neither is expressible as plain arithmetic. Trampoline mode
        // already keeps recursion on its heap `Vec<Frame>` stack.
        if self.trampoline || crate::reduce::min_length(child) == 0 {
            return None;
        }
        // A capture inside the body would have to be restored to what iteration
        // k left behind as the walk back passes k, and this driver's walk back
        // is arithmetic over positions with nowhere to keep a slot value. The
        // frame-stack driver keeps one per iteration, so a writing body goes
        // there whether or not it also branches.
        let writes = !capture_slot_numbers(child).is_empty();
        // A body that can answer more than once cannot be driven by a position
        // alone, but it can still be driven without recursion if its answers can
        // be named. That is a different driver, and it declines in its turn.
        if writes || has_choice_point(child, self.dir) {
            return self.emit_frame_stack_general_loop(child, min, max, kind, cont);
        }
        let width = match kind {
            LoopKind::Greedy => fixed_byte_width(child, self.bytes).filter(|w| *w > 0),
            // A lazy loop offers each position on the way out, so it needs no
            // walk back and therefore no width.
            //
            // `Atomic` never arrives: `emit_general_loop` routes it to
            // `emit_atomic_general_loop` before this function's caller runs, and
            // that caller asserts it. It shares the arm rather than declining
            // separately because declining would not make it safe -- the
            // recursive star this function falls back to is as wrong for an
            // atomic loop as the lazy shape is, so the routing is the single
            // authority and not one of three.
            LoopKind::Lazy | LoopKind::Atomic => None,
        };

        let rt = self.rt.clone();
        let accept = self.accept_ident();
        let body = self.emit(child, &accept);
        let min_lit = Literal::u32_unsuffixed(min);
        let max_lit = Literal::u32_unsuffixed(max);
        // Every iteration consumes, so reaching the minimum is a straight run;
        // failing it fails the loop.
        let forced = quote! {
            while count < #min_lit {
                match #body(bytes, caps, p) {
                    ::core::option::Option::Some(np) => {
                        p = np;
                        count += 1;
                    }
                    ::core::option::Option::None => return ::core::option::Option::None,
                }
            }
        };
        let tail_point = if max == INFINITE {
            self.alloc_memo_point()
        } else {
            None
        };
        let tail = match (kind, width) {
            _ if min == max && max != INFINITE => {
                // The forced phase exhausted the finite bound, so no iteration
                // can be added or given back before calling the continuation.
                quote! { #cont(bytes, caps, p) }
            }
            (LoopKind::Greedy, Some(w)) => {
                let w_lit = Literal::u32_unsuffixed(w);
                // Backward matching consumes towards zero, so giving an
                // iteration back moves the position the other way.
                let unwind = match self.dir {
                    Dir::Forward => quote! { p -= #w_lit; },
                    Dir::Backward => quote! { p += #w_lit; },
                };
                let (memo_entry, memo_step, memo_mark) = match tail_point {
                    Some(point) => {
                        let point = Literal::usize_unsuffixed(point);
                        (
                            quote! {
                                if caps.memo.failed(#point, p) {
                                    return ::core::option::Option::None;
                                }
                            },
                            quote! {
                                if caps.memo.failed(#point, np) {
                                    break;
                                }
                            },
                            quote! { caps.memo.mark(#point, p); },
                        )
                    }
                    None => (TokenStream::new(), TokenStream::new(), TokenStream::new()),
                };
                let extend = quote! {
                    match #body(bytes, caps, p) {
                        ::core::option::Option::Some(np) => {
                            #memo_step
                            p = np;
                            count += 1;
                        }
                        ::core::option::Option::None => break,
                    }
                };
                // An unbounded loop emits a bare `loop` rather than a comparison
                // against `u32::MAX`, so that every pattern that reached this
                // function before a finite `max` was allowed here still emits
                // byte-identical code.
                let extend = if max == INFINITE {
                    quote! { loop { #extend } }
                } else {
                    quote! { while count < #max_lit { #extend } }
                };
                quote! {
                    #memo_entry
                    #extend
                    loop {
                        if let ::core::option::Option::Some(end) = #cont(bytes, caps, p) {
                            return ::core::option::Option::Some(end);
                        }
                        #memo_mark
                        if count == #min_lit {
                            return ::core::option::Option::None;
                        }
                        count -= 1;
                        #unwind
                    }
                }
            }
            (LoopKind::Greedy, None) => {
                // The extend phase records nothing. Boundaries are only wanted
                // if the continuation fails at the far end, and filling a trail
                // on the way out for every loop that never needs one is pure
                // overhead -- measurably so: it cost `loop/nested` 19.6%.
                //
                // When the walk back *is* wanted the boundaries are recovered by
                // replaying the optional tail from its initial position. That is
                // sound for exactly the reason this driver exists at all: the body has no choice point
                // and no capture, so it is deterministic, and running it again
                // from the same position retraces the same iterations. The
                // replay is O(count) body calls against a walk back that is
                // already O(count) continuation calls, so the failing path pays
                // a constant factor and the succeeding path pays nothing.
                let (memo_entry, memo_step, memo_mark) = match tail_point {
                    Some(point) => {
                        let point = Literal::usize_unsuffixed(point);
                        (
                            quote! {
                                if caps.memo.failed(#point, p) {
                                    return ::core::option::Option::None;
                                }
                            },
                            quote! {
                                if caps.memo.failed(#point, np) {
                                    break;
                                }
                            },
                            quote! { caps.memo.mark(#point, p); },
                        )
                    }
                    None => (TokenStream::new(), TokenStream::new(), TokenStream::new()),
                };
                let extend = quote! {
                    match #body(bytes, caps, p) {
                        ::core::option::Option::Some(np) => {
                            #memo_step
                            p = np;
                            count += 1;
                        }
                        ::core::option::Option::None => break,
                    }
                };
                let extend = if max == INFINITE {
                    quote! { loop { #extend } }
                } else {
                    quote! { while count < #max_lit { #extend } }
                };
                let ctx = self.ctx_ty();
                quote! {
                    #memo_entry
                    let mandatory_end = p;
                    #extend
                    if let ::core::option::Option::Some(end) = #cont(bytes, caps, p) {
                        return ::core::option::Option::Some(end);
                    }
                    #memo_mark
                    if count == #min_lit {
                        return ::core::option::Option::None;
                    }
                    #[cold]
                    #[inline(never)]
                    fn replay(
                        bytes: &[u8],
                        caps: &mut #ctx,
                        mandatory_end: usize,
                        mut count: u32,
                    ) -> ::core::option::Option<usize> {
                        let mut trail = #rt::Trail::new();
                        let mut q = mandatory_end;
                        let mut seen: u32 = #min_lit;
                        while seen < count {
                            match #body(bytes, caps, q) {
                                ::core::option::Option::Some(nq) => {
                                    trail.push(q);
                                    q = nq;
                                    seen += 1;
                                }
                                // The replay cannot diverge from the run it is
                                // retracing, so this is unreachable; giving up is
                                // the answer that stays correct if it ever were.
                                ::core::option::Option::None => {
                                    return ::core::option::Option::None;
                                }
                            }
                        }
                        loop {
                            count -= 1;
                            let p = match trail.pop() {
                                ::core::option::Option::Some(prev) => prev,
                                ::core::option::Option::None => {
                                    return ::core::option::Option::None;
                                }
                            };
                            if let ::core::option::Option::Some(end) = #cont(bytes, caps, p) {
                                return ::core::option::Option::Some(end);
                            }
                            #memo_mark
                            if count == #min_lit {
                                return ::core::option::Option::None;
                            }
                        }
                    }
                    replay(bytes, caps, mandatory_end, count)
                }
            }
            _ => {
                // A lazy loop offers each position on the way out, so the count
                // is checked here rather than in an extend phase it does not
                // have. Unbounded emits nothing, for the same byte-identity
                // reason as the greedy arm above.
                let capped = if max == INFINITE {
                    quote! {}
                } else {
                    quote! {
                        if count == #max_lit {
                            return ::core::option::Option::None;
                        }
                    }
                };
                if let Some(point) = tail_point {
                    let point = Literal::usize_unsuffixed(point);
                    quote! {
                        let mandatory_end = p;
                        loop {
                            if caps.memo.failed(#point, p) {
                                let mut q = mandatory_end;
                                let mut seen: u32 = #min_lit;
                                while seen < count {
                                    caps.memo.mark(#point, q);
                                    match #body(bytes, caps, q) {
                                        ::core::option::Option::Some(nq) => {
                                            q = nq;
                                            seen += 1;
                                        }
                                        ::core::option::Option::None => break,
                                    }
                                }
                                return ::core::option::Option::None;
                            }
                            if let ::core::option::Option::Some(end) = #cont(bytes, caps, p) {
                                return ::core::option::Option::Some(end);
                            }
                            #capped
                            match #body(bytes, caps, p) {
                                ::core::option::Option::Some(np) => {
                                    p = np;
                                    count += 1;
                                }
                                ::core::option::Option::None => {
                                    let mut q = mandatory_end;
                                    let mut seen: u32 = #min_lit;
                                    loop {
                                        caps.memo.mark(#point, q);
                                        if seen == count {
                                            break;
                                        }
                                        match #body(bytes, caps, q) {
                                            ::core::option::Option::Some(nq) => {
                                                q = nq;
                                                seen += 1;
                                            }
                                            ::core::option::Option::None => break,
                                        }
                                    }
                                    return ::core::option::Option::None;
                                }
                            }
                        }
                    }
                } else {
                    quote! {
                        loop {
                            if let ::core::option::Option::Some(end) = #cont(bytes, caps, p) {
                                return ::core::option::Option::Some(end);
                            }
                            #capped
                            match #body(bytes, caps, p) {
                                ::core::option::Option::Some(np) => {
                                    p = np;
                                    count += 1;
                                }
                                ::core::option::Option::None => return ::core::option::Option::None,
                            }
                        }
                    }
                }
            }
        };
        let entry = self.push_fn(
            "iloop",
            quote! {
                let mut p = pos;
                let mut count: u32 = 0;
                #forced
                #tail
            },
        );
        // When `tail_point` is active on an unbounded zero-minimum loop, entry
        // is already checked and marked by `tail_point` at every visited step.
        if tail_point.is_some() && min == 0 {
            Some(entry)
        } else {
            Some(self.memo_point(&entry))
        }
    }

    /// Emit a general loop whose body *branches*, driven by an explicit stack of
    /// frames rather than by recursion.
    ///
    /// [`Self::emit_iterative_general_loop`] needs a body with one answer,
    /// because giving an iteration back then has exactly one thing to undo. A
    /// body that can answer twice at the same place — `(?:ab|abc)+`, whose body
    /// reduces to `abc?` and so matches two or three characters — has more:
    /// iteration `k` chose an answer, and giving `k` back means offering the
    /// *next* one. The recursive form holds that resumption point in a native
    /// frame, which is why its depth is the haystack's length and why a
    /// megabyte aborts the process.
    ///
    /// Here it is a `(position, next answer)` pair in a
    /// [`Frames`](regexity::Frames) stack, so the driver is a flat loop and the
    /// native depth is constant. The stack is O(iterations) and reaches the heap
    /// past its first 32 entries, which is the same bargain the trail makes:
    /// O(n) heap against a haystack the caller is already holding, in place of
    /// O(n) stack that cannot grow.
    ///
    /// **Naming an answer without reifying the body.** A body's answers are not
    /// a list the emitter can index — they are the leaves of the body's own
    /// backtracking, and enumerating them properly is the CPS transform this
    /// deliberately is not. What it does instead is emit the body once with a
    /// terminal continuation that *counts*: asked for answer `k`, it refuses the
    /// first `k` answers offered, which makes the body backtrack past them, and
    /// accepts the next. The counter lives in a scratch `Caps` slot, the same
    /// place the other loop forms keep their bookkeeping, so nothing new is
    /// threaded through the generated signatures. Answer `k` costs a body run
    /// that discards `k` answers, so exhausting a position with `A` answers
    /// costs `O(A²)` body work.
    ///
    /// **A body that answers once needs none of that.** `has_choice_point` says
    /// so — and when it does, the second answer the counter exists to reach does
    /// not exist, so the body runs against a plain `accept` and is never re-run
    /// at all. A given-back frame carries an answer index of one, and one is the
    /// index of the answer there is not, so the driver skips straight to the
    /// continuation. That is what lets this form take a body the counter could
    /// not: a backreference, a subroutine call or an unbounded inner loop is
    /// only a problem for *re-deriving* an answer, and this path derives each
    /// one exactly once.
    ///
    /// **What a writing body needs.** A capture — or `\K`, which writes the
    /// reported match start and rolls back exactly as a group does — is set by
    /// the body against a continuation that always succeeds, so `emit_capture`'s
    /// own rollback never fires and iteration `k`'s span would still be visible
    /// after `k` had been given back. The driver therefore saves the slots the
    /// body writes before each iteration runs and restores them from a
    /// [`Rollback`](regexity::Rollback) stack as each is handed back. That is
    /// also what makes re-running the body deterministic: answer `k + 1` is
    /// derived from the slot values answer `k` was derived from, not from the
    /// ones answer `k` left behind.
    ///
    /// **What it declines, and why each.** A *branching* body may hold no
    /// backreference, subroutine call or conditional, because re-running it must
    /// give the same answers in the same order and all three read state beyond
    /// the capture slots this driver restores. A body that fails that still
    /// recurses, and so does a nullable one, whose "an empty iteration stops the
    /// loop" rule this driver does not carry.
    ///
    /// An unbounded loop inside a branching body *is* accepted, which the `O(A²)`
    /// figure above makes a real trade rather than a free one: `A` is then
    /// bounded by the haystack, so a body that is genuinely ambiguous over a long
    /// run costs a factor of `A` more than the recursion did. It is still
    /// polynomial, and the alternative is not a slower answer but no answer:
    /// `^(?:[-_./+~\w]|%\d+|\s)+$` aborts the process on a 64 KiB run, which is
    /// an ordinary input and not a constructed one.
    ///
    /// **Memoization.** Re-entry is memoized as it is in the recursive form, and
    /// it has to be: the exponential in a loop is that every way of partitioning
    /// the text before a position leads back to that same position, and a flat
    /// driver re-explores exactly as eagerly as the recursion did. The point is
    /// consulted on arrival and marked when a position is given back, which is
    /// the fact `star`'s wrapper records. It is taken only for an unbounded
    /// loop, because with a finite `max` whether a position fails depends on how
    /// many iterations are left as well as on where it is.
    ///
    /// A branching body is emitted with memoization suppressed. It has to be:
    /// the skip counter is state beyond `(vertex, position)`, so a point inside
    /// the body would mark an answer that was merely being counted past as one
    /// that failed. That is the same exclusion `Emitter::loop_body` already
    /// applies to a nullable body's interior, and it costs nothing the loop's own
    /// point does not recover, since that point is the one that collapses the
    /// partitioning. A single-answer body has no counter and keeps its points.
    ///
    /// `None` means the body did not qualify and the caller should emit the
    /// recursive form.
    fn emit_frame_stack_general_loop(
        &mut self,
        child: &Node,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Option<Ident> {
        // `Atomic` is routed to `emit_atomic_general_loop` before this is
        // reached. Declining is right rather than merely unnecessary: the
        // recursive star this falls back to would be as wrong for an atomic loop
        // as this driver is.
        if matches!(kind, LoopKind::Atomic) {
            return None;
        }
        // Only a body that is asked for a second answer has to be able to
        // reproduce the first.
        let branching = has_choice_point(child, self.dir);
        if branching && !body_answers_are_enumerable(child) {
            return None;
        }
        let rt = self.rt.clone();
        let (accept, arm_answer) = if branching {
            let slot = self.alloc_slot();
            let nth = self.push_fn(
                "nth",
                quote! {
                    match caps[#slot] {
                        ::core::option::Option::Some((0, _)) => ::core::option::Option::Some(pos),
                        ::core::option::Option::Some((n, _)) => {
                            caps[#slot] = ::core::option::Option::Some((n - 1, 0));
                            ::core::option::Option::None
                        }
                        // The driver writes the slot before every call, so this
                        // is unreachable; refusing is the answer that stays
                        // correct if it ever were not.
                        ::core::option::Option::None => ::core::option::Option::None,
                    }
                },
            );
            (
                nth,
                quote! { caps[#slot] = ::core::option::Option::Some((nth as usize, 0)); },
            )
        } else {
            (self.accept_ident(), TokenStream::new())
        };
        // A single-answer body is never asked for answer one, so asking is a
        // wasted body run; the guard is what replaces the counter's refusal.
        let answer_exists = if branching {
            TokenStream::new()
        } else {
            quote! { && nth == 0 }
        };
        // On the first-answer path (`nth == 0`), no answers are skipped, so
        // memoization inside the body is sound whenever the enclosing loop is
        // memoizable. Separate that path when the body contains an inner loop
        // or memo candidate so nested loops do not lose their O(n) bound.
        let body_first = (branching
            && self.memo
            && self.loop_body == 0
            && !self.memo_unsound_here
            && body_wants_first_answer_memo(child, &self.memo_nodes, self.dir))
        .then(|| {
            let accept_first = self.accept_ident();
            self.emit(child, &accept_first)
        });
        let body = if branching {
            self.emit_in_loop_body(child, &accept)
        } else {
            self.emit(child, &accept)
        };
        let slots = capture_slot_numbers(child);
        let slot_var = |n: u32| Ident::new(&format!("saved_{n}"), Span::call_site());
        // Read before the iteration runs, kept only if it ran, and put back when
        // it is given back.
        let save: Vec<TokenStream> = slots
            .iter()
            .map(|n| {
                let slot = self
                    .capture_slot(*n)
                    .expect("loop rollback names an allocated operation slot");
                let var = slot_var(*n);
                quote! { let #var = caps[#slot]; }
            })
            .collect();
        let keep: Vec<TokenStream> = slots
            .iter()
            .map(|n| {
                let var = slot_var(*n);
                quote! { rollback.push(#var); }
            })
            .collect();
        let restore: Vec<TokenStream> = slots
            .iter()
            .rev()
            .map(|n| {
                let slot = self
                    .capture_slot(*n)
                    .expect("loop rollback names an allocated operation slot");
                quote! {
                    match rollback.pop() {
                        ::core::option::Option::Some(saved) => caps[#slot] = saved,
                        // One value is saved per slot per iteration taken and
                        // one restored per iteration given back, so the stack
                        // cannot run dry; giving up is the answer that stays
                        // correct if it ever did.
                        ::core::option::Option::None => return ::core::option::Option::None,
                    }
                }
            })
            .collect();
        let rollback_decl = if slots.is_empty() {
            TokenStream::new()
        } else {
            quote! { let mut rollback = #rt::Rollback::new(); }
        };
        let min_lit = Literal::u32_unsuffixed(min);
        let max_lit = Literal::u32_unsuffixed(max);
        // `count >= 0` is vacuous and would be linted as such, so a loop with no
        // minimum emits no test at all.
        let reached_min = if min == 0 {
            quote! { true }
        } else {
            quote! { count >= #min_lit }
        };
        let under_max = if max == INFINITE {
            quote! { true }
        } else {
            quote! { count < #max_lit }
        };
        let required_byte_available = if self.dir == Dir::Forward {
            let leading = leading_ascii_byte(child);
            let leading_check = leading.map_or_else(TokenStream::new, |byte| {
                let byte = Literal::u8_unsuffixed(byte);
                quote! { && bytes.get(p) == ::core::option::Option::Some(&#byte) }
            });
            let scan_check = if node_has_loop(child) {
                required_ascii_bytes(child)
                    .into_iter()
                    .filter(|&byte| Some(byte) != leading)
                    .min()
                    .map_or_else(TokenStream::new, |byte| {
                        let byte = Literal::u8_unsuffixed(byte);
                        let scan_from = if leading.is_some() {
                            quote! { p + 1 }
                        } else {
                            quote! { p }
                        };
                        quote! { && #rt::contains_byte(bytes, #scan_from, #byte) }
                    })
            } else {
                TokenStream::new()
            };
            quote! { #leading_check #scan_check }
        } else {
            TokenStream::new()
        };
        let try_cont = quote! {
            if #reached_min {
                if let ::core::option::Option::Some(end) = #cont(bytes, caps, p) {
                    return ::core::option::Option::Some(end);
                }
            }
        };
        // A greedy loop offers the continuation only once every way of iterating
        // further has been refused; a lazy one offers it the moment it arrives,
        // and `nth == 0` is what "arrives" means — a frame given back carries an
        // answer index of at least one, because the index is advanced before the
        // frame is pushed.
        let (lazy_cont, greedy_cont) = match kind {
            LoopKind::Lazy => (quote! { if nth == 0 { #try_cont } }, TokenStream::new()),
            LoopKind::Greedy | LoopKind::Atomic => (TokenStream::new(), try_cont),
        };
        let point = if max == INFINITE {
            self.alloc_memo_point()
        } else {
            None
        };
        let (memo_ok, memo_mark) = match point {
            Some(point) => {
                let point = Literal::usize_unsuffixed(point);
                (
                    quote! { !(#reached_min && caps.memo.failed(#point, p)) },
                    quote! { if #reached_min { caps.memo.mark(#point, p); } },
                )
            }
            None => (quote! { true }, TokenStream::new()),
        };
        let try_body = if let Some(body_first) = body_first {
            quote! {
                let matched = if nth == 0 {
                    #body_first(bytes, caps, p)
                } else {
                    #arm_answer
                    #body(bytes, caps, p)
                };
                if let ::core::option::Option::Some(np) = matched {
                    #( #keep )*
                    frames.push(p, nth + 1);
                    p = np;
                    count += 1;
                    nth = 0;
                    extended = true;
                }
            }
        } else {
            quote! {
                #arm_answer
                if let ::core::option::Option::Some(np) = #body(bytes, caps, p) {
                    #( #keep )*
                    frames.push(p, nth + 1);
                    p = np;
                    count += 1;
                    nth = 0;
                    extended = true;
                }
            }
        };
        let entry = self.push_fn(
            "floop",
            quote! {
                let mut frames = #rt::Frames::new();
                #rollback_decl
                let mut p = pos;
                let mut count: u32 = 0;
                let mut nth: u32 = 0;
                loop {
                    let mut extended = false;
                    if #memo_ok {
                        #lazy_cont
                        if #under_max #answer_exists #required_byte_available {
                            #( #save )*
                            #try_body
                        }
                        if !extended {
                            #greedy_cont
                            #memo_mark
                        }
                    }
                    if !extended {
                        match frames.pop() {
                            ::core::option::Option::Some((prev, next)) => {
                                #( #restore )*
                                p = prev;
                                nth = next;
                                count -= 1;
                            }
                            ::core::option::Option::None => {
                                return ::core::option::Option::None;
                            }
                        }
                    }
                }
            },
        );
        Some(entry)
    }

    pub(in crate::emit) fn emit_unbounded_general_loop(
        &mut self,
        child: &Node,
        min: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Ident {
        debug_assert!(
            !matches!(kind, LoopKind::Atomic),
            "an atomic unbounded loop is emitted as an atomic group, not as a star"
        );
        if let Some(iterative) = self.emit_iterative_general_loop(child, min, INFINITE, kind, cont)
        {
            return iterative;
        }
        // The zero-progress guard exists to stop a body that can match empty from
        // looping forever. A body that always consumes at least one character
        // cannot do that, so the guard is dead code there -- and, more valuably,
        // the slot it reads is the only reason a vertex inside the body can
        // answer differently at the same position. Without it the body's failures
        // are a function of `(vertex, position)` again, so memoization is sound
        // inside it. That is what keeps `(?:\w+\s*)+$` from being exponential.
        let nullable_body = crate::reduce::min_length(child) == 0;
        let preserve_consuming = nullable_body && self.preserve_consuming_captures;
        let star = self.fresh("star");
        // Advanced matches loop again. Empty matches stop; Rust only permits
        // the initial empty iteration to publish captures.
        let slot = if nullable_body {
            // Record each iteration start to detect empty matches. Rust also
            // uses the second member to distinguish the initial iteration.
            self.alloc_slot()
        } else {
            // Never read, and never written either; the value only has to be a
            // syntactically valid index for the quoting below.
            self.capture_slot(0)
                .expect("every matcher layout reserves the whole-match slot")
        };
        // Re-entry is memoized for both shapes. The exponential in a loop is not
        // that the continuation is re-run, it is that the *same* re-entry
        // position is reached by every way of partitioning the text before it;
        // collapsing re-entry on position makes the loop do one unit of work per
        // position instead of one per path. This is sound even for a nullable
        // body, whose iterations are otherwise start-dependent, because `star`
        // overwrites the progress slot before reading anything: its answer at a
        // given position does not depend on the incoming slot value. Nesting
        // inside another general loop's body is still excluded by `memo_point`.
        let star_memo = self.memo_point(&star);
        let decide = if nullable_body {
            let call_cont = self.tail_call(cont, quote! { pos });
            let call_star = self.tail_call(&star_memo, quote! { pos });
            let none = self.ret_none();
            let empty = if preserve_consuming {
                quote! {
                    if matches!(caps[#slot], ::core::option::Option::Some((_, 1))) {
                        #call_cont
                    } else {
                        #none
                    }
                }
            } else if kind == LoopKind::Lazy {
                none
            } else {
                call_cont
            };
            self.push_fn(
                "ldecide",
                quote! {
                    let start = match caps[#slot] {
                        ::core::option::Option::Some((s, _)) => s,
                        ::core::option::Option::None => pos,
                    };
                    if pos != start {
                        #call_star
                    } else {
                        #empty
                    }
                },
            )
        } else {
            // An iteration always advanced, so the guard's test is a constant
            // and re-entry can go straight to the memoized body.
            star_memo.clone()
        };
        let child_then_decide = if nullable_body {
            self.emit_in_loop_body(child, &decide)
        } else {
            self.emit(child, &decide)
        };
        let progress = if preserve_consuming {
            quote! { (pos, 0) }
        } else {
            quote! { (pos, pos) }
        };
        let body = if self.trampoline {
            match (kind, nullable_body) {
                (LoopKind::Greedy | LoopKind::Atomic, true) => quote! {
                    let saved = caps[#slot];
                    caps[#slot] = ::core::option::Option::Some(#progress);
                    tr.stack.push(Frame::RestoreSlotAndTry {
                        slot: #slot,
                        prev: saved,
                        next: #cont,
                        pos,
                    });
                    Step::Call(#child_then_decide, pos)
                },
                (LoopKind::Greedy | LoopKind::Atomic, false) => quote! {
                    tr.stack.push(Frame::TryNext { next: #cont, pos });
                    Step::Call(#child_then_decide, pos)
                },
                (LoopKind::Lazy, true) => {
                    let lazy_more = self.push_fn(
                        "lmore",
                        quote! {
                            let saved = caps[#slot];
                            caps[#slot] = ::core::option::Option::Some(#progress);
                            tr.stack.push(Frame::RestoreSlotOnNone {
                                slot: #slot,
                                prev: saved,
                            });
                            Step::Call(#child_then_decide, pos)
                        },
                    );
                    quote! {
                        tr.stack.push(Frame::TryNext { next: #lazy_more, pos });
                        Step::Call(#cont, pos)
                    }
                }
                (LoopKind::Lazy, false) => quote! {
                    tr.stack.push(Frame::TryNext {
                        next: #child_then_decide,
                        pos,
                    });
                    Step::Call(#cont, pos)
                },
            }
        } else {
            match (kind, nullable_body) {
                (LoopKind::Greedy | LoopKind::Atomic, true) => quote! {
                    let saved = caps[#slot];
                    caps[#slot] = ::core::option::Option::Some(#progress);
                    if let ::core::option::Option::Some(end) = #child_then_decide(bytes, caps, pos) {
                        return ::core::option::Option::Some(end);
                    }
                    caps[#slot] = saved;
                    #cont(bytes, caps, pos)
                },
                (LoopKind::Greedy | LoopKind::Atomic, false) => quote! {
                    if let ::core::option::Option::Some(end) = #child_then_decide(bytes, caps, pos) {
                        return ::core::option::Option::Some(end);
                    }
                    #cont(bytes, caps, pos)
                },
                (LoopKind::Lazy, true) => quote! {
                    if let ::core::option::Option::Some(end) = #cont(bytes, caps, pos) {
                        return ::core::option::Option::Some(end);
                    }
                    let saved = caps[#slot];
                    caps[#slot] = ::core::option::Option::Some(#progress);
                    let r = #child_then_decide(bytes, caps, pos);
                    if r.is_none() {
                        caps[#slot] = saved;
                    }
                    r
                },
                (LoopKind::Lazy, false) => quote! {
                    if let ::core::option::Option::Some(end) = #cont(bytes, caps, pos) {
                        return ::core::option::Option::Some(end);
                    }
                    #child_then_decide(bytes, caps, pos)
                },
            }
        };
        self.push_named_fn(&star, false, body);
        if preserve_consuming {
            // Like the tagged Rust NFA, place the cycle after the first body.
            // An initial empty iteration participates, but a later empty one
            // fails and rolls back its captures before the loop's exit is tried.
            // The scratch pair's second member marks that first iteration, so
            // both entries share one emitted body even for nested loops.
            let first_body = if self.trampoline {
                quote! {
                    let saved = caps[#slot];
                    caps[#slot] = ::core::option::Option::Some((pos, 1));
                    tr.stack.push(Frame::RestoreSlotOnNone {
                        slot: #slot,
                        prev: saved,
                    });
                    Step::Call(#child_then_decide, pos)
                }
            } else {
                quote! {
                    let saved = caps[#slot];
                    caps[#slot] = ::core::option::Option::Some((pos, 1));
                    let result = #child_then_decide(bytes, caps, pos);
                    if result.is_none() {
                        caps[#slot] = saved;
                    }
                    result
                }
            };
            let first = self.push_fn("lentry", first_body);
            let first = self.memo_point(&first);
            if min > 0 {
                return self.emit_mandatory_copies(child, min - 1, kind, &first);
            }
            if self.trampoline {
                return match kind {
                    LoopKind::Greedy | LoopKind::Atomic => self.push_fn(
                        "loptional",
                        quote! {
                            tr.stack.push(Frame::TryNext { next: #cont, pos });
                            Step::Call(#first, pos)
                        },
                    ),
                    LoopKind::Lazy => self.push_fn(
                        "loptional",
                        quote! {
                            tr.stack.push(Frame::TryNext { next: #first, pos });
                            Step::Call(#cont, pos)
                        },
                    ),
                };
            }
            return match kind {
                LoopKind::Greedy | LoopKind::Atomic => self.push_fn(
                    "loptional",
                    quote! {
                        if let ::core::option::Option::Some(end) = #first(bytes, caps, pos) {
                            return ::core::option::Option::Some(end);
                        }
                        #cont(bytes, caps, pos)
                    },
                ),
                LoopKind::Lazy => self.push_fn(
                    "loptional",
                    quote! {
                        if let ::core::option::Option::Some(end) = #cont(bytes, caps, pos) {
                            return ::core::option::Option::Some(end);
                        }
                        #first(bytes, caps, pos)
                    },
                ),
            };
        }
        // The first entry goes through the same guard, so a position already
        // known to fail is not re-explored on the way in either.
        let mut entry = if nullable_body { star_memo } else { decide };
        entry = self.emit_mandatory_copies(child, min, kind, &entry);
        entry
    }

    /// Emit `min` mandatory copies of a loop body ahead of `cont`, straight-line
    /// while the build-time budget lasts and as a counted loop once it does not.
    ///
    /// The mandatory copies are the one thing `MAX_UNROLL` never bounded, and
    /// they are unbounded in a user-supplied integer. Splitting the run rather
    /// than choosing one shape for all of it keeps the fast form for the counts
    /// people actually write while making the tail flat: `X{n}` is a mandatory
    /// sequence, so `k` copies followed by an `X{n-k}` counted loop matches
    /// exactly what `n` copies match, for any `k`.
    ///
    /// The counted form is already trusted for a mandatory prefix — a bounded
    /// loop whose optional span exceeds `MAX_UNROLL` hands it the full `min`
    /// today. With `min == max` its progress guard degenerates to "force every
    /// iteration", which is what an unrolled run does, including letting an
    /// empty body consume a copy.
    fn emit_mandatory_copies(
        &mut self,
        child: &Node,
        min: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Ident {
        let mut next = cont.clone();
        for done in 0..min {
            if self.over_budget() {
                let left = min - done;
                return self.emit_counted_general_loop(child, left, left, kind, &next);
            }
            next = self.emit(child, &next);
        }
        next
    }

    /// Emit a finite-max general loop by counting rather than unrolling.
    ///
    /// The unrolled form costs `max` copies of the body; this costs one, at the
    /// price of a counter read and write per iteration. The counter lives in a
    /// scratch `Caps` slot, the same place the unbounded loop keeps its
    /// progress bookkeeping, so nothing new has to be threaded through the
    /// generated signatures.
    ///
    /// Backtracking is preserved exactly: the recursion *is* the backtrack
    /// stack, as it is in the unrolled form. A greedy loop tries one more
    /// iteration before it will stop, a lazy one tries stopping first, and
    /// neither may stop below `min`. Termination is guaranteed by `max` alone,
    /// so an empty iteration needs no special handling here — matching the
    /// unrolled form, which also lets an empty body consume a copy.
    fn emit_counted_general_loop(
        &mut self,
        child: &Node,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Ident {
        // `rep` calls the body, which calls `rep`, so depth is linear in the
        // count -- and a count is written in the pattern, so this shape reached
        // the stack limit with no hostile input at all: `(?:abc){1,100000}`
        // aborted the process. The iterative form has the same qualifying
        // conditions here as for an unbounded loop and is tried first for the
        // same reason.
        //
        // `Atomic` is excluded rather than shared. It cannot arrive --
        // `emit_general_loop` routes it to `emit_atomic_general_loop`, which is
        // already iterative -- but the shared arm below treats it as greedy,
        // while `emit_iterative_general_loop` would treat it as lazy, and a
        // silent disagreement between two dead paths is worth one line to avoid.
        if !matches!(kind, LoopKind::Atomic)
            && let Some(iterative) = self.emit_iterative_general_loop(child, min, max, kind, cont)
        {
            return iterative;
        }
        let slot = self.alloc_slot();
        let min_lit = Literal::u32_unsuffixed(min);
        let max_lit = Literal::u32_unsuffixed(max);
        let rep = self.fresh("rep");
        let child_then_rep = self.emit_in_loop_body(child, &rep);

        // The slot carries the count and the position the current iteration
        // started at, so the next entry can tell whether that iteration consumed
        // anything. `usize::MAX` marks "no iteration yet", which no real position
        // can equal, so the first one is never mistaken for empty.
        //
        // Beyond `min`, an empty iteration stops the loop -- the same rule the
        // unbounded loop applies, and for a sharper reason here: without it a
        // nullable body can pad any match with empty iterations at every
        // position, and the number of ways to interleave them with the real ones
        // is exponential. Below `min` they are still forced, because `(?:a){3}`
        // must be allowed to reach three.
        if self.trampoline {
            let rep_body = match kind {
                LoopKind::Greedy | LoopKind::Atomic => quote! {
                    let (n, prev) = match caps[#slot] {
                        ::core::option::Option::Some(state) => state,
                        ::core::option::Option::None => (0, usize::MAX),
                    };
                    let can_more = n < #max_lit && (n < #min_lit || pos != prev);
                    let can_stop = n >= #min_lit;
                    if can_more {
                        caps[#slot] = ::core::option::Option::Some((n + 1, pos));
                        if can_stop {
                            tr.stack.push(Frame::RestoreSlotAndTry {
                                slot: #slot,
                                prev: ::core::option::Option::Some((n, prev)),
                                next: #cont,
                                pos,
                            });
                        } else {
                            tr.stack.push(Frame::RestoreSlotOnNone {
                                slot: #slot,
                                prev: ::core::option::Option::Some((n, prev)),
                            });
                        }
                        Step::Call(#child_then_rep, pos)
                    } else if can_stop {
                        Step::Call(#cont, pos)
                    } else {
                        Step::Return(::core::option::Option::None)
                    }
                },
                LoopKind::Lazy => {
                    let rep_more = self.push_fn(
                        "rep_more",
                        quote! {
                            let (n, prev) = match caps[#slot] {
                                ::core::option::Option::Some(state) => state,
                                ::core::option::Option::None => (0, usize::MAX),
                            };
                            caps[#slot] = ::core::option::Option::Some((n + 1, pos));
                            tr.stack.push(Frame::RestoreSlotOnNone {
                                slot: #slot,
                                prev: ::core::option::Option::Some((n, prev)),
                            });
                            Step::Call(#child_then_rep, pos)
                        },
                    );
                    quote! {
                        let (n, prev) = match caps[#slot] {
                            ::core::option::Option::Some(state) => state,
                            ::core::option::Option::None => (0, usize::MAX),
                        };
                        let can_more = n < #max_lit && (n < #min_lit || pos != prev);
                        let can_stop = n >= #min_lit;
                        if can_stop {
                            if can_more {
                                tr.stack.push(Frame::TryNext { next: #rep_more, pos });
                            }
                            Step::Call(#cont, pos)
                        } else if can_more {
                            Step::Call(#rep_more, pos)
                        } else {
                            Step::Return(::core::option::Option::None)
                        }
                    }
                }
            };
            self.push_named_fn(&rep, false, rep_body);
        } else {
            let more = quote! {
                if n < #max_lit && (n < #min_lit || pos != prev) {
                    caps[#slot] = ::core::option::Option::Some((n + 1, pos));
                    if let ::core::option::Option::Some(end) = #child_then_rep(bytes, caps, pos) {
                        return ::core::option::Option::Some(end);
                    }
                    caps[#slot] = ::core::option::Option::Some((n, prev));
                }
            };
            let stop = quote! {
                if n >= #min_lit
                    && let ::core::option::Option::Some(end) = #cont(bytes, caps, pos)
                {
                    return ::core::option::Option::Some(end);
                }
            };
            let body = match kind {
                LoopKind::Greedy | LoopKind::Atomic => quote! { #more #stop },
                LoopKind::Lazy => quote! { #stop #more },
            };
            self.push_named_fn(
                &rep,
                false,
                quote! {
                    let (n, prev) = match caps[#slot] {
                        ::core::option::Option::Some(state) => state,
                        ::core::option::Option::None => (0, usize::MAX),
                    };
                    #body
                    ::core::option::Option::None
                },
            );
        }

        // Entering the loop starts a fresh count. Every entry goes through here,
        // including a re-entry from an enclosing loop that backtracked, so a
        // count left behind by an earlier successful match cannot leak in.
        let call_rep = self.tail_call(&rep, quote! { pos });
        self.push_fn(
            "rep_entry",
            quote! {
                caps[#slot] = ::core::option::Option::Some((0, usize::MAX));
                #call_rep
            },
        )
    }

    pub(in crate::emit) fn emit_bounded_general_loop(
        &mut self,
        child: &Node,
        min: u32,
        max: u32,
        kind: LoopKind,
        cont: &Ident,
    ) -> Ident {
        // The optional layers are what unrolling costs at *match* time, and what
        // blows up there; the mandatory `min` copies are a straight-line prefix
        // either way. Emitted size is the other axis, and it is bounded by the
        // budget rather than by this limit -- past it, both halves count.
        if max - min > MAX_UNROLL || self.over_budget() {
            return self.emit_counted_general_loop(child, min, max, kind, cont);
        }
        let mut next = cont.clone();
        for _ in 0..(max - min) {
            let inner = next.clone();
            let child_then = self.emit(child, &inner);
            debug_assert!(
                !matches!(kind, LoopKind::Atomic),
                "an atomic bounded loop is emitted as an atomic group, not unrolled"
            );
            let body = if self.trampoline {
                match kind {
                    LoopKind::Greedy | LoopKind::Atomic => quote! {
                        tr.stack.push(Frame::TryNext { next: #cont, pos });
                        Step::Call(#child_then, pos)
                    },
                    LoopKind::Lazy => quote! {
                        tr.stack.push(Frame::TryNext { next: #child_then, pos });
                        Step::Call(#cont, pos)
                    },
                }
            } else {
                match kind {
                    LoopKind::Greedy | LoopKind::Atomic => quote! {
                        if let ::core::option::Option::Some(end) = #child_then(bytes, caps, pos) {
                            return ::core::option::Option::Some(end);
                        }
                        #cont(bytes, caps, pos)
                    },
                    LoopKind::Lazy => quote! {
                        if let ::core::option::Option::Some(end) = #cont(bytes, caps, pos) {
                            return ::core::option::Option::Some(end);
                        }
                        #child_then(bytes, caps, pos)
                    },
                }
            };
            next = self.push_fn("opt", body);
        }
        self.emit_mandatory_copies(child, min, kind, &next)
    }

    pub(in crate::emit) fn emit_atomic_general_loop(
        &mut self,
        child: &Node,
        min: u32,
        max: u32,
        cont: &Ident,
    ) -> Ident {
        let progress_slot = (self.preserve_consuming_captures
            && max == INFINITE
            && crate::reduce::min_length(child) == 0)
            .then(|| self.alloc_slot());
        let accept = if let Some(slot) = progress_slot {
            let none = self.ret_none();
            let some = self.ret_some(quote! { pos });
            self.push_fn(
                "aprogress",
                quote! {
                    if matches!(caps[#slot], ::core::option::Option::Some((start, 0)) if start == pos) {
                        #none
                    } else {
                        #some
                    }
                },
            )
        } else {
            self.accept_ident()
        };
        let child_fn = if progress_slot.is_some() {
            self.emit_in_loop_body(child, &accept)
        } else {
            self.emit(child, &accept)
        };
        if self.trampoline {
            let slots = self.capture_slot_literals(child);
            let min_lit = Literal::u32_unsuffixed(min);
            let max_reached = if max == INFINITE {
                quote! { false }
            } else {
                let max_lit = Literal::u32_unsuffixed(max);
                quote! { (count as u32) >= #max_lit }
            };
            let progress = match self.dir {
                Dir::Forward => quote! { np > p },
                Dir::Backward => quote! { np < p },
            };
            let forced_start = progress_slot.map(|slot| {
                quote! { caps[#slot] = ::core::option::Option::Some((p, 1)); }
            });
            let optional_start = progress_slot.map(|slot| {
                quote! {
                    caps[#slot] = ::core::option::Option::Some((p, if count == 0 { 1 } else { 0 }));
                }
            });
            let resume = self.fresh("aloop_res");
            let ctx = self.ctx_ty();
            let step = self.step_guard();
            self.funcs.push(quote! {
                #[inline]
                fn #resume(
                    bytes: &[u8],
                    caps: &mut #ctx,
                    tr: &mut Trampoline,
                    a: usize,
                    b: usize,
                    c: usize,
                    result: ::core::option::Option<usize>,
                ) -> Step {
                    const SLOTS: &[usize] = &[ #( #slots ),* ];
                    let _ = bytes;
                    #step
                    let p = a;
                    let count = b;
                    let save_base = c;
                    if (count as u32) < #min_lit {
                        match result {
                            ::core::option::Option::Some(np) => {
                                let p = np;
                                let count = count + 1;
                                if (count as u32) < #min_lit {
                                    #forced_start
                                    tr.stack.push(Frame::Loop {
                                        resume: #resume,
                                        a: p,
                                        b: count,
                                        c: save_base,
                                    });
                                    Step::Call(#child_fn, p)
                                } else if #max_reached {
                                    if !SLOTS.is_empty() {
                                        tr.stack.push(Frame::RestoreCapsOnNone {
                                            slots: SLOTS,
                                            save_base,
                                        });
                                    }
                                    Step::Call(#cont, p)
                                } else {
                                    #optional_start
                                    tr.stack.push(Frame::Loop {
                                        resume: #resume,
                                        a: p,
                                        b: count,
                                        c: save_base,
                                    });
                                    Step::Call(#child_fn, p)
                                }
                            }
                            ::core::option::Option::None => {
                                restore_slots(caps, &mut tr.saved_caps, SLOTS, save_base);
                                Step::Return(::core::option::Option::None)
                            }
                        }
                    } else {
                        match result {
                            ::core::option::Option::Some(np) if #progress => {
                                let p = np;
                                let count = count + 1;
                                if #max_reached {
                                    if !SLOTS.is_empty() {
                                        tr.stack.push(Frame::RestoreCapsOnNone {
                                            slots: SLOTS,
                                            save_base,
                                        });
                                    }
                                    Step::Call(#cont, p)
                                } else {
                                    #optional_start
                                    tr.stack.push(Frame::Loop {
                                        resume: #resume,
                                        a: p,
                                        b: count,
                                        c: save_base,
                                    });
                                    Step::Call(#child_fn, p)
                                }
                            }
                            _ => {
                                if !SLOTS.is_empty() {
                                    tr.stack.push(Frame::RestoreCapsOnNone {
                                        slots: SLOTS,
                                        save_base,
                                    });
                                }
                                Step::Call(#cont, p)
                            }
                        }
                    }
                }
            });
            return self.push_fn(
                "aloop",
                quote! {
                    const SLOTS: &[usize] = &[ #( #slots ),* ];
                    let p = pos;
                    let count: usize = 0;
                    let save_base = save_slots(caps, &mut tr.saved_caps, SLOTS);
                    if (count as u32) < #min_lit {
                        #forced_start
                        tr.stack.push(Frame::Loop {
                            resume: #resume,
                            a: p,
                            b: count,
                            c: save_base,
                        });
                        Step::Call(#child_fn, p)
                    } else if #max_reached {
                        if !SLOTS.is_empty() {
                            tr.stack.push(Frame::RestoreCapsOnNone {
                                slots: SLOTS,
                                save_base,
                            });
                        }
                        Step::Call(#cont, p)
                    } else {
                        #optional_start
                        tr.stack.push(Frame::Loop {
                            resume: #resume,
                            a: p,
                            b: count,
                            c: save_base,
                        });
                        Step::Call(#child_fn, p)
                    }
                },
            );
        }
        // Every intermediate start reaches the same committed end on this path.
        let tail_point = (max == INFINITE
            && crate::reduce::min_length(child) > 0
            && child.memo_safe()
            && capture_slot_numbers(child).is_empty())
        .then(|| self.alloc_memo_point())
        .flatten();
        let (cached_run, save_run) = match (
            tail_point,
            fixed_byte_width(child, self.bytes).filter(|width| *width > 0),
        ) {
            (Some(point), Some(width)) => {
                let slot = self.alloc_slot();
                let point = Literal::usize_unsuffixed(point);
                let width = Literal::u32_unsuffixed(width);
                let in_run = match self.dir {
                    Dir::Forward => quote! {
                        p >= start && p <= end && (p - start) % #width == 0
                    },
                    Dir::Backward => quote! {
                        p <= start && p >= end && (start - p) % #width == 0
                    },
                };
                (
                    quote! {
                        if caps.memo.failed(#point, p) {
                            return ::core::option::Option::None;
                        }
                        let run_start = p;
                        if let ::core::option::Option::Some((start, end)) = caps[#slot]
                            && #in_run
                        {
                            p = end;
                        }
                    },
                    quote! { caps[#slot] = ::core::option::Option::Some((run_start, p)); },
                )
            }
            _ => (TokenStream::new(), TokenStream::new()),
        };
        let (memo_start, memo_stop, result) = match tail_point {
            Some(point) => {
                let point = Literal::usize_unsuffixed(point);
                (
                    quote! { let mandatory_end = p; },
                    quote! {
                        if caps.memo.failed(#point, p) {
                            break;
                        }
                    },
                    quote! {{
                        let r = if caps.memo.failed(#point, p) {
                            ::core::option::Option::None
                        } else {
                            #cont(bytes, caps, p)
                        };
                        if r.is_none() {
                            let mut q = mandatory_end;
                            loop {
                                caps.memo.mark(#point, q);
                                if q == p {
                                    break;
                                }
                                match #child_fn(bytes, caps, q) {
                                    ::core::option::Option::Some(np) => q = np,
                                    ::core::option::Option::None => break,
                                }
                            }
                        }
                        r
                    }},
                )
            }
            None => (
                TokenStream::new(),
                TokenStream::new(),
                quote! { #cont(bytes, caps, p) },
            ),
        };
        // Reject repeated empty iterations inside the body so alternatives can
        // backtrack and capture writes roll back. Initial and mandatory empty
        // iterations still participate. Finite repeats and PCRE retain final
        // empty captures because they do not use Rust's unbounded cycle rule.
        let forced_start = progress_slot.map(|slot| {
            quote! { caps[#slot] = ::core::option::Option::Some((p, 1)); }
        });
        let optional_start = progress_slot.map(|slot| {
            quote! {
                caps[#slot] = ::core::option::Option::Some((p, if count == 0 { 1 } else { 0 }));
            }
        });
        // Successful body captures must also roll back if the continuation fails.
        let (save, restore) = capture_save_restore(child, self.capture_layout);
        let min_lit = Literal::u32_unsuffixed(min);
        let max_cap = if max == INFINITE {
            quote! {}
        } else {
            let max_lit = Literal::u32_unsuffixed(max);
            quote! { if (count as u32) >= #max_lit { break; } }
        };
        let progress = match self.dir {
            Dir::Forward => quote! { np > p },
            Dir::Backward => quote! { np < p },
        };
        // The mandatory minimum iterations are forced even if they match empty;
        // beyond the minimum, an empty (non-progressing) iteration stops the loop.
        // Emitted unconditionally: when `min == 0` the generated `while (count as
        // u32) < 0` never executes, so no host-side `if min > 0` guard is needed
        // (dropping that guard also removes an equivalent `>`->`>=` mutant that no
        // behavioural test could distinguish).
        let forced = quote! {
            while (count as u32) < #min_lit {
                #forced_start
                match #child_fn(bytes, caps, p) {
                    ::core::option::Option::Some(np) => {
                        p = np;
                        count += 1;
                    }
                    ::core::option::Option::None => {
                        #( #restore )*
                        return ::core::option::Option::None;
                    }
                }
            }
        };
        self.push_fn(
            "aloop",
            quote! {
                let mut p = pos;
                let mut count: usize = 0;
                #( #save )*
                #forced
                #memo_start
                #cached_run
                loop {
                    #max_cap
                    #memo_stop
                    #optional_start
                    match #child_fn(bytes, caps, p) {
                        ::core::option::Option::Some(np) if #progress => {
                            p = np;
                            count += 1;
                        }
                        _ => break,
                    }
                }
                #save_run
                let r = #result;
                if r.is_none() {
                    #( #restore )*
                }
                r
            },
        )
    }
}

/// Whether a loop body's answers can be enumerated by re-running it with a skip
/// counter, which is what [`Emitter::emit_frame_stack_general_loop`] needs of a
/// body that can answer more than once.
///
/// The requirement is *reproducibility*: re-running the body from the same
/// position with the same state must offer the same answers in the same order,
/// or answer `k + 1` is not the successor of the answer the loop actually took.
/// The recursion is looking for the constructs that read or write state the
/// driver does not put back.
///
/// The driver restores every capture slot the body writes, and `\K`'s slot with
/// them, so a group, an assertion that leaves captures behind, and `\K` itself
/// are all reproducible. What is not is a backreference, whose answer depends on
/// text captured by a group that may lie *outside* the body and be rewritten by
/// the loop's own continuation; a subroutine call, which consults a recursion
/// guard slot that is not a capture; and a conditional, which branches on
/// whether a group participated. All three still recurse.
///
/// An unbounded loop is reproducible and so is accepted, but not for free:
/// asking for answer `k` costs a run that discards `k` answers, so a position
/// offering `A` of them costs `O(A²)` to exhaust, and an unbounded loop makes
/// `A` a property of the haystack rather than of the pattern. That is a real
/// cost paid for a real one — the alternative for those bodies is the recursive
/// star, whose native depth is the iteration count, and which aborts the process
/// on an ordinary long input.
fn body_answers_are_enumerable(node: &Node) -> bool {
    match node {
        Node::Empty
        | Node::Nothing
        | Node::One(_)
        | Node::Notone(_)
        | Node::Set(_)
        | Node::Multi(_)
        | Node::Anchor(_)
        | Node::Boundary(_)
        // Writes one slot, which the driver saves and restores with the capture
        // slots, and writes the same value every time it is run at the same
        // position.
        | Node::MatchStartReset => true,
        Node::Backreference { .. }
        | Node::BackreferenceConditional { .. }
        | Node::SubroutineCall { .. }
        | Node::ExpressionConditional { .. } => false,
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().all(body_answers_are_enumerable),
        // Zero width and one answer however its child backtracks inside it, so
        // what matters is only whether re-running that child retraces it.
        Node::Atomic(child)
        | Node::Capture { child, .. }
        | Node::Lookaround { child, .. } => body_answers_are_enumerable(child),
        Node::SingleLoop { .. } => true,
        Node::Loop { child, .. } => body_answers_are_enumerable(child),
    }
}

fn body_wants_first_answer_memo(
    node: &Node,
    memo_nodes: &FastHashSet<*const Node>,
    dir: Dir,
) -> bool {
    if memo_nodes.contains(&ptr::from_ref(node)) {
        return true;
    }
    match node {
        Node::Loop { max: INFINITE, .. } => true,
        Node::Loop { child, max, .. } => {
            (*max > 1 && has_choice_point(child, dir))
                || body_wants_first_answer_memo(child, memo_nodes, dir)
        }
        Node::Concatenate(v) | Node::Alternate(v) => v
            .iter()
            .any(|child| body_wants_first_answer_memo(child, memo_nodes, dir)),
        Node::Atomic(child) | Node::Capture { child, .. } | Node::Lookaround { child, .. } => {
            body_wants_first_answer_memo(child, memo_nodes, dir)
        }
        _ => false,
    }
}

/// The ASCII member ranges of a class whose backward run is found by
/// [`Emitter::backward_mixed_run_start`]: one whose ASCII membership is known at
/// compile time but whose high members need a decode.
fn mixed_run_members(unit: &SingleUnit, bytes_mode: bool) -> Option<Vec<(u8, u8)>> {
    match unit {
        SingleUnit::Set(cc) if !bytes_mode && class_ascii_membership_exact(cc) => {
            Some(ascii_member_ranges(|b| cc.contains(b as char)))
        }
        _ => None,
    }
}

/// Whether `unit` might match the ASCII byte `b`.
fn unit_admits_ascii(unit: &SingleUnit, b: u8) -> bool {
    match unit {
        SingleUnit::One(c) => *c == char::from(b),
        SingleUnit::Notone(c) => *c != char::from(b),
        SingleUnit::Set(cc) => !class_ascii_membership_exact(cc) || cc.contains(char::from(b)),
    }
}

/// Skip directly between candidate positions of a continuation in an unbounded
/// forward lazy single-character loop when the loop body admits all bytes up to
/// an ASCII exclusion (or all bytes) and the continuation requires a small ASCII
/// lead set.
fn forward_lazy_candidate_loop(
    rt: &TokenStream,
    unit: &SingleUnit,
    cands: &[u8],
    forward_literal: Option<&[u8]>,
    cont: &Ident,
) -> Option<TokenStream> {
    let rarest_literal_probe = forward_literal.and_then(|lit| {
        if lit.len() < 2 {
            return None;
        }
        let first_rank = crate::emit::plan::byte_rank(lit[0]);
        let (off, &rare) = lit
            .iter()
            .enumerate()
            .min_by_key(|&(i, &b)| (crate::emit::plan::byte_rank(b), i))?;
        (off > 0 && crate::emit::plan::byte_rank(rare) < first_rank).then_some((off, rare, lit))
    });
    match unit {
        SingleUnit::Notone(excl) if excl.is_ascii() => {
            let excl_byte = *excl as u8;
            let excl_lit = Literal::u8_unsuffixed(excl_byte);
            if cands == [excl_byte] {
                return Some(quote! {
                    let hit = #rt::find_byte_set(bytes, p, &[#excl_lit])?;
                    #cont(bytes, caps, hit)
                });
            }
            if let Some((off, rare, lit)) = rarest_literal_probe
                && rare != excl_byte
                && !lit[..off].contains(&excl_byte)
            {
                let rare_lit = Literal::u8_unsuffixed(rare);
                let off_lit = Literal::usize_unsuffixed(off);
                return Some(quote! {
                    let mut scan = p;
                    while let ::core::option::Option::Some(hit) =
                        #rt::find_byte_set(bytes, scan, &[#rare_lit, #excl_lit])
                    {
                        if bytes[hit] == #excl_lit {
                            return ::core::option::Option::None;
                        }
                        if hit >= p + #off_lit
                            && let ::core::option::Option::Some(e) =
                                #cont(bytes, caps, hit - #off_lit)
                        {
                            return ::core::option::Option::Some(e);
                        }
                        scan = hit + 1;
                    }
                    ::core::option::Option::None
                });
            }
            let excl_is_cand = cands.contains(&excl_byte);
            let mut needles = cands.to_vec();
            if !excl_is_cand {
                needles.push(excl_byte);
            }
            if needles.len() > 3 {
                return None;
            }
            let needle_lits: Vec<_> = needles
                .iter()
                .copied()
                .map(Literal::u8_unsuffixed)
                .collect();
            if excl_is_cand {
                Some(quote! {
                    while let ::core::option::Option::Some(hit) =
                        #rt::find_byte_set(bytes, p, &[#(#needle_lits),*])
                    {
                        if let ::core::option::Option::Some(e) = #cont(bytes, caps, hit) {
                            return ::core::option::Option::Some(e);
                        }
                        if bytes[hit] == #excl_lit {
                            return ::core::option::Option::None;
                        }
                        p = hit + 1;
                    }
                    ::core::option::Option::None
                })
            } else {
                Some(quote! {
                    while let ::core::option::Option::Some(hit) =
                        #rt::find_byte_set(bytes, p, &[#(#needle_lits),*])
                    {
                        if bytes[hit] == #excl_lit {
                            return ::core::option::Option::None;
                        }
                        if let ::core::option::Option::Some(e) = #cont(bytes, caps, hit) {
                            return ::core::option::Option::Some(e);
                        }
                        p = hit + 1;
                    }
                    ::core::option::Option::None
                })
            }
        }
        SingleUnit::Set(cc) if class_is_universal(cc) && cands.len() <= 3 => {
            if let Some((off, rare, _)) = rarest_literal_probe {
                let rare_lit = Literal::u8_unsuffixed(rare);
                let off_lit = Literal::usize_unsuffixed(off);
                return Some(quote! {
                    let mut scan = p.saturating_add(#off_lit);
                    while let ::core::option::Option::Some(hit) =
                        #rt::find_byte_set(bytes, scan, &[#rare_lit])
                    {
                        if let ::core::option::Option::Some(e) = #cont(bytes, caps, hit - #off_lit) {
                            return ::core::option::Option::Some(e);
                        }
                        scan = hit + 1;
                    }
                    ::core::option::Option::None
                });
            }
            let needle_lits: Vec<_> = cands.iter().copied().map(Literal::u8_unsuffixed).collect();
            Some(quote! {
                while let ::core::option::Option::Some(hit) =
                    #rt::find_byte_set(bytes, p, &[#(#needle_lits),*])
                {
                    if let ::core::option::Option::Some(e) = #cont(bytes, caps, hit) {
                        return ::core::option::Option::Some(e);
                    }
                    p = hit + 1;
                }
                ::core::option::Option::None
            })
        }
        _ => None,
    }
}

/// The fixed ASCII byte every match of `node` must begin with, if any.
fn leading_ascii_byte(node: &Node) -> Option<u8> {
    match node {
        Node::One(c) if c.is_ascii() => Some(*c as u8),
        Node::Multi(s) => s.as_bytes().first().copied().filter(u8::is_ascii),
        Node::Concatenate(children) => leading_ascii_byte(children.first()?),
        Node::Capture { child, .. } | Node::Atomic(child) => leading_ascii_byte(child),
        Node::SingleLoop {
            unit: SingleUnit::One(c),
            min,
            ..
        } if *min > 0 && c.is_ascii() => Some(*c as u8),
        Node::Loop { child, min, .. } if *min > 0 => leading_ascii_byte(child),
        _ => None,
    }
}

/// Whether `node` contains any loop (`Loop` or `SingleLoop`).
fn node_has_loop(node: &Node) -> bool {
    match node {
        Node::Loop { .. } | Node::SingleLoop { .. } => true,
        Node::Concatenate(v) | Node::Alternate(v) => v.iter().any(node_has_loop),
        Node::Capture { child, .. } | Node::Atomic(child) | Node::Lookaround { child, .. } => {
            node_has_loop(child)
        }
        Node::BackreferenceConditional { yes, no, .. } => node_has_loop(yes) || node_has_loop(no),
        Node::ExpressionConditional { cond, yes, no } => {
            node_has_loop(cond) || node_has_loop(yes) || node_has_loop(no)
        }
        _ => false,
    }
}
