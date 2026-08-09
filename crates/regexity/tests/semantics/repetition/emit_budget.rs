#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    dead_code,
    reason = "test/bench/example code"
)]
//! A mandatory repeat count used to be emitted straight-line, however large.
//!
//! `MAX_UNROLL` bounded a loop's *optional* layers and nothing else, so the
//! `min` copies were emitted one after another whatever `min` was. Nothing
//! bounded it: the parser accepts up to `u32::MAX`, and nesting multiplies, so
//! `(?:(?:abc){1000}){1000}` asked for a million copies of the body's matcher
//! functions — a `rustc` invocation that does not return.
//!
//! The emitter now carries a build-time budget, the way `reduce` already did,
//! and spends it on unrolled copies. When it runs out mid-run the remaining
//! copies become a counted loop, which is sound because `X{n}` is a mandatory
//! sequence: `k` copies followed by `X{n-k}` matches exactly what `n` copies
//! match.
//!
//! The bound itself is asserted in `codegen_size.rs`, where the corpus and the
//! baseline live. What is asserted here is the half a size test cannot see —
//! that a repeat split across the two forms still matches the same strings. The
//! split is invisible from the outside, so every case below is a pattern whose
//! answer must not depend on where it fell.

use regexity::{Regex, regex};

include!("../../support/strategy.rs");

/// Where the split falls is what the budget decides, and the file header is
/// right that it is "invisible from the outside" -- which is exactly why the
/// budget itself is unguarded here. `MAX_EMIT_FUNCS` can be set to eight or to
/// eight million and every answer below stays correct; only the size of the
/// `rustc` invocation moves, and that is the whole point of having a budget.
///
/// `codegen_size.rs` pins the resulting bytes for a corpus, but it is a
/// whole-file total against a recorded baseline: it says the number changed, not
/// that the budget is what bounds it. This asserts the bound directly.
#[test]
fn the_budget_and_not_the_count_is_what_bounds_the_emitted_code() {
    let funcs = |pat: &str| facts(pat, Dialect::Pcre).emitted_funcs;

    // Below the budget, so the whole repeat is unrolled and the cost is the
    // count.
    let short = funcs("^(?:abc){8}$");
    assert!(
        short < funcs("^(?:abc){16}$"),
        "an unrolled repeat should cost more code as its count grows"
    );

    // Past it, the remainder becomes a counted loop, so the cost stops tracking
    // the count -- doubling it, and multiplying it out through nesting, buys
    // nothing more.
    let long = funcs("^(?:abc){1000}$");
    assert!(
        long > short,
        "a long repeat should still unroll what it can afford"
    );
    assert_eq!(
        long,
        funcs("^(?:abc){2000}$"),
        "twice the count, same budget"
    );
    assert_eq!(
        long,
        funcs("^(?:(?:ab){50}){50}$"),
        "nesting multiplies the count, not the code"
    );
}

/// The control: far below the budget, so it is emitted entirely unrolled and is
/// unaffected by any of this. It passes with and without the fix.
#[test]
fn a_short_mandatory_repeat_is_unaffected() {
    regex!(Short, "^(?:abc){8}$");
    assert!(Short.is_match("abc".repeat(8)));
    assert!(!Short.is_match("abc".repeat(7)));
    assert!(!Short.is_match("abc".repeat(9)));
}

/// The case that motivated the budget: 1000 copies of a three-character body,
/// which is 141 KB of generated code today and was 272 KB before. The count is
/// exact on both sides of the split.
#[test]
fn a_long_mandatory_repeat_counts_exactly() {
    regex!(Long, "^(?:abc){1000}$");
    assert!(Long.is_match("abc".repeat(1000)));
    assert!(!Long.is_match("abc".repeat(999)));
    assert!(!Long.is_match("abc".repeat(1001)));
    // One byte wrong in the counted tail, which the unrolled prefix cannot see.
    let mut nearly = "abc".repeat(1000);
    nearly.replace_range(2997..2998, "z");
    assert!(!Long.is_match(&nearly));
    // And one byte wrong in the unrolled prefix.
    let mut early = "abc".repeat(1000);
    early.replace_range(1..2, "z");
    assert!(!Long.is_match(&early));
}

