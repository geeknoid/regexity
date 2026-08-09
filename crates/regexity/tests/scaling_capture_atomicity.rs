#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! A capturing group must not change how a pattern *scales*.
//!
//! `reduce` fixes the trailing `b*` of `_?\w+?b*1` atomic, because `b` and `1`
//! are disjoint and backtracking into it can never help. For a long time the
//! identical expression wrapped in a *capturing* group did not get that
//! treatment: `make_loops_atomic` computed a successor set only inside a
//! `Concatenate` and recursed through a `Capture` with no idea what followed the
//! group, so `b*` stayed greedy. The lazy `\w+?` and the greedy `b*` then split
//! the haystack `O(n)` ways each, and the unanchored walk over start positions
//! multiplied by `n` again -- cubic against the quadratic of the bare form, and
//! 20x slower in absolute terms by `n = 1600`.
//!
//! The successor set now crosses a capture close, and the three forms below
//! agree. This file is what says so in numbers; the tree-level and behavioural
//! guards are in `reduce::tests::atomicity::follow_scopes` and
//! `tests/loop_atomicity_scopes.rs`, and the standing automatic guard is
//! the feature-level Gungraun suite, where the same change is worth -18% on
//! `surface/captures` and -64% on `surface/captures-by-name`.
//!
//! Ignored by default because it is a timing measurement, not an assertion: run
//! it with `cargo test --release -p regexity --test scaling_capture_atomicity --
//! --ignored --nocapture`.

use regexity::{Regex as _, regex};
use std::fmt::Write as _;
use std::time::Instant;

// All three are quadratic, and all three reduce `b*` to `Atomic`.
regex!(NoGroup, r"_?\w+?b*1", dialect = Pcre);
regex!(NonCapturing, r"(?:_?\w+?b*)1", dialect = Pcre);
regex!(Capturing, r"(_?\w+?b*)1", dialect = Pcre);

fn scale(name: &str, f: impl Fn(&str) -> bool) {
    let mut prev: Option<f64> = None;
    let mut line = String::new();
    for n in [200usize, 400, 800, 1600] {
        let haystack = "b".repeat(n);
        // Best of three: these run long enough that a single sample picks up
        // scheduler noise big enough to move a ratio by a factor of two.
        let ms = (0..3)
            .map(|_| {
                let start = Instant::now();
                std::hint::black_box(f(&haystack));
                start.elapsed().as_secs_f64() * 1000.0
            })
            .fold(f64::INFINITY, f64::min);
        write!(line, "{ms:9.1}ms").expect("writing to a String cannot fail");
        match prev {
            Some(p) => write!(line, " (x{:.2})", ms / p),
            None => write!(line, "       "),
        }
        .expect("writing to a String cannot fail");
        prev = Some(ms);
    }
    println!("{name:14}{line}");
}

/// A doubling settles at about 5.7x for all three forms, which is the bare
/// pattern's own shape. Before the successor set crossed a capture close the
/// third line ran at a flat 7.8x and reached 964 ms where the others reached 48.
#[test]
#[ignore = "timing measurement, not an assertion"]
fn a_capturing_group_costs_a_factor_of_n() {
    scale("no group", |h| NoGroup.find(h).is_some());
    scale("non-capturing", |h| NonCapturing.find(h).is_some());
    scale("capturing", |h| Capturing.find(h).is_some());
}
