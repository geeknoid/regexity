//! Emitters for the nodes that consume input directly, plus the zero-width
//! assertions that consume none.

use proc_macro2::{Ident, Literal};
use quote::quote;

use crate::ast::{AnchorKind, BoundaryKind};
use crate::char_class::{CharClass, ClassItem};
use crate::emit::*;
impl Emitter {
    pub(in crate::emit) fn emit_one(&mut self, c: char, cont: &Ident) -> Ident {
        let lit = Literal::character(c);
        let test = quote! { ch == #lit };
        let body = if c.is_ascii() {
            self.match_ascii_one(&test, cont)
        } else {
            self.match_one(&test, cont)
        };
        self.push_fn("one", body)
    }

    pub(in crate::emit) fn emit_notone(&mut self, c: char, cont: &Ident) -> Ident {
        let lit = Literal::character(c);
        let body = self.match_one(&quote! { ch != #lit }, cont);
        self.push_fn("notone", body)
    }

    pub(in crate::emit) fn emit_set(&mut self, cc: &CharClass, cont: &Ident) -> Ident {
        if self.dir == Dir::Forward
            && !self.bytes
            && !cc.negated
            && cc.ops.is_empty()
            && (2..=8).contains(&cc.items.len())
            && cc
                .items
                .iter()
                .all(|item| matches!(item, ClassItem::Range(lo, hi) if lo == hi && !lo.is_ascii()))
        {
            let alternatives = cc.items.iter().map(|item| {
                let ClassItem::Range(character, _) = item else {
                    unreachable!("guarded above")
                };
                let mut encoded = [0; 4];
                let bytes = Literal::byte_string(character.encode_utf8(&mut encoded).as_bytes());
                let width = Literal::usize_unsuffixed(character.len_utf8());
                let call = self.tail_call(cont, quote! { pos + #width });
                quote! {
                    if bytes[pos..].starts_with(#bytes) {
                        return #call;
                    }
                }
            });
            let none = self.ret_none();
            return self.push_fn(
                "set",
                quote! {
                    if pos >= bytes.len() {
                        return #none;
                    }
                    #( #alternatives )*
                    #none
                },
            );
        }
        let test = self.class_test(cc, &quote!(ch));
        let body = if !cc.negated && ascii_bitmap(cc).is_some() {
            self.match_ascii_one(&test, cont)
        } else {
            self.match_one(&test, cont)
        };
        self.push_fn("set", body)
    }

    pub(in crate::emit) fn emit_multi(&mut self, s: &str, cont: &Ident) -> Ident {
        // A literal run compiles to a single byte-slice prefix/suffix comparison
        // against the bytes the literal stands for in this mode.
        let encoded = literal_needle(self.bytes, s);
        let raw = Literal::byte_string(&encoded);
        let n = Literal::usize_unsuffixed(encoded.len());
        let none = self.ret_none();
        let body = match self.dir {
            Dir::Forward => {
                let call = self.tail_call(cont, quote! { pos + #n });
                quote! {
                    if pos + #n <= bytes.len() && &bytes[pos..pos + #n] == #raw {
                        #call
                    } else {
                        #none
                    }
                }
            }
            Dir::Backward => {
                let call = self.tail_call(cont, quote! { pos - #n });
                quote! {
                    if pos >= #n && &bytes[pos - #n..pos] == #raw {
                        #call
                    } else {
                        #none
                    }
                }
            }
        };
        self.push_fn("multi", body)
    }

    pub(in crate::emit) fn emit_anchor(&mut self, a: AnchorKind, cont: &Ident) -> Ident {
        let rt = &self.rt;
        let term = Literal::u8_unsuffixed(self.line_terminator);
        let test = match a {
            AnchorKind::Beginning => quote! { pos == 0 },
            AnchorKind::Start => {
                let slot = if let Some(slot) = self.invocation_start {
                    slot
                } else {
                    let slot = self.alloc_slot();
                    self.invocation_start = Some(slot);
                    slot
                };
                quote! { caps[#slot] == ::core::option::Option::Some((pos, pos)) }
            }
            AnchorKind::Bol => quote! { #rt::is_bol(bytes, pos, #term) },
            AnchorKind::BolCrlf => quote! { #rt::is_bol_crlf(bytes, pos) },
            AnchorKind::End => quote! { pos == bytes.len() },
            AnchorKind::EndZ => quote! { #rt::is_end_z(bytes, pos, #term) },
            AnchorKind::Eol => quote! { #rt::is_eol(bytes, pos, #term) },
            AnchorKind::EolCrlf => quote! { #rt::is_eol_crlf(bytes, pos) },
            AnchorKind::BolAny {
                set,
                pair_crlf,
                at_end,
            } => {
                let set = char_slice(set);
                // The pairing rule goes to a helper because it is four
                // comparisons; the end-of-input rule stays inline because it is
                // one, and it is already loaded in every generated matcher.
                let base = if pair_crlf {
                    quote! { #rt::is_bol_any_paired(bytes, pos, #set) }
                } else {
                    quote! { #rt::is_bol_any(bytes, pos, #set) }
                };
                if at_end {
                    base
                } else {
                    quote! { pos < bytes.len() && #base }
                }
            }
            AnchorKind::EolAny { set, pair_crlf } => {
                let set = char_slice(set);
                if pair_crlf {
                    quote! { #rt::is_eol_any_paired(bytes, pos, #set) }
                } else {
                    quote! { #rt::is_eol_any(bytes, pos, #set) }
                }
            }
            AnchorKind::EndZAny(set) => {
                let set = char_slice(set);
                quote! { #rt::is_end_z_any(bytes, pos, #set) }
            }
        };
        let call = self.tail_call(cont, quote! { pos });
        let none = self.ret_none();
        self.push_fn(
            "anchor",
            quote! {
                if #test {
                    #call
                } else {
                    #none
                }
            },
        )
    }

    pub(in crate::emit) fn emit_boundary(&mut self, b: BoundaryKind, cont: &Ident) -> Ident {
        let rt = &self.rt;
        let unicode_expr = quote! { #rt::is_boundary(bytes, pos) };
        let ascii_expr = quote! { #rt::is_boundary_ascii(bytes, pos) };
        let test = match b {
            BoundaryKind::Boundary => unicode_expr,
            BoundaryKind::NonBoundary => quote! { !(#unicode_expr) },
            BoundaryKind::EcmaBoundary => ascii_expr,
            BoundaryKind::NonEcmaBoundary => quote! { !(#ascii_expr) },
            BoundaryKind::PythonBoundary => quote! { #rt::is_boundary_python(bytes, pos) },
            BoundaryKind::NonPythonBoundary => {
                quote! { !bytes.is_empty() && !#rt::is_boundary_python(bytes, pos) }
            }
            BoundaryKind::NonPythonAsciiBoundary => {
                quote! { !bytes.is_empty() && !(#ascii_expr) }
            }
            BoundaryKind::DotNetBoundary => quote! { #rt::is_boundary_dotnet(bytes, pos) },
            BoundaryKind::NonDotNetBoundary => {
                quote! { !#rt::is_boundary_dotnet(bytes, pos) }
            }
            BoundaryKind::JavaBoundary => quote! { #rt::is_boundary_java(bytes, pos) },
            BoundaryKind::NonJavaBoundary => {
                quote! { !#rt::is_boundary_java(bytes, pos) }
            }
            BoundaryKind::WordStart => quote! { #rt::is_word_start(bytes, pos) },
            BoundaryKind::WordEnd => quote! { #rt::is_word_end(bytes, pos) },
            BoundaryKind::AsciiWordStart => quote! { #rt::is_word_start_ascii(bytes, pos) },
            BoundaryKind::AsciiWordEnd => quote! { #rt::is_word_end_ascii(bytes, pos) },
        };
        let call = self.tail_call(cont, quote! { pos });
        let none = self.ret_none();
        self.push_fn(
            "boundary",
            quote! {
                if #test {
                    #call
                } else {
                    #none
                }
            },
        )
    }
}
