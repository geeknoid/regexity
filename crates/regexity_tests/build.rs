//! Build script for the `regexity_tests` suite.
//!
//! For every `(pattern, options)` a case requests, this generates **two**
//! front-ends that share the codegen backend:
//!   1. a [`regexity::RegexBuilder`]-built matcher (the build-time API), and
//!   2. a `regexity::regex!(...)` macro invocation (expanded when the generated
//!      file is compiled into the crate).
//!
//! Each front-end gets an evaluator returning a `Snap` of the four observable
//! behaviours. The test (`src/lib.rs`) then asserts the two front-ends agree and,
//! where the `regex` crate can build the pattern, that both match the oracle.

// The case tables below are `include!`d into both this build script and
// `src/lib.rs`; the crate-level suppressions there do not reach this target, so
// the same shape-of-API lints are waived again here.
#![allow(
    missing_docs,
    clippy::must_use_candidate,
    clippy::return_self_not_must_use,
    clippy::use_self,
    clippy::struct_excessive_bools,
    clippy::if_then_some_else_none,
    clippy::ref_option,
    clippy::single_match_else,
    clippy::panic,
    clippy::too_many_lines,
    clippy::semicolon_outside_block,
    missing_debug_implementations,
    clippy::unwrap_used,
    reason = "shared case tables, not published API; `OUT_DIR` is guaranteed by cargo"
)]

use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use regexity::{RegexBuilder, RegexSetBuilder};

include!("model.rs");
include!("corpus.rs");
include!("att_cases.rs");
include!("specs.rs");
include!("mutation_core.rs");

/// Accumulates generated matchers + evaluators, de-duplicating identical
/// `(pattern, opts)` pairs so each distinct matcher is emitted once.
struct Emit {
    tokens: TokenStream,
    cache: HashMap<(String, Opts), Pair>,
    idx: usize,
    unbuildable: Vec<String>,
    /// When set (mutation mode), emit only the `RegexBuilder` front-end per
    /// pattern instead of both. Both front-ends share the same codegen backend
    /// (`RegexBuilder::build`), so a single one still exercises every codegen /
    /// runtime mutant, while halving the generated code that must recompile on
    /// each per-mutant rebuild. The `regexity_macros` shim (`apply_flag` /
    /// pattern parsing) that only the macro front-end reaches is covered
    /// independently by the always-run `regexity` integration tests
    /// (`tests/coverage_runtime.rs` exercises every flag through `regex!`).
    single_front_end: bool,
}

/// The evaluator function names for one `(pattern, opts)` pair (`None` when that
/// front-end can't express it: the builder when the pattern doesn't compile, the
/// macro when a custom line terminator is requested).
#[derive(Clone)]
struct Pair {
    builder: Option<String>,
    mac: Option<String>,
}

impl Emit {
    fn new(single_front_end: bool) -> Self {
        Self {
            tokens: TokenStream::new(),
            cache: HashMap::new(),
            idx: 0,
            unbuildable: Vec::new(),
            single_front_end,
        }
    }

