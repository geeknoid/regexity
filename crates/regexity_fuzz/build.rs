//! Generates a bounded pool of random patterns, compiles each one with
//! `regexity::RegexBuilder`, and emits a table of `(pattern, opts, evaluator)`.
//!
//! Pattern compilation *must* happen here: `regexity` turns a pattern into
//! straight-line Rust at build time, so a fuzzer cannot synthesise a new pattern
//! at runtime. The runtime fuzzer therefore explores haystacks (and which pooled
//! pattern to use) rather than pattern text — see `src/lib.rs`.
//!
//! Pool size is deliberately small by default so `cargo test --workspace` stays
//! fast; raise `REGEXITY_FUZZ_PATTERNS` for a deep run.

// `gen.rs` is `include!`d here and into `tests/pool.rs`; neither target picks up
// the crate-level suppressions in `src/lib.rs`.
#![allow(
    missing_docs,
    clippy::must_use_candidate,
    clippy::doc_markdown,
    clippy::cast_possible_truncation,
    clippy::match_same_arms,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::panic,
    clippy::semicolon_outside_block,
    missing_debug_implementations,
    reason = "shared pattern generator, not published API"
)]

use std::collections::HashSet;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::panic;
use std::path::Path;
use std::thread;

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use regexity::{Dialect, RegexBuilder};

include!("gen.rs");

/// Patterns per flavor when `REGEXITY_FUZZ_PATTERNS` is unset. Each pattern
/// becomes a separate generated matcher, so this trades build time for coverage.
const DEFAULT_PATTERNS: usize = 120;

/// Render one pool's tokens as formatted Rust source.
///
/// Each pool formats its own contribution rather than handing tokens back,
/// because `proc_macro2::TokenStream` is not `Send`: source text is what can
/// cross a thread boundary, and formatting in the worker parallelises
/// `prettyplease` along with the compilation.
fn format_pool(tokens: TokenStream) -> String {
    let file: syn::File = syn::parse2(tokens).expect("generated tokens should parse");
    prettyplease::unparse(&file)
}

/// What distinguishes one dialect pool from another.
#[derive(Clone, Copy)]
struct PoolSpec {
    /// Prefix for this pool's generated identifiers. Uniqueness across pools is
    /// what replaced the shared running counter that used to serialise them.
    tag: &'static str,
    flavor: Flavor,
    dialect: Dialect,
    /// Which RNG stream of `flavor` to draw from.
    stream: u64,
    /// Name of the `..._CASES` static this pool emits.
    table: &'static str,
    /// Doc comment for that static.
    doc: &'static str,
}

