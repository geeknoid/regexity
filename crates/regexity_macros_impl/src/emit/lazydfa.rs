//! Emitting a bounded lazy DFA matcher (F2).
//!
//! The two flattened forward/reverse programs are built in
//! [`crate::dfa::lazy`]; this turns them into the module a generated matcher
//! expects, with the same `run_from` signature every other tier produces, so
//! `impl_regex!` does not need to know which engine it is wrapping.
//!
//! # Selection
//!
//! Exactly the situation `emit::nfa`'s module docs describe, for the
//! identical reason: this tier's correctness rests on hand-tracing its
//! runtime driver (`regexity::helpers::lazydfa`) against the same closure and
//! truncation rules `dfa::determinize` and `dfa::pike` already rely on, not
//! on a differential-oracle run the environment this was built in cannot
//! perform. [`super::EmitContext::forced_backend`] is, for now, the only way
//! this module is reached.
//!
//! # Data shape
//!
//! Like [`super::emit_dfa`], the byte-class tables are data and cross the
//! proc-macro bridge as byte-string literals rather than integer literals;
//! like [`super::emit_nfa`], the flattened program arrays do too. Both halves
//! of one program share that packing here, once per direction.

use proc_macro2::{Ident, Literal, Span, TokenStream};
use quote::quote;

use super::generated_attr::{default_derives, default_doc, describe_pattern, generated_code_attr};
use super::regex::{
    EmitContext, RegexImplShape, capture_names_array, emit_push_type, emit_regex_impl,
};
use crate::dfa::LazyProgram;
use crate::dfa::PikeProgram;
use crate::dfa::lazy::{ByteClasses, LazyDirProgram};

/// Emit a matcher whose search is a bounded lazy DFA walk over `program`.
///
/// Capture-erased only, for the identical reason [`super::emit_dfa`] and
/// [`super::emit_nfa`] both are: neither the forward nor the reverse program
/// carries a capture slot, only the whole-match span. A captured pattern
/// still reaches this tier for its `find` and `count`; group recovery runs
/// the ordinary matcher once inside the recovered span.
pub(super) fn emit_lazydfa(program: &LazyProgram, opts: &EmitContext) -> TokenStream {
    let type_ident = Ident::new(&opts.type_name, Span::call_site());
    let module = Ident::new(
        &format!("__regexity_{}", opts.type_name.to_lowercase()),
        Span::call_site(),
    );
    let vis = &opts.visibility;
    let attrs = &opts.attributes;
    let rt = &opts.runtime_path;

    let tables = emit_lazy_tables(program, rt, opts.line_terminator);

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

            #tables

            pub fn run_from(
                bytes: &[u8],
                from: usize,
            ) -> ::core::option::Option<(usize, usize, Caps)> {
                #rt::lazydfa_find_span(&tables(), bytes, from)
                    .map(|(s, e)| (s, e, [::core::option::Option::None; NCAPS]))
            }

        }

        #regex_impl
        #push_type
    }
}

/// One direction's packed program arrays plus its byte-class table.
struct DirTokens {
    tags_bytes: Literal,
    tags_len: Literal,
    arg_a_bytes: Literal,
    arg_b_bytes: Literal,
    arg_c_bytes: Literal,
    args_len: Literal,
    splits_bytes: Literal,
    splits_len: Literal,
    start: Literal,
    classes_bytes: Literal,
    class_count: Literal,
}

