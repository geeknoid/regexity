//! Reading one character, forwards or backwards, from either haystack kind.
//!
//! Byte mode reads a byte; `str` mode decodes a code point. Every other
//! emitter goes through here rather than indexing the haystack itself.

use proc_macro2::{Ident, TokenStream};
use quote::quote;

use crate::emit::*;

impl Emitter {
    /// Match a unit known to accept only ASCII, without decoding UTF-8.
    pub(in crate::emit) fn match_ascii_one(&self, test: &TokenStream, cont: &Ident) -> TokenStream {
        let none = self.ret_none();
        match self.dir {
            Dir::Forward => {
                let call = self.tail_call(cont, quote! { pos + 1 });
                quote! {
                    if pos >= bytes.len() {
                        return #none;
                    }
                    let ch = bytes[pos] as char;
                    if #test {
                        return #call;
                    }
                    #none
                }
            }
            Dir::Backward => {
                let call = self.tail_call(cont, quote! { start });
                quote! {
                    if pos == 0 {
                        return #none;
                    }
                    let start = pos - 1;
                    let ch = bytes[start] as char;
                    if #test {
                        return #call;
                    }
                    #none
                }
            }
        }
    }

    /// Bind `ch` and `clen` from the haystack at `at`: a decoded UTF-8 character
    /// normally, or a single byte widened to `char` in byte mode.
    pub(in crate::emit) fn read_char(&self, at: &TokenStream) -> TokenStream {
        let rt = &self.rt;
        if self.bytes {
            quote! { let (ch, clen) = (bytes[#at] as char, 1usize); }
        } else {
            quote! { let (ch, clen) = #rt::decode_char(bytes, #at); }
        }
    }

    /// Expression for the encoded length of the char starting at `at`: always one
    /// in byte mode, otherwise a decode with an inlined ASCII fast path.
    pub(in crate::emit) fn char_len_at(&self, at: &TokenStream) -> TokenStream {
        let rt = &self.rt;
        if self.bytes {
            quote! { 1usize }
        } else {
            quote! { if bytes[#at] < 0x80 { 1 } else { #rt::decode_char(bytes, #at).1 } }
        }
    }

    /// Expression for the start of the char ending at `at`, i.e. one step back.
    pub(in crate::emit) fn prev_start_of(
        &self,
        at: &TokenStream,
        ascii_fast_path: bool,
    ) -> TokenStream {
        let rt = &self.rt;
        if self.bytes {
            quote! { #at - 1 }
        } else if !ascii_fast_path {
            quote! { #rt::prev_char_boundary(bytes, #at) }
        } else {
            quote! {
                if #at == 0 {
                    0
                } else if bytes[#at - 1] < 0x80 {
                    #at - 1
                } else {
                    // At a str boundary, the tested non-ASCII byte is a continuation.
                    #rt::prev_char_boundary(bytes, #at - 1)
                }
            }
        }
    }

    /// Read one char forward/backward, test `ch`, and call `cont` at the advanced
    /// position. ASCII bytes skip full decoding.
    ///
    /// In byte mode there is nothing to decode: one byte is read and widened to
    /// `char`, so it lands in `U+0000..=U+00FF`. That keeps every class test
    /// below unchanged — an ASCII test means the same thing either way, a
    /// negated test such as `[^a]` correctly accepts a high byte, and a raw-byte
    /// escape like `\xff` is exactly `U+00FF`.
    pub(in crate::emit) fn match_one(&self, test: &TokenStream, cont: &Ident) -> TokenStream {
        let rt = &self.rt;
        if self.bytes {
            return self.match_ascii_one(test, cont);
        }
        let none = self.ret_none();
        match self.dir {
            Dir::Forward => {
                let call = self.tail_call(cont, quote! { pos + clen });
                quote! {
                    if pos >= bytes.len() {
                        return #none;
                    }
                    let (ch, clen) = #rt::decode_char(bytes, pos);
                    if #test {
                        return #call;
                    }
                    #none
                }
            }
            Dir::Backward => {
                let call = self.tail_call(cont, quote! { start });
                quote! {
                    if pos == 0 {
                        return #none;
                    }
                    let start = #rt::prev_char_boundary(bytes, pos);
                    let (ch, _clen) = #rt::decode_char(bytes, start);
                    if #test {
                        return #call;
                    }
                    #none
                }
            }
        }
    }
}