    /// Emit (or reuse) the builder + macro matchers and evaluators for one pair.
    fn pair(&mut self, pattern: &str, opts: Opts) -> Pair {
        if let Some(p) = self.cache.get(&(pattern.to_string(), opts)) {
            return p.clone();
        }
        let i = self.idx;
        self.idx += 1;

        // --- Builder front-end (RegexBuilder at build time) ---
        let builder = match build_with(pattern, opts) {
            Ok(ts) => {
                let ty = format_ident!("Bld{i}");
                self.tokens.extend(ts);
                let fname = format!("beval_{i}");
                let fident = format_ident!("{fname}");
                self.tokens.extend(quote! {
                    pub fn #fident(s: &str) -> crate::Snap { crate::snap(&#ty, s) }
                });
                Some(fname)
            }
            Err(e) => {
                self.unbuildable
                    .push(format!("  `{pattern}` ({opts:?}): {e}"));
                None
            }
        };

        // --- Macro front-end (`regex!`, expanded at compile time) ---
        // Only attempt it when the builder succeeded (same backend, so it will
        // too) and the options are macro-expressible. Skipped entirely in
        // single-front-end (mutation) mode: the builder alone drives the shared
        // codegen backend, so it kills every codegen/runtime mutant on its own.
        let mac = if !self.single_front_end && builder.is_some() && opts.macro_expressible() {
            let ty = format_ident!("Mac{i}");
            // Unicode-off has no flag; express it with the inline `(?-u)` group.
            let macro_pat = if opts.unicode {
                pattern.to_string()
            } else {
                format!("(?-u){pattern}")
            };
            let flags = macro_flags(opts);
            let dialect = format_ident!("{}", opts.dialect);
            self.tokens.extend(quote! {
                ::regexity::regex!(#ty, #macro_pat #(, #flags)*, dialect = #dialect);
            });
            let fname = format!("meval_{i}");
            let fident = format_ident!("{fname}");
            self.tokens.extend(quote! {
                pub fn #fident(s: &str) -> crate::Snap { crate::snap(&#ty, s) }
            });
            Some(fname)
        } else {
            None
        };

        let pair = Pair { builder, mac };
        self.cache.insert((pattern.to_string(), opts), pair.clone());
        pair
    }

    /// A `crate::Evals { builder: .., mac: .. }` literal for one pair.
    fn evals_literal(&mut self, pattern: &str, opts: Opts) -> TokenStream {
        let p = self.pair(pattern, opts);
        let builder = opt_fn(&p.builder);
        let mac = opt_fn(&p.mac);
        quote! { crate::Evals { builder: #builder, mac: #mac } }
    }
}

impl Emit {
    /// Emit the byte-mode counterpart of one pattern, or `None` if it does not
    /// compile in byte mode.
    ///
    /// Unlike `pair`, a failure here is expected and quiet: byte mode rejects
    /// `\p{...}` and non-ASCII characters inside a class outright, and a good
    /// share of the parity corpus uses them. Those cases are simply not
    /// byte-expressible, which is not a defect in either engine.
    fn byte_pair(&mut self, pattern: &str, opts: Opts) -> Pair {
        let opts = opts.bytes();
        if let Some(p) = self.cache.get(&(format!("b:{pattern}"), opts)) {
            return p.clone();
        }
        let i = self.idx;
        self.idx += 1;

        let builder = match build_with(pattern, opts) {
            Ok(ts) => {
                let ty = format_ident!("Bld{i}");
                self.tokens.extend(ts);
                let fname = format!("bbeval_{i}");
                let fident = format_ident!("{fname}");
                self.tokens.extend(quote! {
                    pub fn #fident(s: &[u8]) -> crate::BSnap { crate::bsnap(&#ty, s) }
                });
                Some(fname)
            }
            Err(_) => None,
        };

        let mac = if !self.single_front_end && builder.is_some() && opts.macro_expressible() {
            let ty = format_ident!("Mac{i}");
            let flags = macro_flags(opts);
            let dialect = format_ident!("{}", opts.dialect);
            self.tokens.extend(quote! {
                ::regexity::regex!(#ty, #pattern #(, #flags)*, dialect = #dialect);
            });
            let fname = format!("bmeval_{i}");
            let fident = format_ident!("{fname}");
            self.tokens.extend(quote! {
                pub fn #fident(s: &[u8]) -> crate::BSnap { crate::bsnap(&#ty, s) }
            });
            Some(fname)
        } else {
            None
        };

        let pair = Pair { builder, mac };
        self.cache
            .insert((format!("b:{pattern}"), opts), pair.clone());
        pair
    }

    /// A `crate::BEvals { .. }` literal for one pattern in byte mode.
    fn byte_evals_literal(&mut self, pattern: &str, opts: Opts) -> TokenStream {
        let p = self.byte_pair(pattern, opts);
        let builder = opt_byte_fn(&p.builder);
        let mac = opt_byte_fn(&p.mac);
        quote! { crate::BEvals { builder: #builder, mac: #mac } }
    }
}

/// How many corpus patterns go into each generated `RegexSet`.
///
/// Small enough that a set stays cheap to compile, large enough that the
/// literal-set prefilter and the multi-pattern dispatch are actually reached
/// rather than degenerating to a single-pattern search.
const SET_CHUNK: usize = 8;

/// Emit one `RegexSet` per chunk of corpus patterns, plus an evaluator
/// returning the matching indices.
///
/// A set has its own prefilter and its own dispatch, neither of which any
/// single-pattern case reaches, and `regex::RegexSet` oracles it exactly.
fn emit_sets(tokens: &mut TokenStream) -> TokenStream {
    let mut entries = TokenStream::new();
    let patterns: Vec<&str> = DIFF_CASES
        .iter()
        // A set has one option set for all its members, so only cases that want
        // the corpus default can be pooled without changing their meaning.
        .filter(|c| c.opts == Opts::DEFAULT)
        .map(|c| c.pattern)
        .collect();

    for (i, chunk) in patterns.chunks(SET_CHUNK).enumerate() {
        let ty = format_ident!("Set{i}");
        let Ok(ts) = RegexSetBuilder::new(format!("Set{i}"), chunk.iter().copied()).build() else {
            continue;
        };
        tokens.extend(ts);

        let f = format_ident!("seval_{i}");
        tokens.extend(quote! {
            pub fn #f(s: &str) -> (bool, Vec<usize>) {
                use ::regexity::RegexSet as _;
                (#ty.is_match(s), #ty.matches(s).iter().collect())
            }
        });

        let mty = format_ident!("MacSet{i}");
        let mf = format_ident!("smeval_{i}");
        tokens.extend(quote! {
            ::regexity::regex_set!(#mty, [ #(#chunk),* ]);
            pub fn #mf(s: &str) -> (bool, Vec<usize>) {
                use ::regexity::RegexSet as _;
                (#mty.is_match(s), #mty.matches(s).iter().collect())
            }
        });

        entries.extend(quote! {
            crate::SetCase {
                patterns: &[ #(#chunk),* ],
                builder: #f,
                mac: #mf,
            },
        });
    }

    quote! { pub static SET_CASES: &[crate::SetCase] = &[ #entries ]; }
}

/// `Some(ident as fn(&[u8]) -> BSnap)` or `None`.
fn opt_byte_fn(name: &Option<String>) -> TokenStream {
    match name {
        Some(n) => {
            let id = format_ident!("{n}");
            quote! { Some(#id as fn(&[u8]) -> crate::BSnap) }
        }
        None => quote! { None },
    }
}

/// `Some(ident as fn(&str) -> Snap)` or `None`.
fn opt_fn(name: &Option<String>) -> TokenStream {
    match name {
        Some(n) => {
            let id = format_ident!("{n}");
            quote! { Some(#id as fn(&str) -> crate::Snap) }
        }
        None => quote! { None },
    }
}

/// Build a matcher's tokens for `(pattern, opts)` via `RegexBuilder`.
fn build_with(pattern: &str, opts: Opts) -> Result<TokenStream, regexity::CompileError> {
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    // The type name here is irrelevant; `Emit::pair` re-wraps under `Bld{i}`.
    // We need a unique name so two builds don't clash if reused.
    let type_name = format!("Bld{n}");
    let mut b = RegexBuilder::new(&type_name, pattern);
    b = b.unicode(opts.unicode);
    b = b.case_insensitive(opts.case_insensitive);
    b = b.multi_line(opts.multi_line);
    b = b.dot_matches_new_line(opts.dot_matches_new_line);
    b = b.ignore_whitespace(opts.ignore_whitespace);
    b = b.swap_greed(opts.swap_greed);
    b = b.crlf(opts.crlf);
    b = b.right_to_left(opts.right_to_left);
    b = {
        #[expect(
            deprecated,
            reason = "the flag is deprecated but still supported, so it must keep working and stay tested"
        )]
        b.ecma_script(opts.ecma_script)
    };
    b = b.octal(opts.octal);
    b = b.bytes(opts.bytes);
    b = b.dialect(
        regexity::Dialect::from_name(opts.dialect)
            .unwrap_or_else(|| panic!("unknown dialect `{}` in corpus options", opts.dialect)),
    );
    if let Some(lt) = opts.line_terminator {
        b = b.line_terminator(lt);
    }
    b.build()
}

/// The bare flag identifiers the `regex!` macro accepts for these options
/// (Unicode-off is handled by an inline `(?-u)`, not a flag).
fn macro_flags(opts: Opts) -> Vec<proc_macro2::Ident> {
    let mut out = Vec::new();
    let mut push = |on: bool, name: &str| {
        if on {
            out.push(format_ident!("{name}"));
        }
    };
    push(opts.case_insensitive, "case_insensitive");
    push(opts.multi_line, "multi_line");
    push(opts.dot_matches_new_line, "dot_matches_new_line");
    push(opts.ignore_whitespace, "ignore_whitespace");
    push(opts.swap_greed, "swap_greed");
    push(opts.crlf, "crlf");
    push(opts.right_to_left, "right_to_left");
    push(opts.ecma_script, "ecma_script");
    push(opts.octal, "octal");
    push(opts.bytes, "bytes");
    out
}

fn main() {
    // Mutation mode: when `REGEXITY_MUTANTS` is set (i.e. running under
    // `cargo mutants`), generate ONLY the tiny mutation core and skip the ~185K-line
    // differential corpus, so each per-mutant rebuild of this crate is fast. The
    // matching `mutation_core` cfg gates the corpus test modules out in `lib.rs`.
    println!("cargo:rerun-if-env-changed=REGEXITY_MUTANTS");
    println!("cargo::rustc-check-cfg=cfg(mutation_core)");
    let mutation = env::var_os("REGEXITY_MUTANTS").is_some();
    if mutation {
        println!("cargo::rustc-cfg=mutation_core");
    }

    let mut emit = Emit::new(mutation);
    let mut tables = TokenStream::new();

    if !mutation {
        // --- Parity corpus: oracle cases ---
        {
            let mut entries = TokenStream::new();
            for case in DIFF_CASES {
                let e = emit.evals_literal(case.pattern, case.opts);
                entries.extend(quote! { #e, });
            }
            tables.extend(quote! {
                pub static PARITY_EVALS: &[crate::Evals] = &[ #entries ];
            });
        }

        // --- The same corpus again, in byte mode ---
        //
        // `bytes` duplicates the entire matcher surface with its own emitters,
        // and until this existed it was checked only by hand-written tests
        // written by whoever wrote the emitters. Running the parity corpus
        // through it costs nothing but build time and gives every byte-mode
        // code path the same `regex`-crate oracle the `str` paths have.
        {
            let mut entries = TokenStream::new();
            for case in DIFF_CASES {
                let e = emit.byte_evals_literal(case.pattern, case.opts);
                entries.extend(quote! { #e, });
            }
            tables.extend(quote! {
                pub static BYTE_PARITY_EVALS: &[crate::BEvals] = &[ #entries ];
            });
        }

        // The parity corpus must be entirely regexity-buildable.
        assert!(
            emit.unbuildable.is_empty(),
            "the parity corpus must only contain regexity-buildable patterns; \
             these {} did not build:\n{}",
            emit.unbuildable.len(),
            emit.unbuildable.join("\n")
        );

        // --- RegexSet: the corpus pooled into sets ---
        {
            let table = emit_sets(&mut emit.tokens);
            tables.extend(table);
        }

        // --- AT&T POSIX cases: builder + macro per (pattern, mode) ---
        // Unsupported patterns (e.g. POSIX back-references) yield empty evaluators
        // and are skipped by the test.
        {
            let mut entries = TokenStream::new();
            let (mut supported, mut unsupported) = (0usize, 0usize);
            for (pattern, _input, _expected) in ATT_CASES {
                for ml in [false, true] {
                    let opts = if ml {
                        Opts::DEFAULT.ml()
                    } else {
                        Opts::DEFAULT
                    };
                    let before = emit.unbuildable.len();
                    let e = emit.evals_literal(pattern, opts);
                    if emit.unbuildable.len() == before {
                        supported += 1;
                    } else {
                        unsupported += 1;
                    }
                    entries.extend(quote! { #e, });
                }
            }
            emit.unbuildable.clear(); // AT&T may legitimately have unbuildable patterns
            tables.extend(quote! {
                pub static ATT_EVALS: &[crate::Evals] = &[ #entries ];
            });
            println!("cargo:warning=AT&T cases: {supported} supported, {unsupported} unsupported");
        }

        // --- Curated explicit-expectation specs ---
        {
            let mut entries = TokenStream::new();
            for s in SPECS {
                let e = emit.evals_literal(s.pattern, s.opts);
                entries.extend(quote! { #e, });
            }
            assert!(
                emit.unbuildable.is_empty(),
                "every spec pattern must build in regexity; these did not:\n{}",
                emit.unbuildable.join("\n")
            );
            tables.extend(quote! {
                pub static SPEC_EVALS: &[crate::Evals] = &[ #entries ];
            });
        }
    }

    // --- Mutation core: always generated (tiny). The sole corpus under mutation. ---
    {
        let mut entries = TokenStream::new();
        for s in MUTATION_CORE {
            let e = emit.evals_literal(s.pattern, s.opts);
            entries.extend(quote! { #e, });
        }
        assert!(
            emit.unbuildable.is_empty(),
            "every mutation-core pattern must build in regexity; these did not:\n{}",
            emit.unbuildable.join("\n")
        );
        tables.extend(quote! {
            pub static MUTATION_CORE_EVALS: &[crate::Evals] = &[ #entries ];
        });
    }

    // Stitch generated matchers/evaluators + the tables together and format.
    let mut all = emit.tokens;
    all.extend(tables);
    let file: syn::File = syn::parse2(all).expect("generated misc tokens should parse");
    let formatted = prettyplease::unparse(&file);
    let out_dir = env::var("OUT_DIR").unwrap();
    fs::write(Path::new(&out_dir).join("misc_generated.rs"), formatted).unwrap();

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=model.rs");
    println!("cargo:rerun-if-changed=corpus.rs");
    println!("cargo:rerun-if-changed=att_cases.rs");
    println!("cargo:rerun-if-changed=specs.rs");
    println!("cargo:rerun-if-changed=mutation_core.rs");
}
