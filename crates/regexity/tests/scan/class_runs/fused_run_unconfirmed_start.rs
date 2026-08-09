#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! Fusing a leading class run into the entry point is only sound if the
//! `next_start` that was actually emitted confirms that run.
//!
//! The fusion drops the run's first `min` characters from the entry point
//! entirely: where the unfused entry counts them, the fused one sets
//! `end = pos + min` and `count = min` and carries on. That is valid exactly
//! because `run_forward` calls the entry point only at a position `next_start`
//! just returned, so for the `ClassRun` strategy those characters are already
//! known to match.
//!
//! The decision to fuse consulted `compute_start_opt`, but `emit_next_start`
//! does not: it tries the reverse inner-literal and trailing class-pair paths
//! first. Neither confirms a leading run. Worse, both *can* return `start`
//! itself — when the backward walk from the literal lands before the caller's
//! lower bound, they fall back to proposing `start` rather than skipping a
//! literal that may still yield a match starting later. That fallback is sound
//! against an entry point that checks what it matches, and unsound against one
//! that has been told it need not.
//!
//! So a pattern with both a leading class run and a required inner literal
//! fused against a strategy that vouched for nothing, and the entry point
//! skipped `min` characters at a position where the run did not occur. It
//! reported matches beginning at characters the pattern cannot match — the
//! spans below start at a newline against a leading `[A-Za-z]{4}` — and,
//! because the fabricated start is earlier than the true one, an iterating
//! search resumed too early and reported extra matches as well.
//!
//! Found by rebar's count verification on `10-bounded-repeat/context`, which
//! expects 53 matches over the Rust sources and got 63.

use regexity::Regex as _;

include!("../../support/strategy.rs");

// The reduced form: a leading class run, then a required literal with a wide
// bounded repeat on each side of it.
regexity::regex!(
    Reduced,
    r"[A-Za-z]{4} [\s\S]{0,60}R[\s\S]{0,60} [A-Za-z]{4}"
);

// The benchmark pattern itself, so the case that found this stays pinned in the
// shape it was found in.
regexity::regex!(
    Context,
    r"[A-Za-z]{10}\s+[\s\S]{0,100}Result[\s\S]{0,100}\s+[A-Za-z]{10}"
);

/// The 133-byte reduction of the benchmark haystack. `rust/regex`, Python's
/// `re` and node.js all report exactly one match here.
const HAYSTACK: &str = "fficiently no::Result<()>unimple// A description of the errors goes here.\npub fn pub_fn_with_errors_header() -> Result<(), nimplement";

#[test]
fn a_fused_entry_point_is_not_used_at_an_unconfirmed_position() {
    let spans: Vec<(usize, usize)> = Reduced
        .find_iter(HAYSTACK)
        .map(|m| (m.start(), m.end()))
        .collect();
    // Before the fix this was `[(6, 72), (73, 127)]`; byte 73 is a newline.
    assert_eq!(spans, [(6, 72)]);
}

#[test]
fn every_reported_span_is_a_match_of_its_own_text() {
    // The property the wrong answer violated, stated directly: a span the
    // search reports must be one the pattern produces when run on just that
    // text. This catches a mis-located start without needing to know the right
    // answer, which is what makes it worth asserting separately from the spans
    // above.
    for m in Reduced.find_iter(HAYSTACK) {
        let text = m.as_str();
        let inner = Reduced.find(text).unwrap_or_else(|| {
            panic!(
                "span {:?} = {text:?} does not match itself",
                (m.start(), m.end())
            )
        });
        assert_eq!((inner.start(), inner.end()), (0, text.len()));
    }
}

#[test]
fn the_benchmark_pattern_agrees_with_every_other_engine() {
    // `10-bounded-repeat/context` in reduced form. The leading run is `{10}`
    // here rather than `{4}`, which is what makes it a separate case: the
    // number of characters the fused entry skipped is the number it got wrong.
    let spans: Vec<(usize, usize)> = Context
        .find_iter(HAYSTACK)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(spans, [(0, 47)]);
}

#[test]
fn fused_leading_run_implies_a_confirming_strategy() {
    // The invariant behind the fix, rather than one more instance of it.
    //
    // `regex.rs` decides whether to fuse by re-deriving which `next_start`
    // *would* be chosen, so it duplicates the precedence order in
    // `emit_next_start`. Duplicated orders drift. This pins the two together:
    // whenever a pattern fused its leading run, the strategy that was actually
    // emitted must be one that confirms it.
    //
    // The patterns below are chosen to land on both sides of the question --
    // some fuse, some reach reverse-inner or trailing class-pair with a leading
    // run present -- so this is not vacuously true over a corpus that never
    // fuses. That is asserted at the end.
    let patterns = [
        // Reverse-inner or class-pair candidates that also have a leading run.
        r"[A-Za-z]{4} [\s\S]{0,60}R[\s\S]{0,60} [A-Za-z]{4}",
        r"[A-Za-z]{10}\s+[\s\S]{0,100}Result[\s\S]{0,100}\s+[A-Za-z]{10}",
        r"[a-z]{3}-[\s\S]{0,30}KEY[\s\S]{0,30}-[a-z]{3}",
        r"[0-9]{4}[\s\S]{0,50}TOKEN[\s\S]{0,50}[0-9]{4}",
        r"[A-Za-z]{5}.{0,40}xyzzy",
        // A decoded character-class run, which should fuse.
        r"\p{L}{8,13}",
        r"[0-9]{4,}",
        r"[a-f]{6}zzz",
        r"[A-Z]{3}[0-9]+",
        // No leading run at all.
        r"foo[0-9]+",
        r"(\s*)#\s*noqa",
    ];
    let mut fused_seen = 0;
    let mut unfused_with_run_seen = 0;
    for p in patterns {
        let f = facts(p, Dialect::Rust);
        if f.fused_leading_run {
            fused_seen += 1;
            assert!(
                matches!(
                    f.strategy,
                    SearchStrategy::ClassRun | SearchStrategy::CharClassRun
                ),
                "`{p}` fused its leading class run but compiled to {:?}, \
                 which does not confirm one",
                f.strategy
            );
        } else if matches!(
            f.strategy,
            SearchStrategy::ReverseInner { .. } | SearchStrategy::TrailingClassPair
        ) {
            unfused_with_run_seen += 1;
        }
    }
    // Both sides of the invariant have to be exercised for it to mean anything.
    assert!(fused_seen > 0, "no pattern fused, so the check is vacuous");
    assert!(
        unfused_with_run_seen > 0,
        "no pattern reached a non-confirming strategy, so the check is vacuous"
    );
}