fn pack_u32s(values: &[u32]) -> Literal {
    let mut bytes = Vec::with_capacity(values.len() * 4);
    for v in values {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    Literal::byte_string(&bytes)
}

fn dir_tokens(dir: &LazyDirProgram) -> DirTokens {
    program_tokens(&dir.program, &dir.classes)
}

fn program_tokens(program: &PikeProgram, classes: &ByteClasses) -> DirTokens {
    let (tags, arg_a, arg_b, arg_c) = program.flat_arrays();
    DirTokens {
        tags_bytes: Literal::byte_string(&tags),
        tags_len: Literal::usize_unsuffixed(tags.len()),
        arg_a_bytes: pack_u32s(&arg_a),
        arg_b_bytes: pack_u32s(&arg_b),
        arg_c_bytes: pack_u32s(&arg_c),
        args_len: Literal::usize_unsuffixed(arg_a.len()),
        splits_bytes: pack_u32s(&program.splits),
        splits_len: Literal::usize_unsuffixed(program.splits.len()),
        start: Literal::u32_suffixed(program.start),
        classes_bytes: Literal::byte_string(&classes.table),
        class_count: Literal::u32_suffixed(u32::try_from(classes.count).unwrap_or(u32::MAX)),
    }
}

/// One direction's packed arrays plus a `dir()` accessor over them, for a
/// caller that needs a single direction rather than the matched pair
/// [`emit_lazy_tables`] emits.
///
/// [`super::reverse`] is that caller: a wholly end-constrained pattern needs
/// only the *backward* half of the lazy tier, and building both halves to use
/// one of them would double the emitted table for nothing. Emitting the
/// statics unprefixed is deliberate -- the caller wraps this in a module of
/// its own -- which is also what keeps them from colliding with a sibling
/// engine's tables in the same matcher.
pub(super) fn emit_lazy_dir_tables(
    program: &PikeProgram,
    classes: &ByteClasses,
    rt: &TokenStream,
) -> TokenStream {
    let DirTokens {
        tags_bytes,
        tags_len,
        arg_a_bytes,
        arg_b_bytes,
        arg_c_bytes,
        args_len,
        splits_bytes,
        splits_len,
        start,
        classes_bytes,
        class_count,
    } = program_tokens(program, classes);
    quote! {
        static TAGS: [u8; #tags_len] = *#tags_bytes;
        #[allow(long_running_const_eval)]
        static ARG_A: [u32; #args_len] = #rt::lazydfa_decode_u32s(#arg_a_bytes);
        #[allow(long_running_const_eval)]
        static ARG_B: [u32; #args_len] = #rt::lazydfa_decode_u32s(#arg_b_bytes);
        #[allow(long_running_const_eval)]
        static ARG_C: [u32; #args_len] = #rt::lazydfa_decode_u32s(#arg_c_bytes);
        #[allow(long_running_const_eval)]
        static SPLITS: [u32; #splits_len] = #rt::lazydfa_decode_u32s(#splits_bytes);
        const START: u32 = #start;
        static CLASSES: [u8; 256] = #rt::lazydfa_decode_classes(#classes_bytes);

        #[inline]
        pub fn dir() -> #rt::LazyDirTables<'static> {
            #rt::LazyDirTables {
                tags: &TAGS,
                arg_a: &ARG_A,
                arg_b: &ARG_B,
                arg_c: &ARG_C,
                splits: &SPLITS,
                start: START,
                classes: &CLASSES,
                class_count: #class_count,
            }
        }
    }
}

/// Both directions' packed arrays, as one static accessor function.
///
/// Packed as byte strings and decoded by a `const fn`, exactly as
/// [`super::emit_dfa_table_defs`] and [`super::emit_nfa`]'s own table
/// emission do, and for the same reason: the tables are data, and data in a
/// proc macro's output is *tokens*.
fn emit_lazy_tables(program: &LazyProgram, rt: &TokenStream, terminator: u8) -> TokenStream {
    let f = dir_tokens(&program.forward);
    let r = dir_tokens(&program.reverse);
    let terminator = Literal::u8_suffixed(terminator);
    let quit_non_ascii = program.quit_non_ascii;

    let DirTokens {
        tags_bytes: f_tags_bytes,
        tags_len: f_tags_len,
        arg_a_bytes: f_arg_a_bytes,
        arg_b_bytes: f_arg_b_bytes,
        arg_c_bytes: f_arg_c_bytes,
        args_len: f_args_len,
        splits_bytes: f_splits_bytes,
        splits_len: f_splits_len,
        start: f_start,
        classes_bytes: f_classes_bytes,
        class_count: f_class_count,
    } = f;
    let DirTokens {
        tags_bytes: r_tags_bytes,
        tags_len: r_tags_len,
        arg_a_bytes: r_arg_a_bytes,
        arg_b_bytes: r_arg_b_bytes,
        arg_c_bytes: r_arg_c_bytes,
        args_len: r_args_len,
        splits_bytes: r_splits_bytes,
        splits_len: r_splits_len,
        start: r_start,
        classes_bytes: r_classes_bytes,
        class_count: r_class_count,
    } = r;

    quote! {
        static F_TAGS: [u8; #f_tags_len] = *#f_tags_bytes;
        #[allow(long_running_const_eval)]
        static F_ARG_A: [u32; #f_args_len] = #rt::lazydfa_decode_u32s(#f_arg_a_bytes);
        #[allow(long_running_const_eval)]
        static F_ARG_B: [u32; #f_args_len] = #rt::lazydfa_decode_u32s(#f_arg_b_bytes);
        #[allow(long_running_const_eval)]
        static F_ARG_C: [u32; #f_args_len] = #rt::lazydfa_decode_u32s(#f_arg_c_bytes);
        #[allow(long_running_const_eval)]
        static F_SPLITS: [u32; #f_splits_len] = #rt::lazydfa_decode_u32s(#f_splits_bytes);
        const F_START: u32 = #f_start;
        static F_CLASSES: [u8; 256] = #rt::lazydfa_decode_classes(#f_classes_bytes);

        static R_TAGS: [u8; #r_tags_len] = *#r_tags_bytes;
        #[allow(long_running_const_eval)]
        static R_ARG_A: [u32; #r_args_len] = #rt::lazydfa_decode_u32s(#r_arg_a_bytes);
        #[allow(long_running_const_eval)]
        static R_ARG_B: [u32; #r_args_len] = #rt::lazydfa_decode_u32s(#r_arg_b_bytes);
        #[allow(long_running_const_eval)]
        static R_ARG_C: [u32; #r_args_len] = #rt::lazydfa_decode_u32s(#r_arg_c_bytes);
        #[allow(long_running_const_eval)]
        static R_SPLITS: [u32; #r_splits_len] = #rt::lazydfa_decode_u32s(#r_splits_bytes);
        const R_START: u32 = #r_start;
        static R_CLASSES: [u8; 256] = #rt::lazydfa_decode_classes(#r_classes_bytes);

        const TERMINATOR: u8 = #terminator;
        const QUIT_NON_ASCII: bool = #quit_non_ascii;

        #[inline]
        fn tables() -> #rt::LazyTables<'static> {
            #rt::LazyTables {
                forward: #rt::LazyDirTables {
                    tags: &F_TAGS,
                    arg_a: &F_ARG_A,
                    arg_b: &F_ARG_B,
                    arg_c: &F_ARG_C,
                    splits: &F_SPLITS,
                    start: F_START,
                    classes: &F_CLASSES,
                    class_count: #f_class_count,
                },
                reverse: #rt::LazyDirTables {
                    tags: &R_TAGS,
                    arg_a: &R_ARG_A,
                    arg_b: &R_ARG_B,
                    arg_c: &R_ARG_C,
                    splits: &R_SPLITS,
                    start: R_START,
                    classes: &R_CLASSES,
                    class_count: #r_class_count,
                },
                terminator: TERMINATOR,
                quit_non_ascii: QUIT_NON_ASCII,
            }
        }
    }
}