/// Nesting is where the copies multiplied. The outer loop's copies each contain
/// the whole inner loop, so the budget runs out partway through the outer run
/// and the inner loops on either side of that point are emitted differently.
#[test]
fn a_nested_mandatory_repeat_counts_exactly() {
    regex!(Nested, "^(?:(?:ab){50}){50}$");
    assert!(Nested.is_match("ab".repeat(2500)));
    assert!(!Nested.is_match("ab".repeat(2499)));
    assert!(!Nested.is_match("ab".repeat(2501)));
}

/// The unbounded form has the same mandatory prefix, emitted by the same code.
/// Past `min` it is the star that runs, so the split must not disturb where the
/// prefix ends and the loop begins.
#[test]
fn an_unbounded_repeat_keeps_its_minimum() {
    regex!(Open, "^(?:abc){600,}$");
    assert!(!Open.is_match("abc".repeat(599)));
    assert!(Open.is_match("abc".repeat(600)));
    assert!(Open.is_match("abc".repeat(601)));
    assert!(Open.is_match("abc".repeat(900)));
}

/// A body with an alternation costs several emitted functions per copy, so the
/// budget runs out after far fewer copies than the count suggests — the reason
/// the meter counts functions rather than copies. Both branches must still be
/// available on both sides of the split.
#[test]
fn an_alternating_body_matches_either_branch_across_the_split() {
    regex!(Alt, "^(?:a|bc){400}$");
    let mixed: String = (0..400)
        .map(|i| if i % 3 == 0 { "a" } else { "bc" })
        .collect();
    assert!(Alt.is_match(&mixed));
    assert!(Alt.is_match("a".repeat(400)));
    assert!(Alt.is_match("bc".repeat(400)));
    assert!(!Alt.is_match("a".repeat(399)));
}

/// A capture inside the repeat reports the last iteration. The unrolled copies
/// write the group directly and the counted tail writes it through the loop
/// body, so a split repeat is the one place those two could disagree.
#[test]
fn a_capture_inside_the_repeat_reports_the_last_iteration() {
    regex!(Cap, "^(?:x(\\d)){400}$");
    let mut subject = String::new();
    for i in 0u32..400 {
        subject.push('x');
        subject.push(char::from(
            b'0' + u8::try_from(i % 10)
                .expect("test fixture must compile or produce the expected match"),
        ));
    }
    let c = Cap.captures(&subject).expect("should match");
    assert_eq!(&c[1], "9", "the 400th iteration read x9");
}

/// A nullable body is the case the counted form guards specially: below `min` an
/// empty iteration is still forced, so `(?:z?){400}` must accept the empty
/// string rather than stalling at the first iteration that consumes nothing.
#[test]
fn a_nullable_body_still_reaches_its_minimum() {
    regex!(Nullable, "^(?:(?:zy)?){400}$");
    assert!(Nullable.is_match(""));
    assert!(Nullable.is_match("zy".repeat(400)));
    assert!(Nullable.is_match("zy".repeat(17)));
    assert!(!Nullable.is_match("zyz"));
}

/// A count several times the budget, so most of the run is counted rather than
/// unrolled. It still has to be a real bound rather than a truncation — 2000
/// means 2000.
///
/// Not larger only because the compile-time cost of the test grows with it. The
/// count used to be bounded by the stack instead — the counted form recursed
/// once per iteration, so a four-figure count in a debug build sat close to the
/// test thread's limit — but a counted loop is driven by a `while` now, and
/// `(?:abc){1,100000}` runs.
#[test]
fn a_count_far_past_the_budget_is_still_the_count() {
    regex!(Huge, "^(?:abc){2000}$");
    assert!(Huge.is_match("abc".repeat(2000)));
    assert!(!Huge.is_match("abc".repeat(1999)));
    assert!(!Huge.is_match("abc".repeat(2001)));
}