/// Build one dialect pool: `n` generated patterns plus this flavor's fixed
/// ones, each compiled twice (reduced and unreduced).
///
/// `tag` distinguishes this pool's generated identifiers from every other
/// pool's. The pools used to share one running counter, which is what forced
/// them to run in sequence; a per-pool tag is what lets them run at once.
fn flavor_pool(seed0: u64, n: usize, spec: PoolSpec) -> (String, usize) {
    let PoolSpec {
        tag,
        flavor,
        dialect,
        stream,
        table,
        doc,
    } = spec;
    // The type names are tagged in upper case and the function names in lower,
    // so both stay conventional for their namespace.
    let ltag = tag.to_lowercase();
    let mut tokens = TokenStream::new();
    let mut entries = TokenStream::new();
    let mut emitted = 0usize;
    {
        let mut seen: HashSet<String> = HashSet::new();
        let mut attempted = 0usize;
        let mut accepted = 0usize;

        // One stream per pool, drawn from in sequence — see `pool_stream_nth`.
        let mut rng = pool_stream_nth(seed0, flavor, stream);

        // Fixed patterns come first and draw nothing from `rng`, so every
        // generated pool stays byte-identical to what this seed produced before.
        let fixed = fixed_patterns(flavor);

        for i in 0..fixed.len() + n {
            let (pattern, mut opts) = if i < fixed.len() {
                (fixed[i].to_string(), FOpts::fixed())
            } else {
                let p = gen_pattern(&mut rng, flavor);
                let o = FOpts::sample(&mut rng);
                (p, o)
            };

            // `fancy-regex` does not apply `swap_greed` to quantifiers inside
            // possessive or atomic constructs: it reports `(1, 2)` for
            // `(?U)(?>a??0??)*+b` on `"ab"`, where PCRE2 and regexity both give
            // `(0, 2)`. Without `U` the same pattern is `(1, 2)` everywhere, so
            // the disagreement is specifically `U` + possessive/atomic. Since
            // this pool exists to exercise exactly those constructs, drop the
            // flag here rather than the constructs; the `regex`-oracled pool
            // still covers `swap_greed`. See "Oracle limitations" in this
            // crate's README.
            if flavor.has_atomic() {
                opts.swap_greed = false;
            }

            // None of JavaScript, Python or .NET has a `swap_greed` equivalent,
            // and each has one fixed answer for Unicode mode: a non-`u` `RegExp`
            // is ASCII for `\w`/`\b`, while Python 3 `re` on `str` and .NET are
            // both Unicode.
            // Sampling those axes would only generate cases the oracle cannot
            // express.
            match dialect {
                Dialect::JavaScript => {
                    opts.swap_greed = false;
                    opts.unicode = false;
                }
                Dialect::Python | Dialect::DotNet => {
                    opts.swap_greed = false;
                    opts.unicode = true;
                }
                // `java.util.regex` has no `swap_greed` either, and its `\w`,
                // `\d`, `\s` and `\b` are ASCII unless `UNICODE_CHARACTER_CLASS`
                // is set, which the driver does not set -- so the ASCII answer
                // is the one the oracle can express.
                Dialect::Java => {
                    opts.swap_greed = false;
                    opts.unicode = false;
                }
                _ => {}
            }

            if pattern.is_empty() || pattern.len() > MAX_PATTERN_LEN {
                continue;
            }
            if !seen.insert(format!("{pattern}|{opts:?}")) {
                continue;
            }

            let ty = format_ident!("{tag}{emitted}");
            attempted += 1;
            let compile = |name: &str, reduce: bool, heuristics: bool| {
                RegexBuilder::new(name.to_string(), &pattern)
                    .dialect(dialect)
                    .unicode(opts.unicode)
                    .case_insensitive(opts.case_insensitive)
                    .multi_line(opts.multi_line)
                    .dot_matches_new_line(opts.dot_matches_new_line)
                    .swap_greed(opts.swap_greed)
                    .reduce(reduce)
                    .heuristics(heuristics)
                    .build()
            };
            let built = compile(&format!("{tag}{emitted}"), true, true);

            // A pattern regexity rejects is not a correctness signal on its own
            // (e.g. bounded general loops above its cap), so skip it quietly.
            let Ok(ts) = built else { continue };

            // The same pattern again with the AST reduction pass disabled. The
            // two matchers must agree on every haystack, which is the only check
            // that targets the rewrites directly rather than hoping a corpus
            // case happens to reach one — see `reduce_parity`.
            //
            // A pattern that compiles reduced but not unreduced is itself a
            // finding: reduction is an optimization, so it must not be what
            // makes a pattern emittable. Fail rather than skip.
            let unreduced = compile(&format!("U{tag}{emitted}"), false, true).unwrap_or_else(|e| {
                panic!(
                    "{pattern:?} with {opts:?} compiles with reduction but not without it \
                     ({e:?}); reduction is an optimization and must not gate emission"
                )
            });

            // And a third twin with the *emit*-stage heuristics disabled:
            // prefilters, the reverse inner-literal walk, the trailing
            // class-pair anchor, start analysis and leading-run fusion. These
            // decide which haystack positions are skipped, so one that skips too
            // much is a silent wrong answer -- see `heuristic_parity`. Same
            // reasoning as above: an optimization must not gate emission.
            let unheuristic =
                compile(&format!("H{tag}{emitted}"), true, false).unwrap_or_else(|e| {
                    panic!(
                        "{pattern:?} with {opts:?} compiles with search heuristics but not \
                         without them ({e:?}); they are an optimization and must not gate \
                         emission"
                    )
                });

            accepted += 1;
            tokens.extend(ts);
            tokens.extend(unreduced);
            tokens.extend(unheuristic);

            let f = format_ident!("eval_{ltag}{emitted}");
            let g = format_ident!("eval_unreduced_{ltag}{emitted}");
            let h = format_ident!("eval_unheuristic_{ltag}{emitted}");
            let uty = format_ident!("U{tag}{emitted}");
            let hty = format_ident!("H{tag}{emitted}");
            tokens.extend(quote! {
                pub fn #f(s: &str) -> crate::Snap { crate::snap(&#ty, s) }
                pub fn #g(s: &str) -> crate::Snap { crate::snap(&#uty, s) }
                pub fn #h(s: &str) -> crate::Snap { crate::snap(&#hty, s) }
            });

            let (uni, ci, ml, dnl, sg) = (
                opts.unicode,
                opts.case_insensitive,
                opts.multi_line,
                opts.dot_matches_new_line,
                opts.swap_greed,
            );
            let dialect_name = format!("{dialect:?}");
            entries.extend(quote! {
                crate::Case {
                    pattern: #pattern,
                    dialect: #dialect_name,
                    unicode: #uni,
                    case_insensitive: #ci,
                    multi_line: #ml,
                    dot_matches_new_line: #dnl,
                    swap_greed: #sg,
                    eval: #f,
                    eval_unreduced: #g,
                    eval_unheuristic: #h,
                },
            });
            emitted += 1;
        }

        // The skip above is silent by design, but a pool that mostly fails to
        // compile is a broken generator (or a dialect gate that rejects the
        // very constructs the pool exists to exercise) rather than a quiet
        // no-op. Fail loudly instead of shipping a fuzzer that tests nothing.
        assert!(
            accepted * 4 >= attempted,
            "{flavor:?}/{dialect:?}: only {accepted} of {attempted} generated patterns compiled; \
             the generator and the dialect have diverged"
        );
    }

    let table = format_ident!("{table}");
    tokens.extend(quote! {
        #[doc = #doc]
        pub static #table: &[crate::Case] = &[ #entries ];
    });
    (format_pool(tokens), emitted)
}

