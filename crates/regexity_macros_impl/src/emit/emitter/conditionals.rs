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
        let matched = quote! {
            match #rt::#helper(bytes, caps[#n], pos) {
                ::core::option::Option::Some(p) => #cont(bytes, caps, p),
                ::core::option::Option::None => ::core::option::Option::None,
            }
        };
        // A group that never participated has no text to compare against, and
        // the dialects disagree about what that means.
        let body = match self.unset_backref {
            UnsetBackref::Fail => matched,
            UnsetBackref::MatchEmpty => quote! {
                if caps[#n].is_none() {
                    #cont(bytes, caps, pos)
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
        let n = if let Some(saved) = self.open_conditional_captures.get(&index).copied() {
            saved.unwrap_or_else(|| {
                let slot = self.alloc_slot();
                self.open_conditional_captures.insert(index, Some(slot));
                slot
            })
        } else {
            self.capture_slot(index)
                .expect("parsed conditionals name an allocated capture slot")
        };
        let yes_fn = self.emit(yes, cont);
        let no_fn = self.emit(no, cont);
        self.push_fn(
            "bcond",
            quote! {
                if caps[#n].is_some() {
                    #yes_fn(bytes, caps, pos)
                } else {
                    #no_fn(bytes, caps, pos)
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
