// Included with `include!("support/strategy.rs")`. Each including file uses a
// different subset of the helpers, so the unused ones are allowed at the crate
// level of those files rather than here, where neither `allow` nor `expect`
// would be right for all of them.
//
// Included with `include!("support/strategy.rs")`. Not a test target of its own:
// files directly in `tests/` are compiled separately, so a shared helper has to
// live in a subdirectory.

use regexity_macros_impl::{CodegenFacts, RegexBuilder, SearchStrategy, dialect::Dialect};

/// Ask the compiler what it decided for `pattern` under `dialect`.
#[track_caller]
fn facts(pattern: &str, dialect: Dialect) -> CodegenFacts {
    RegexBuilder::new("Probe", pattern.to_string())
        .dialect(dialect)
        .codegen_facts()
        .unwrap_or_else(|e| panic!("`{pattern}` failed to compile: {e}"))
}

/// Assert that `pattern` compiled to `strategy`.
///
/// A regression test that pins an optimisation reaches it by *guessing* a pattern
/// shape, then asserts a match result -- which the generic path produces just as
/// correctly. Move a threshold and the pattern quietly compiles down some other
/// route, the answers stay right, and the test goes on passing while the code it
/// was written to guard has become unreachable from it. This turns the guess into
/// a claim that can fail.
///
/// Note the direction of the check: it says which strategy was chosen, not which
/// text appears in the emitted code. Reading the tokens is a second guess -- for
/// instance `a(b|c)d` emits `Substring::new` while `(?:z|cc)c+_` emits neither
/// that nor anything else recognisable, despite both being ordinary unanchored
/// searches. The emitter reports its own decision instead.
#[track_caller]
fn assert_compiles_to(pattern: &str, dialect: Dialect, strategy: SearchStrategy) {
    let got = facts(pattern, dialect).strategy;
    assert_eq!(
        got, strategy,
        "`{pattern}` compiled to {got:?}, not {strategy:?} -- \
         the case no longer reaches the code it was written to pin"
    );
}

/// Assert whether `pattern` carries a failure-memoization table.
///
/// The backtracking blow-up guards are the other decision invisible to a match
/// result: an unmemoized matcher returns the same answer, just not this year.
#[track_caller]
fn assert_memoized(pattern: &str, dialect: Dialect, memoized: bool) {
    let got = facts(pattern, dialect).memoized;
    assert_eq!(
        got,
        memoized,
        "`{pattern}` {} memoized -- expected {}",
        if got { "is" } else { "is not" },
        if memoized { "it to be" } else { "not" }
    );
}

/// Ask the compiler which *prefilter* it would choose for `pattern`, with the
/// DFA tier held back.
///
/// A row that pins a prefilter is pinning an analysis -- "this shape is not
/// factorable", "this backward walk is unsound" -- and that analysis still runs
/// and still has to be right for every pattern the table declines. But the table
/// selects no prefilter at all, so once it claims a pattern the row stops saying
/// anything. Asking with the tier off keeps the question the row was asking.
///
/// The knob is used rather than a tweak to the pattern because a tweak changes
/// the analysis under test: wrapping a pattern in a group hides a trailing class
/// pair from its detector, which is the same silent loss by another route.
#[track_caller]
fn assert_prefilter_is(pattern: &str, dialect: Dialect, strategy: SearchStrategy) {
    let got = RegexBuilder::new("Probe", pattern.to_string())
        .dialect(dialect)
        .dfa(false)
        .codegen_facts()
        .unwrap_or_else(|e| panic!("`{pattern}` failed to compile: {e}"))
        .strategy;
    assert_eq!(
        got, strategy,
        "`{pattern}` chose the prefilter {got:?}, not {strategy:?} -- \
         the case no longer reaches the code it was written to pin"
    );
}