/// Byte mode, drawn from the `RegexCompatible` stream at a quarter of the
/// count. It is a fifth *pool* but not a fifth full-size one: every pattern
/// is a separate compiled matcher and the reduce twin already doubles the
/// build, so a full byte pool would cost more than the marginal coverage is
/// worth. A quarter is enough to exercise the byte emitters over varied
/// shapes; the exhaustive byte coverage lives in the parity corpus.
///
/// Byte mode and Unicode mode are mutually exclusive, so `unicode` is forced
/// off rather than sampled.
fn byte_pool(seed0: u64, n: usize) -> (String, usize) {
    let mut tokens = TokenStream::new();
    let mut byte_entries = TokenStream::new();
    let mut emitted = 0usize;
    {
        let mut seen: HashSet<String> = HashSet::new();
        let mut rng = pool_stream(seed0, Flavor::RegexCompatible);
        let mut accepted = 0usize;

        for _ in 0..n.div_ceil(4) {
            let pattern = gen_pattern(&mut rng, Flavor::RegexCompatible);
            let mut opts = FOpts::sample(&mut rng);
            opts.bytes = true;
            opts.unicode = false;

            if pattern.is_empty() || pattern.len() > MAX_PATTERN_LEN {
                continue;
            }
            if !seen.insert(format!("{pattern}|{opts:?}")) {
                continue;
            }

            let compile = |name: String, reduce: bool| {
                RegexBuilder::new(name, &pattern)
                    .dialect(Dialect::Rust)
                    .bytes(true)
                    .unicode(false)
                    .case_insensitive(opts.case_insensitive)
                    .multi_line(opts.multi_line)
                    .dot_matches_new_line(opts.dot_matches_new_line)
                    .swap_greed(opts.swap_greed)
                    .reduce(reduce)
                    .build()
            };

            // Byte mode rejects `\p{..}` and non-ASCII class members outright,
            // so a declined pattern here is ordinary rather than a signal.
            let Ok(ts) = compile(format!("B{emitted}"), true) else {
                continue;
            };
            let unreduced = compile(format!("BU{emitted}"), false)
                .expect("byte pattern compiles reduced, so it must compile unreduced");

            accepted += 1;
            tokens.extend(ts);
            tokens.extend(unreduced);

            let ty = format_ident!("B{emitted}");
            let uty = format_ident!("BU{emitted}");
            let f = format_ident!("beval_{emitted}");
            let g = format_ident!("beval_unreduced_{emitted}");
            tokens.extend(quote! {
                pub fn #f(s: &[u8]) -> crate::BSnap { crate::bsnap(&#ty, s) }
                pub fn #g(s: &[u8]) -> crate::BSnap { crate::bsnap(&#uty, s) }
            });

            let (ci, ml, dnl, sg) = (
                opts.case_insensitive,
                opts.multi_line,
                opts.dot_matches_new_line,
                opts.swap_greed,
            );
            byte_entries.extend(quote! {
                crate::BCase {
                    pattern: #pattern,
                    case_insensitive: #ci,
                    multi_line: #ml,
                    dot_matches_new_line: #dnl,
                    swap_greed: #sg,
                    eval: #f,
                    eval_unreduced: #g,
                },
            });
            emitted += 1;
        }

        // A byte pool that silently declined every case would look exactly like
        // one that passes, which is the failure mode this whole item exists to
        // avoid. `\p{..}` and non-ASCII members are the usual reason to decline,
        // and they are not that common in generated patterns.
        assert!(
            accepted * 4 >= n.div_ceil(4),
            "byte pool accepted only {accepted} of {} generated patterns; \
             byte mode and the generator have diverged",
            n.div_ceil(4)
        );
    }

    tokens.extend(quote! {
        /// Byte-mode patterns, oracled by `regex::bytes::Regex`.
        pub static BYTE_CASES: &[crate::BCase] = &[ #byte_entries ];
    });
    (format_pool(tokens), emitted)
}

/// Right-to-left mode, at a quarter of the count, the way the byte pool is
/// and for the same reason: every pattern is a separate compiled matcher and
/// the reduce twin doubles it again.
///
/// Drawn from the full length range rather than a cheaper short prefix of it.
/// Capping length was tried -- it buys twice the patterns for two-thirds the
/// build time -- and rejected, because the pattern that actually catches a
/// reverted `c43434b` is 180 bytes of nested lookbehind and alternation. The
/// defect class lives in complex patterns, so trading length for count trades
/// away the coverage this pool exists for.
///
/// `right_to_left` is a .NET-only flag, so this is the `DotNet` dialect. The
/// external oracles cannot be used at all here -- neither `regex` nor
/// `fancy-regex` has a right-to-left mode -- which is why these cases carry
/// no oracle and are a distinct type from `Case`. Reduce-parity is the whole
/// check, and it is the one that matters: the bug this pool exists for
/// (`c43434b`, where the atomicity passes reasoned in pattern order rather
/// than execution order and `a\w*` matched *nothing* right-to-left) is a
/// disagreement between the reduced and unreduced compilations of the same
/// pattern, not between regexity and anyone else.
fn rtl_pool(seed0: u64, n: usize) -> (String, usize) {
    let mut tokens = TokenStream::new();
    let mut rtl_entries = TokenStream::new();
    let mut emitted = 0usize;
    {
        let mut seen: HashSet<String> = HashSet::new();
        let mut rng = pool_stream(seed0, Flavor::DotNet);
        let mut attempted = 0usize;
        let mut accepted = 0usize;

        for _ in 0..n.div_ceil(4) {
            let pattern = gen_pattern(&mut rng, Flavor::DotNet);
            let mut opts = FOpts::sample(&mut rng);
            // `swap_greed` is a `regex`-crate flag with no .NET equivalent;
            // sampling it here would only widen the pool along an axis the
            // dialect does not have.
            opts.swap_greed = false;

            if pattern.is_empty() || pattern.len() > MAX_PATTERN_LEN {
                continue;
            }
            if !seen.insert(format!("{pattern}|{opts:?}")) {
                continue;
            }

            let compile = |name: String, reduce: bool| {
                RegexBuilder::new(name, &pattern)
                    .dialect(Dialect::DotNet)
                    .right_to_left(true)
                    .unicode(opts.unicode)
                    .case_insensitive(opts.case_insensitive)
                    .multi_line(opts.multi_line)
                    .dot_matches_new_line(opts.dot_matches_new_line)
                    .reduce(reduce)
                    .build()
            };

            attempted += 1;
            // `Flavor::DotNet` is built to the profile's feature set, so a
            // decline here is the ordinary kind -- a bounded general loop above
            // the emitter's cap, say -- rather than a construct mismatch. The
            // acceptance assert below is what keeps that claim honest.
            let Ok(ts) = compile(format!("L{emitted}"), true) else {
                continue;
            };
            let unreduced = compile(format!("LU{emitted}"), false).unwrap_or_else(|e| {
                panic!(
                    "{pattern:?} with {opts:?} compiles right-to-left with reduction but not \
                     without it ({e:?}); reduction is an optimization and must not gate emission"
                )
            });

            accepted += 1;
            tokens.extend(ts);
            tokens.extend(unreduced);

            let ty = format_ident!("L{emitted}");
            let uty = format_ident!("LU{emitted}");
            let f = format_ident!("leval_{emitted}");
            let g = format_ident!("leval_unreduced_{emitted}");
            tokens.extend(quote! {
                pub fn #f(s: &str) -> crate::Snap { crate::snap(&#ty, s) }
                pub fn #g(s: &str) -> crate::Snap { crate::snap(&#uty, s) }
            });

            let (uni, ci, ml, dnl) = (
                opts.unicode,
                opts.case_insensitive,
                opts.multi_line,
                opts.dot_matches_new_line,
            );
            rtl_entries.extend(quote! {
                crate::RtlCase {
                    pattern: #pattern,
                    unicode: #uni,
                    case_insensitive: #ci,
                    multi_line: #ml,
                    dot_matches_new_line: #dnl,
                    eval: #f,
                    eval_unreduced: #g,
                },
            });
            emitted += 1;
        }

        // Same guard as the other pools: a pool that declined almost everything
        // would pass silently while testing nothing, which is the exact failure
        // this item exists to fix in the first place.
        assert!(
            accepted * 2 >= attempted,
            "right-to-left pool accepted only {accepted} of {attempted} generated patterns; \
             the generator and the DotNet profile have diverged"
        );
    }

    tokens.extend(quote! {
        /// Right-to-left patterns. No external oracle has this mode, so these
        /// are checked only against their own unreduced compilations.
        pub static RTL_CASES: &[crate::RtlCase] = &[ #rtl_entries ];
    });
    (format_pool(tokens), emitted)
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=gen.rs");
    // Naming any `rerun-if-changed` at all replaces cargo's default "rerun when
    // anything in the package changed" heuristic, and neither of the two above
    // covers the compiler this script *calls*. Without these the pool keeps the
    // matchers it was built with while `regexity` changes underneath it -- which
    // makes every sabotage demonstration in this crate silently vacuous, since
    // breaking a reduction and re-running the sweep re-runs the old matchers.
    println!("cargo:rerun-if-changed=../regexity/src");
    println!("cargo:rerun-if-changed=../regexity_macros_impl/src");
    println!("cargo:rerun-if-env-changed=REGEXITY_FUZZ_PATTERNS");
    println!("cargo:rerun-if-env-changed=REGEXITY_FUZZ_SEED");

    let n: usize = env::var("REGEXITY_FUZZ_PATTERNS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(DEFAULT_PATTERNS);
    let seed0: u64 = env::var("REGEXITY_FUZZ_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);

    // Each pool is compiled in the dialect its oracle actually implements, so
    // the differential test compares like with like. This also keeps the
    // generator honest: the `Pcre` gate rejects the unbounded-width lookbehind
    // that `fancy-regex` does not explore correctly (see "Oracle limitations"
    // in this crate's README),
    // so those unsound comparisons are never generated in the first place.
    //
    // The pools share nothing: each draws from its own RNG stream, keeps its
    // own de-duplication set and now names its identifiers with its own tag, so
    // they run concurrently rather than one after another. `build.rs` is the
    // dominant cost of a cold `regexity_fuzz` build after rustc itself, and
    // this is the whole of that cost.
    let flavors = [
        PoolSpec {
            tag: "R",
            flavor: Flavor::RegexCompatible,
            dialect: Dialect::Rust,
            stream: 0,
            table: "REGEX_CASES",
            doc: "Patterns the `regex` crate can also parse, so it can serve as oracle.",
        },
        PoolSpec {
            tag: "F",
            flavor: Flavor::Backtracking,
            dialect: Dialect::Pcre,
            stream: 0,
            table: "FANCY_CASES",
            doc: "Backtracking-only patterns, oracled by `fancy-regex`.",
        },
        // The `JavaScript`, `Python` and `DotNet` dialects were derived from
        // those engines by hand; these pools turn that into a standing
        // differential check. They reuse the backtracking generator because all
        // three engines backtrack.
        PoolSpec {
            tag: "J",
            flavor: Flavor::JavaScript,
            dialect: Dialect::JavaScript,
            stream: 0,
            table: "JS_CASES",
            doc: "Patterns compiled in the `JavaScript` dialect, oracled by Node.",
        },
        PoolSpec {
            tag: "P",
            flavor: Flavor::Python,
            dialect: Dialect::Python,
            stream: 0,
            table: "PY_CASES",
            doc: "Patterns compiled in the `Python` dialect, oracled by `CPython` `re`.",
        },
        // Stream 1: stream 0 of this flavor is already spoken for by the
        // right-to-left pool below, and reusing it would make this pool a
        // duplicate of that one's patterns.
        PoolSpec {
            tag: "D",
            flavor: Flavor::DotNet,
            dialect: Dialect::DotNet,
            stream: 1,
            table: "DOTNET_CASES",
            doc: "Patterns compiled in the `DotNet` dialect, oracled by .NET.",
        },
        PoolSpec {
            tag: "V",
            flavor: Flavor::Java,
            dialect: Dialect::Java,
            stream: 0,
            table: "JAVA_CASES",
            doc: "Patterns compiled in the `Java` dialect, oracled by `java.util.regex`.",
        },
    ];

    let pools: Vec<(String, usize)> = thread::scope(|scope| {
        let handles: Vec<_> = flavors
            .into_iter()
            .map(|spec| scope.spawn(move || flavor_pool(seed0, n, spec)))
            .chain([scope.spawn(move || byte_pool(seed0, n))])
            .chain([scope.spawn(move || rtl_pool(seed0, n))])
            .collect();
        handles
            .into_iter()
            // A pool asserts on a generator that has drifted from its dialect,
            // and that assert is the point of the pool. Re-raise it on this
            // thread so cargo reports a failed build script rather than a
            // successful one that quietly dropped a pool.
            .map(|h| h.join().unwrap_or_else(|e| panic::resume_unwind(e)))
            .collect()
    });

    let emitted: usize = pools.iter().map(|&(_, count)| count).sum();
    assert!(emitted > 0, "no patterns compiled; the generator is broken");

    let mut source = String::new();
    for (pool, _) in &pools {
        source.push_str(pool);
    }
    // The pools cannot emit these: they are one fact about the whole run, and
    // each pool only knows its own share.
    let _ = write!(
        source,
        "/// The `REGEXITY_FUZZ_SEED` the compiled pools were drawn with.\n\
         pub const POOL_SEED: u64 = {seed0};\n\
         /// The `REGEXITY_FUZZ_PATTERNS` the compiled pools were drawn with.\n\
         pub const POOL_PATTERNS: usize = {n};\n"
    );

    let _ = write!(
        source,
        "/// The resolved versions of the differential oracles the pools were\n\
         /// compared against, read out of the tracked workspace lockfile.\n\
         pub const ORACLE_VERSIONS: &str = {:?};\n",
        oracle_versions()
    );

    let out_dir = env::var("OUT_DIR").expect("OUT_DIR is always set by cargo");
    fs::write(Path::new(&out_dir).join("fuzz_generated.rs"), source)
        .expect("writing generated matchers should succeed");
}

/// The oracle crate versions this sweep is comparing against, formatted for a
/// failure report.
///
/// A sweep failure is supposed to be reproducible from its report alone, and
/// `REGEXITY_FUZZ_SEED` plus `REGEXITY_FUZZ_PATTERNS` only reproduce *our* side
/// of the comparison. The other side is whichever `regex` and `fancy-regex`
/// cargo resolved, so the report has to name them too.
///
/// Read out of the tracked lockfile rather than from `cargo metadata`, because
/// invoking cargo from a build script deadlocks on the package lock.
fn oracle_versions() -> String {
    const ORACLES: [&str; 2] = ["regex", "fancy-regex"];

    let lock = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    println!("cargo:rerun-if-changed={}", lock.display());
    let Ok(text) = fs::read_to_string(&lock) else {
        return "oracle versions unavailable: no workspace Cargo.lock".to_owned();
    };

    let mut found: Vec<String> = Vec::new();
    let mut name: Option<&str> = None;
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix("name = ") {
            name = Some(rest.trim_matches('"'));
        } else if let Some(rest) = line.strip_prefix("version = ")
            && let Some(n) = name.take()
            && ORACLES.contains(&n)
        {
            found.push(format!("{n} {}", rest.trim_matches('"')));
        }
    }

    // An empty string here would make the report *look* complete while saying
    // nothing, which is the failure mode the stamp exists to remove.
    assert_eq!(
        found.len(),
        ORACLES.len(),
        "the workspace lockfile should name every differential oracle {ORACLES:?}, found {found:?}"
    );
    found.join(", ")
}
