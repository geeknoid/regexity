//! Native state expansion and transitions for a bounded lazy DFA.
//!
//! The runtime caches transition results as data. Uncached states execute
//! generated Rust branches, not a decoder for pattern instructions.

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::generated_attr::{default_derives, default_doc, describe_pattern, generated_code_attr};
use super::regex::{
    EmitContext, RegexImplShape, capture_names_array, emit_push_type, emit_regex_impl,
};
use crate::dfa::lazy::ByteClasses;
use crate::dfa::pike::{PikeInst, PikeProgram};
use crate::dfa::{LazyProgram, Look};

pub(super) fn emit_lazydfa(program: &LazyProgram, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;
    let forward = emit_lazy_native_program(&program.forward.program, &program.forward.classes, rt);
    let reverse = emit_lazy_native_program(&program.reverse.program, &program.reverse.classes, rt);
    let terminator = Literal::u8_unsuffixed(opts.line_terminator);
    let quit_non_ascii = program.quit_non_ascii;
    let regex_impl = emit_regex_impl(
        &type_ident,
        rt,
        &module,
        RegexImplShape::Forward,
        opts.bytes,
        false,
    );
    let push_type = emit_push_type(&type_ident, vis, rt, opts.bytes, opts.push);
    let pattern_lit = &opts.pattern;
    let capture_names = capture_names_array(opts.capture_count, &opts.capture_names);
    let gen_attr = generated_code_attr();
    let derives = default_derives(attrs);
    let doc = default_doc(attrs, &describe_pattern(&opts.pattern));
    quote! {
        #doc
        #attrs
        #derives
        #vis struct #type_ident;

        #gen_attr
        mod #module {
            pub const NCAPS: usize = 1;
            pub const NGROUPS: usize = 1;
            pub const MIN_LEN: usize = 0;
            pub const STATIC_NGROUPS: ::core::option::Option<usize> =
                ::core::option::Option::Some(1);
            pub const PATTERN: &str = #pattern_lit;
            pub type Caps = [::core::option::Option<(usize, usize)>; NCAPS];
            pub static CAPTURE_NAMES: &[::core::option::Option<&str>] = #capture_names;

            mod forward { #forward }
            mod reverse { #reverse }

            pub fn run_from(
                bytes: &[u8], from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #rt::helpers::native_lazy_find_span(
                    &forward::dir(), &reverse::dir(), bytes, from,
                    #terminator, #quit_non_ascii,
                ).map(|(start, end)| (start, end, [::core::option::Option::None; NCAPS]))
            }
        }

        #regex_impl
        #push_type
    }
}

pub(super) fn emit_lazy_native_program(
    program: &PikeProgram,
    classes: &ByteClasses,
    rt: &TokenStream,
) -> TokenStream {
    let state_count = Literal::usize_unsuffixed(program.insts.len());
    let start = Literal::u32_unsuffixed(program.start);
    let class_count = Literal::usize_unsuffixed(classes.count);
    let classes = Literal::byte_string(&classes.table);
    let expand_arms = program.insts.iter().enumerate().map(|(state, inst)| {
        let state = Literal::u32_unsuffixed(state as u32);
        let body = match inst {
            PikeInst::Byte { .. } => quote! {
                closure.closed.push(state);
                false
            },
            PikeInst::Split { off, len, .. } => {
                let targets = program.splits[*off as usize..(*off + *len) as usize]
                    .iter()
                    .rev();
                quote! {
                    #(closure.stack.push(#targets);)*
                    false
                }
            }
            PikeInst::Save { next, .. } => quote! {
                closure.stack.push(#next);
                false
            },
            PikeInst::Look { look, next } => {
                let condition = match look {
                    Look::Start => quote! { closure.previous.edge },
                    Look::End => quote! { closure.next.edge },
                    Look::StartLine(_) => {
                        quote! { closure.previous.edge || closure.previous.terminator }
                    }
                    Look::EndLine(_) => quote! { closure.next.edge || closure.next.terminator },
                    Look::WordBoundary
                    | Look::UnicodeWordBoundary
                    | Look::PythonWordBoundary
                    | Look::DotNetWordBoundary
                    | Look::JavaWordBoundary => {
                        quote! { closure.previous.word != closure.next.word }
                    }
                    Look::NotWordBoundary
                    | Look::NotUnicodeWordBoundary
                    | Look::NotDotNetWordBoundary
                    | Look::NotJavaWordBoundary => {
                        quote! { closure.previous.word == closure.next.word }
                    }
                    Look::NotPythonWordBoundary | Look::NotPythonAsciiWordBoundary => {
                        quote! {
                            !(closure.previous.edge && closure.next.edge)
                                && closure.previous.word == closure.next.word
                        }
                    }
                    Look::WordStart | Look::UnicodeWordStart => {
                        quote! { !closure.previous.word && closure.next.word }
                    }
                    Look::WordEnd | Look::UnicodeWordEnd => {
                        quote! { closure.previous.word && !closure.next.word }
                    }
                    _ => unreachable!("lazy DFA compilation admitted a positional assertion"),
                };
                quote! {
                    if #condition { closure.stack.push(#next); }
                    false
                }
            }
            PikeInst::Match => quote! { true },
        };
        quote! { #state => { #body } }
    });
    let advance_arms = program
        .insts
        .iter()
        .enumerate()
        .filter_map(|(state, inst)| {
            let PikeInst::Byte { lo, hi, next } = inst else {
                return None;
            };
            let state = Literal::u32_unsuffixed(state as u32);
            let lo = Literal::u8_unsuffixed(*lo);
            let hi = Literal::u8_unsuffixed(*hi);
            Some(quote! {
                #state => (#lo <= byte && byte <= #hi).then_some(#next)
            })
        });
    quote! {
        static CLASSES: [u8; 256] = *#classes;

        #[derive(Clone, Copy, Debug)]
        pub struct Program;

        impl #rt::helpers::NativeLazyProgram for Program {
            #[inline]
            fn state_count(&self) -> usize { #state_count }
            #[inline]
            fn start(&self) -> u32 { #start }
            #[inline]
            fn classes(&self) -> &[u8; 256] { &CLASSES }
            #[inline]
            fn class_count(&self) -> usize { #class_count }
            #[inline]
            fn expand(
                &self, state: u32, closure: &mut #rt::helpers::NativeLazyClosure<'_>,
            ) -> bool {
                match state {
                    #(#expand_arms,)*
                    _ => ::core::unreachable!("native lazy program has no such state"),
                }
            }
            #[inline]
            fn advance(&self, state: u32, byte: u8) -> ::core::option::Option<u32> {
                match state {
                    #(#advance_arms,)*
                    _ => ::core::unreachable!("native lazy closure contains a non-byte state"),
                }
            }
        }

        #[inline]
        pub fn dir() -> Program { Program }
    }
}
