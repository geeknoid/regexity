#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

//! B5: permanent, minimized regression witnesses for differential-loss
//! families reduced from corpus outliers by
//! `tools/expression-bench/reduce.py`.
//!
//! Every case here was checked by hand against both engines with
//! `expression-runner --compile-report` and `--measure regexity|regex
//! --haystack-file` (answer parity: identical match counts) before being
//! pinned as a fixture, the same cheap oracle `reduce.py` itself runs before
//! ever spending a Gungraun run. `--gate` below is the actual instruction-
//! advantage verification; run it after any change here. None of these force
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
    ours: Operations,
}

#[derive(Clone, Copy)]
struct Operations {
    is_match: fn(&str) -> usize,
    find: fn(&str) -> usize,
    captures: fn(&str) -> usize,
    count: fn(&str) -> usize,
}

#[derive(Clone, Copy)]
enum Operation {
    IsMatch,
    Find,
    Captures,
    Count,
}

impl Operation {
    fn parse(value: &str) -> Self {
        match value {
            "is-match" => Self::IsMatch,
            "find" => Self::Find,
            "captures" => Self::Captures,
            "count" => Self::Count,
            other => panic!("unknown operation `{other}`"),
        }
    }

    fn ours(self, fixture: &Fixture, haystack: &str) -> usize {
        match self {
            Self::IsMatch => (fixture.ours.is_match)(haystack),
            Self::Find => (fixture.ours.find)(haystack),
            Self::Captures => (fixture.ours.captures)(haystack),
            Self::Count => (fixture.ours.count)(haystack),
        }
    }

    fn reference(self, regex: &regex::Regex, haystack: &str) -> usize {
        match self {
            Self::IsMatch => usize::from(regex.is_match(haystack)),
            Self::Find => regex
                .find(haystack)
                .map_or(0, |matched| span_summary(matched.start(), matched.end())),
            Self::Captures => regex.captures(haystack).map_or(0, |captures| {
                captures.iter().fold(1_usize, |summary, matched| {
                    summary.wrapping_mul(1_000_003).wrapping_add(
                        matched.map_or(0, |matched| span_summary(matched.start(), matched.end())),
                    )
                })
            }),
            Self::Count => regex.find_iter(haystack).count(),
        }
    }
}

fn span_summary(start: usize, end: usize) -> usize {
    start
        .wrapping_add(1)
        .wrapping_mul(65_537)
        .wrapping_add(end.wrapping_add(1))
}

const LONG: usize = 64 * 1024;

const FIXTURES: &[Fixture] = &[
    Fixture {
        name: "broad-greedy-prefix",
        pattern: ".*QZXJKVBP",
        haystack: || "~".repeat(LONG),
        ours: Operations {
            is_match: |text| usize::from(BroadGreedyPrefix.is_match(text)),
            find: |text| {
                BroadGreedyPrefix
                    .find(text)
                    .map_or(0, |matched| span_summary(matched.start(), matched.end()))
            },
            captures: |text| {
                BroadGreedyPrefix.captures(text).map_or(0, |captures| {
                    captures.iter().fold(1_usize, |summary, matched| {
                        summary.wrapping_mul(1_000_003).wrapping_add(
                            matched
                                .map_or(0, |matched| span_summary(matched.start(), matched.end())),
                        )
                    })
                })
            },
            count: |text| BroadGreedyPrefix.count(text),
        },
    },
    Fixture {
        name: "homogeneous-class-run-miss",
        pattern: "[A-Z]{10,40}",
        haystack: || "a".repeat(LONG),
        ours: Operations {
            is_match: |text| usize::from(HomogeneousClassRunMiss.is_match(text)),
            find: |text| {
                HomogeneousClassRunMiss
                    .find(text)
                    .map_or(0, |matched| span_summary(matched.start(), matched.end()))
            },
            captures: |text| {
                HomogeneousClassRunMiss
                    .captures(text)
                    .map_or(0, |captures| {
                        captures.iter().fold(1_usize, |summary, matched| {
                            summary.wrapping_mul(1_000_003).wrapping_add(
                                matched.map_or(0, |matched| {
                                    span_summary(matched.start(), matched.end())
                                }),
                            )
                        })
                    })
            },
            count: |text| HomogeneousClassRunMiss.count(text),
        },
    },
    Fixture {
        name: "dense-dfa-candidate-stream",
        pattern: ".*QZXJKVBP",
        haystack: || "QZXJKVBP".repeat(LONG / 8),
        ours: Operations {
            is_match: |text| usize::from(BroadGreedyPrefix.is_match(text)),
            find: |text| {
                BroadGreedyPrefix
                    .find(text)
                    .map_or(0, |matched| span_summary(matched.start(), matched.end()))
            },
            captures: |text| {
                BroadGreedyPrefix.captures(text).map_or(0, |captures| {
                    captures.iter().fold(1_usize, |summary, matched| {
                        summary.wrapping_mul(1_000_003).wrapping_add(
                            matched
                                .map_or(0, |matched| span_summary(matched.start(), matched.end())),
                        )
                    })
                })
            },
            count: |text| BroadGreedyPrefix.count(text),
        },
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
        let reference = reference(fixture.pattern);
        for operation in [
            Operation::IsMatch,
            Operation::Find,
            Operation::Captures,
            Operation::Count,
        ] {
            let expected = operation.reference(&reference, &haystack);
            let got = operation.ours(fixture, std::hint::black_box(&haystack));
            assert_eq!(got, expected, "{name} differs from regex");
        }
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
    let operation = args
        .get(2)
        .filter(|argument| !argument.starts_with("--"))
        .map_or(Operation::Count, |argument| Operation::parse(argument));
    let empty = if let Some(index) = args.iter().position(|arg| arg == "--mode") {
        match args.get(index + 1).map(String::as_str) {
            Some("run") => false,
            Some("empty") => true,
            _ => panic!("expected --mode run|empty"),
        }
    } else {
        args.iter().any(|arg| arg == "--empty")
    };
    let repetitions =
        if name == "dense-dfa-candidate-stream" && matches!(operation, Operation::IsMatch) {
            128
        } else {
            1
        };
    let mut got = 0;
    for _ in 0..repetitions {
        got = if empty {
            std::hint::black_box(0)
        } else {
            match engine.as_str() {
                "ours" => operation.ours(fixture, std::hint::black_box(&haystack)),
                "regex" => operation.reference(&reference, std::hint::black_box(&haystack)),
                other => panic!("unknown engine `{other}`"),
            }
        };
        std::hint::black_box(got);
    }
    println!("{name}\t{engine}\t{got}");
}
