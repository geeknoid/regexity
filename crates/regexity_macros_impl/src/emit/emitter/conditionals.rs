//! Emitters for back-references and the two conditional forms, the constructs
//! whose behaviour depends on what an earlier group captured.

use proc_macro2::Ident;
use quote::quote;

use crate::ast::Node;
use crate::dialect::UnsetBackref;
use crate::emit::*;
impl Emitter {
    pub(in crate::emit) fn emit_backreference(
        &mut self,
        index: u32,
        ignore_case: bool,
        cont: &Ident,
    ) -> Ident {
        let n = self
            .capture_slot(index)
            .expect("parsed backreferences name an allocated capture slot");
        let rt = &self.rt;
        let helper = match (self.dir, ignore_case) {
            (Dir::Forward, false) => quote! { backref_forward },
            (Dir::Forward, true) if self.bytes => quote! { backref_forward_ci_ascii },
            (Dir::Forward, true) => quote! { backref_forward_ci },
            (Dir::Backward, false) => quote! { backref_backward },
            (Dir::Backward, true) if self.bytes => quote! { backref_backward_ci_ascii },
            (Dir::Backward, true) => quote! { backref_backward_ci },
        };
        let call_p = self.tail_call(cont, quote! { p });
        let call_pos = self.tail_call(cont, quote! { pos });
        let none = self.ret_none();
        let matched = quote! {
            match #rt::#helper(bytes, caps[#n], pos) {
                ::core::option::Option::Some(p) => #call_p,
                ::core::option::Option::None => #none,
            }
        };
        // A group that never participated has no text to compare against, and
        // the dialects disagree about what that means.
        let body = match self.unset_backref {
            UnsetBackref::Fail => matched,
            UnsetBackref::MatchEmpty => quote! {
                if caps[#n].is_none() {
                    #call_pos
                } else {
                    #matched
                }
            },
        };
        self.push_fn("backref", body)
    }

    pub(in crate::emit) fn emit_backref_conditional(
        &mut self,
        index: u32,
        yes: &Node,
        no: &Node,
        cont: &Ident,
    ) -> Ident {
        let n = self
            .capture_slot(index)
            .expect("parsed conditionals name an allocated capture slot");
        let yes_fn = self.emit(yes, cont);
        let no_fn = self.emit(no, cont);
        let call_yes = self.tail_call(&yes_fn, quote! { pos });
        let call_no = self.tail_call(&no_fn, quote! { pos });
        self.push_fn(
            "bcond",
            quote! {
                if caps[#n].is_some() {
                    #call_yes
                } else {
                    #call_no
                }
            },
        )
    }

    pub(in crate::emit) fn emit_expr_conditional(
        &mut self,
        cond: &Node,
        yes: &Node,
        no: &Node,
        cont: &Ident,
    ) -> Ident {
        let accept = self.accept_ident();
        let cond_fn = self.emit(cond, &accept);
        let yes_fn = self.emit(yes, cont);
        let no_fn = self.emit(no, cont);
        // The condition runs against `accept`, so a group inside it that the
        // condition *succeeded* through never rolls itself back: its
        // continuation is `accept`, which cannot fail. If the construct as a
        // whole is then abandoned, that write has to be undone here.
        //
        // Only the failure of the whole construct needs the restore. A condition
        // that returns `None` has already rolled its own captures back: within
        // `cond` every capture's continuation runs to `accept`, so whatever made
        // `cond` fail was in some capture's continuation and fired
        // `emit_capture`'s own restore. Adding a second restore on that path
        // would be unobservable, and an unkillable guard is exactly the kind of
        // dead code that hides real defects.
        if self.trampoline {
            let slots = self.capture_slot_literals(cond);
            return self.push_fn(
                "econd",
                quote! {
                    const SLOTS: &[usize] = &[ #( #slots ),* ];
                    let save_base = save_slots(caps, &mut tr.saved_caps, SLOTS);
                    tr.stack.push(Frame::ExprCondAfter {
                        pos,
                        yes: #yes_fn,
                        no: #no_fn,
                        slots: SLOTS,
                        save_base,
                    });
                    Step::Call(#cond_fn, pos)
                },
            );
        }
        let (save, restore) = capture_save_restore(cond, self.capture_layout);
        self.push_fn(
            "econd",
            quote! {
                #( #save )*
                let r = if #cond_fn(bytes, caps, pos).is_some() {
                    #yes_fn(bytes, caps, pos)
                } else {
                    #no_fn(bytes, caps, pos)
                };
                if r.is_none() {
                    #( #restore )*
                }
                r
            },
        )
    }
}
