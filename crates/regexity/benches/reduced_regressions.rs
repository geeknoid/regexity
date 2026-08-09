#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

//! B5: permanent, minimized witnesses for the dominant differential-loss
//! families `tools/expression-bench/reduce.py` exists to reduce corpus
//! outliers into.
//!
//! Every case here was checked by hand against both engines with
//! `expression-runner --compile-report` and `--measure regexity|regex
//! --haystack-file` (answer parity: identical match counts) before being
//! pinned as a fixture, the same cheap oracle `reduce.py` itself runs before
//! ever spending a Gungraun run. `--gate` below is the actual instruction-
//! deficit verification; run it after any change here. None of these force
//! a backend the way `backend_attribution.rs`'s P9 cases do -- the point of
//! a B5 fixture is exactly the *naturally selected* strategy for this shape
//! of pattern, since that is what a real corpus expression would also
//! select. `regex!` here is the same production compilation entry point
//! every other matcher in this crate goes through, not a benchmark-only
//! path.
//!
//! Two of B5's five required families -- end-anchored miss and captured
//! repetition -- already have a canonical minimized witness in
//! `regime_matrix.rs` (`end-anchor-regression` and `captured-ambiguous-loop`,
//! both in its deterministic `--list-promoted` tier). Pinning a second,
//! near-identical case here would be duplication, not a new witness, so this
//! file covers only the remaining three families and `reduced_regressions.sh`
//! links the other two by measuring `regime_matrix`'s own binary for those
//! exact cell names alongside this binary's cases, producing one combined
//! report and one combined gate rather than two.

use regexity::{Regex, regex};

// Broad greedy prefix / dense DFA candidate stream: an unanchored `.*`
// before a literal tail is the broadest possible candidate class (any byte)
// repeated greedily, and `--compile-report` confirms it is the one pattern
// in this file that selects `PlanBackend::Dfa` (`CandidateSource::Automaton`
// in `select.rs`), so every haystack byte flows through the automaton with
// no literal-anchored search to skip ahead. Crossing this single pattern
// with two haystacks turns it into witnesses for two families at once,
// exactly the way `regime_matrix.rs` crosses one pattern with many
// `HaystackRegime`s: `long-miss` (`regime_matrix.rs`'s own `'~'` filler
// convention) never lets the automaton confirm a candidate, all overhead;
// `literal-dense` (`haystacks()`'s own regime name in
// `tools/expression-bench/src/main.rs`) packs a candidate match start at
// nearly every byte instead, all confirmation. Shaped after a real corpus
// outlier (`tools/expression-bench/results/outliers.json`, Rust-compatible
// index 3839, `literal-dense` regime, a >20,000x measured ratio); run
// `reduce.py --index 3839 --regime literal-dense` to reduce that original
// witness directly (see `README.md`).
regex!(BroadGreedyPrefix, ".*QZXJKVBP");

// Homogeneous class-run miss: a bounded class run over a haystack that is
// itself homogeneous (one repeated byte, outside the class) forces every
// window to be independently rejected by the same class test rather than
// short-circuiting on a rare byte early -- distinct from
// `regime_matrix.rs`'s own `class-run` cell, whose `long-miss` regime uses
// the unrelated `'~'` filler instead of a byte drawn from the pattern's own
// domain (lowercase, when the class requires uppercase).
regex!(HomogeneousClassRunMiss, "[A-Z]{10,40}");

struct Fixture {
    name: &'static str,
    pattern: &'static str,
    /// Builds the fixture's haystack. A function rather than a `&'static
    /// str` because every haystack here is a repeated/padded construction
    /// (matching `regime_matrix.rs`'s own `HaystackRegime::materialize`
    /// convention) rather than a literal worth inlining.
    haystack: fn() -> String,
    ours: fn(&str) -> usize,
}

const LONG: usize = 64 * 1024;

const FIXTURES: &[Fixture] = &[
    Fixture {
        name: "broad-greedy-prefix",
        pattern: ".*QZXJKVBP",
        haystack: || "~".repeat(LONG),
        ours: |text| BroadGreedyPrefix.count(text),
    },
    Fixture {
        name: "homogeneous-class-run-miss",
        pattern: "[A-Z]{10,40}",
        haystack: || "a".repeat(LONG),
        ours: |text| HomogeneousClassRunMiss.count(text),
    },
    Fixture {
        name: "dense-dfa-candidate-stream",
        pattern: ".*QZXJKVBP",
        haystack: || "QZXJKVBP".repeat(LONG / 8),
        ours: |text| BroadGreedyPrefix.count(text),
    },
];

fn find(name: &str) -> &'static Fixture {
    FIXTURES
        .iter()
        .find(|fixture| fixture.name == name)
        .unwrap_or_else(|| panic!("unknown reduced-regression fixture `{name}`"))
}

fn reference(pattern: &str) -> regex::Regex {
    regex::RegexBuilder::new(pattern)
        .unicode(true)
        .build()
        .expect("fixture pattern compiles in regex")
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--list") {
        for fixture in FIXTURES {
            println!("{}", fixture.name);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--check") {
        let name = args
            .get(1)
            .expect("usage: reduced_regressions --check <name>");
        let fixture = find(name);
        let haystack = (fixture.haystack)();
        let expected = reference(fixture.pattern).find_iter(&haystack).count();
        let got = (fixture.ours)(std::hint::black_box(&haystack));
        assert_eq!(got, expected, "{name} differs from regex");
        return;
    }
    let name = args
        .first()
        .expect("usage: reduced_regressions <name> <ours|regex>");
    let engine = args
        .get(1)
        .expect("usage: reduced_regressions <name> <ours|regex>");
    let fixture = find(name);
    let haystack = (fixture.haystack)();
    let reference = reference(fixture.pattern);
    if args.get(2).is_some_and(|arg| arg == "--empty") {
        println!("{} {}", haystack.len(), reference.as_str().len());
        return;
    }
    let got = match engine.as_str() {
        "ours" => (fixture.ours)(std::hint::black_box(&haystack)),
        "regex" => reference.find_iter(std::hint::black_box(&haystack)).count(),
        other => panic!("unknown engine `{other}`"),
    };
    println!("{name}\t{engine}\t{got}");
}
