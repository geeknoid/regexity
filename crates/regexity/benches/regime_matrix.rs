#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use regexity::{Regex, regex};
use regexity_macros_impl::RegexBuilder;

regex!(Literal1, "Q");
regex!(Literal2, "QZ");
regex!(Literal3, "QZX");
regex!(Literal8, "QZXJKVBP");
regex!(ExactSet2, "QZ|JK");
regex!(ExactSet3, "QZ|JK|VB");
regex!(ExactSet4, "QZ|JK|VB|PX");
regex!(ExactSet8, "QZ|JK|VB|PX|WY|GF|CD|RM");
regex!(ExactSet9, "QZ|JK|VB|PX|WY|GF|CD|RM|HT");
regex!(
    ExactSet16,
    "QZ|JK|VB|PX|WY|GF|CD|RM|HT|SN|UL|AO|EI|BK|DV|GX"
);
regex!(PreferenceShadow, "Q|QZ|QZX");
regex!(PoisonedSet, "aQZX|aJKV|aVBP|aPXW");
regex!(InexactSet, "Q[A-Z]|JK[A-Z]");
regex!(Anchored, r"\AQZX\z");
regex!(LineAnchored, "(?m)^QZX");
regex!(ClassRun, "[A-Z]{4}");
regex!(BoundedRun, "[A-Z]{1,4}Z");
regex!(Captured, "(QZX)");
regex!(UnicodeClass, r"\p{Greek}+");
regex!(Boundary, r"\bQZX\b");
// B7: named regression witnesses for the two defects the corpus gate's
// `Done when` calls out by name. Each pins a specific historical failure
// mode rather than a generic shape, so a reintroduction of either is caught
// by the deterministic promoted tier rather than only by chance.
//
// A reintroduced "every position" end-anchor scan: if the reverse-anchored
// walk (P10/`SearchStrategy::ReverseAnchored`) regressed to a forward scan
// that re-tests the anchor at every position instead of searching backward
// from the haystack's own end, this pattern's cost on a long haystack goes
// from O(n) to O(n^2) while `regex`'s stays linear either way.
regex!(EndAnchorRegression, r"[a-z]+_END\z");
// An unbounded captured loop: `(?:a|aa)+x` is `regress_exponential_backtracking.rs`'s
// own motivating shape for catastrophic backtracking; wrapping it in a
// capture group is the COR1-adjacent failure mode (see `analyze.py`'s
// `STACK_OVERFLOW_DETAILS`) where a repeated capture disables the
// atomic/memoized loop optimisation that makes the uncaptured form bounded.
regex!(CapturedAmbiguousLoop, r"^((?:a|aa)+)x");

struct PatternCase {
    name: &'static str,
    pattern: &'static str,
    sample: &'static str,
    ours: fn(&str) -> usize,
    /// B7: whether this cell belongs to the deterministic Gungraun tier that
    /// blocks a merge -- a curated subset where Regexity's specialization
    /// (a direct literal/class scan or a fused reverse-anchored walk) has no
    /// legitimate reason to lose to `regex`'s general engine. Excludes the
    /// deliberately marginal calibration shapes (`preference-shadow`,
    /// `poisoned-set`, `set-inexact`, Unicode and boundary checks) where a
    /// close or occasionally-losing result is expected rather than a defect.
    promoted: bool,
}

const PATTERNS: &[PatternCase] = &[
    PatternCase {
        name: "literal-1",
        pattern: "Q",
        sample: "Q",
        ours: |text| Literal1.count(text),
        promoted: true,
    },
    PatternCase {
        name: "literal-2",
        pattern: "QZ",
        sample: "QZ",
        ours: |text| Literal2.count(text),
        promoted: true,
    },
    PatternCase {
        name: "literal-3",
        pattern: "QZX",
        sample: "QZX",
        ours: |text| Literal3.count(text),
        promoted: true,
    },
    PatternCase {
        name: "literal-8",
        pattern: "QZXJKVBP",
        sample: "QZXJKVBP",
        ours: |text| Literal8.count(text),
        promoted: true,
    },
    PatternCase {
        name: "set-2",
        pattern: "QZ|JK",
        sample: "QZ",
        ours: |text| ExactSet2.count(text),
        promoted: true,
    },
    PatternCase {
        name: "set-3",
        pattern: "QZ|JK|VB",
        sample: "QZ",
        ours: |text| ExactSet3.count(text),
        promoted: true,
    },
    PatternCase {
        name: "set-4",
        pattern: "QZ|JK|VB|PX",
        sample: "QZ",
        ours: |text| ExactSet4.count(text),
        promoted: true,
    },
    PatternCase {
        name: "set-8",
        pattern: "QZ|JK|VB|PX|WY|GF|CD|RM",
        sample: "QZ",
        ours: |text| ExactSet8.count(text),
        promoted: true,
    },
    PatternCase {
        name: "set-9",
        pattern: "QZ|JK|VB|PX|WY|GF|CD|RM|HT",
        sample: "QZ",
        ours: |text| ExactSet9.count(text),
        promoted: true,
    },
    PatternCase {
        name: "set-16",
        pattern: "QZ|JK|VB|PX|WY|GF|CD|RM|HT|SN|UL|AO|EI|BK|DV|GX",
        sample: "QZ",
        ours: |text| ExactSet16.count(text),
        promoted: true,
    },
    PatternCase {
        name: "preference-shadow",
        pattern: "Q|QZ|QZX",
        sample: "QZX",
        ours: |text| PreferenceShadow.count(text),
        promoted: false,
    },
    PatternCase {
        name: "poisoned-set",
        pattern: "aQZX|aJKV|aVBP|aPXW",
        sample: "aQZX",
        ours: |text| PoisonedSet.count(text),
        promoted: false,
    },
    PatternCase {
        name: "set-inexact",
        pattern: "Q[A-Z]|JK[A-Z]",
        sample: "QZ",
        ours: |text| InexactSet.count(text),
        promoted: false,
    },
    PatternCase {
        name: "anchored",
        pattern: r"\AQZX\z",
        sample: "QZX",
        ours: |text| Anchored.count(text),
        promoted: true,
    },
    PatternCase {
        name: "line-anchored",
        pattern: "(?m)^QZX",
        sample: "QZX",
        ours: |text| LineAnchored.count(text),
        promoted: true,
    },
    PatternCase {
        name: "class-run",
        pattern: "[A-Z]{4}",
        sample: "QZXJ",
        ours: |text| ClassRun.count(text),
        promoted: true,
    },
    PatternCase {
        name: "bounded-run",
        pattern: "[A-Z]{1,4}Z",
        sample: "QZXZ",
        ours: |text| BoundedRun.count(text),
        promoted: true,
    },
    PatternCase {
        name: "capture",
        pattern: "(QZX)",
        sample: "QZX",
        ours: |text| Captured.count(text),
        promoted: true,
    },
    PatternCase {
        name: "unicode-class",
        pattern: r"\p{Greek}+",
        sample: "Ω",
        ours: |text| UnicodeClass.count(text),
        promoted: false,
    },
    PatternCase {
        name: "word-boundary",
        pattern: r"\bQZX\b",
        sample: "QZX",
        ours: |text| Boundary.count(text),
        promoted: false,
    },
    // B7's two named regression witnesses (see the `regex!` declarations
    // above for what each one specifically guards against).
    PatternCase {
        name: "end-anchor-regression",
        pattern: r"[a-z]+_END\z",
        sample: "aaaa_END",
        ours: |text| EndAnchorRegression.count(text),
        promoted: true,
    },
    PatternCase {
        name: "captured-ambiguous-loop",
        pattern: r"^((?:a|aa)+)x",
        sample: "aax",
        ours: |text| CapturedAmbiguousLoop.count(text),
        promoted: true,
    },
];

#[derive(Clone, Copy)]
enum HaystackRegime {
    ShortMiss,
    LongMiss,
    ShortDense,
    LongDense,
    LongSparse,
    LongEarly,
    LongLate,
}

impl HaystackRegime {
    const ALL: [Self; 7] = [
        Self::ShortMiss,
        Self::LongMiss,
        Self::ShortDense,
        Self::LongDense,
        Self::LongSparse,
        Self::LongEarly,
        Self::LongLate,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::ShortMiss => "short-miss",
            Self::LongMiss => "long-miss",
            Self::ShortDense => "short-dense",
            Self::LongDense => "long-dense",
            Self::LongSparse => "long-sparse",
            Self::LongEarly => "long-early",
            Self::LongLate => "long-late",
        }
    }

    const fn partition(self) -> &'static str {
        match self {
            Self::ShortMiss | Self::LongMiss | Self::LongDense | Self::LongSparse => "training",
            Self::ShortDense | Self::LongEarly | Self::LongLate => "holdout",
        }
    }

    fn materialize(self, sample: &str) -> String {
        const SHORT: usize = 64;
        const LONG: usize = 64 * 1024;
        match self {
            Self::ShortMiss => "~".repeat(SHORT),
            Self::LongMiss => "~".repeat(LONG),
            Self::ShortDense | Self::LongDense => {
                let size = if matches!(self, Self::ShortDense) {
                    SHORT
                } else {
                    LONG
                };
                let mut text = String::with_capacity(size);
                while text.len() + sample.len() + 1 <= size {
                    text.push_str(sample);
                    text.push('~');
                }
                text
            }
            Self::LongSparse => {
                let mut text = "~".repeat(LONG);
                for at in (1024..LONG.saturating_sub(sample.len())).step_by(4096) {
                    text.replace_range(at..at + sample.len(), sample);
                }
                text
            }
            Self::LongEarly => {
                let mut text = String::with_capacity(LONG);
                text.push_str(sample);
                text.push_str(&"~".repeat(LONG.saturating_sub(sample.len())));
                text
            }
            Self::LongLate => {
                let mut text = "~".repeat(LONG.saturating_sub(sample.len()));
                text.push_str(sample);
                text
            }
        }
    }
}

fn parse_case(name: &str) -> (&'static PatternCase, HaystackRegime) {
    for pattern in PATTERNS {
        for regime in HaystackRegime::ALL {
            if name == format!("{}/{}", pattern.name, regime.name()) {
                return (pattern, regime);
            }
        }
    }
    panic!("unknown matrix cell `{name}`");
}

fn reference(pattern: &str) -> regex::Regex {
    regex::RegexBuilder::new(pattern)
        .unicode(true)
        .build()
        .expect("matrix pattern compiles in regex")
}

fn main() {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--plans") {
        println!(
            "pattern\tbackend\tlowering\tcandidate_density\tverification_cost\t\
             verification_distance\tsetup_cost\tcapture_cost\tanchor_bonus\t\
             direction_penalty\ttotal_score\temitted_functions\tgenerated_units\t\
             descriptor_bytes\tactual_source_bytes\tcomparison_bias\texpected_per_byte\t\
             scan_work\texpected_candidates\tadversarial_candidates\tverifier_work\trestart_work\t\
             automaton_width\texpected_matches\tadversarial_matches\t\
             match_publication_cost\tcapture_publication_cost\toperation_work\t\
             early_termination_credit\tlimit_credit\tdensity_scale\trestart_factor\t\
             sparse_scan_work\tsparse_setup_cost"
        );
        for pattern in PATTERNS {
            let (tokens, facts) = RegexBuilder::new("MatrixPlan", pattern.pattern)
                .build_reporting()
                .expect("matrix plan compiles");
            let plan = facts.plans.count;
            let size = facts.plans.count.size_estimate();
            let score = facts.score;
            let work = facts.operations.count().work;
            // B8: "compare structurally estimated and actually emitted code
            // size for every forced lowering". `size` is the pre-emission
            // structural estimate; `tokens.to_string().len()` is what the
            // compiler actually emitted for this pattern's whole matcher, so
            // `calibrate_plans.py` can gate the estimator's error against it
            // without a second, separate measurement pass.
            let actual_source_bytes = tokens.to_string().len();
            println!(
                "{}\t{:?}\t{:?}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t\
                 {}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                pattern.name,
                plan.backend,
                plan.lowering,
                score.candidate_density,
                score.verification_cost,
                score.verification_distance,
                score.setup_cost,
                score.capture_cost,
                score.anchor_bonus,
                score.direction_penalty,
                score.total,
                size.emitted_functions,
                size.generated_units,
                size.descriptor_bytes,
                actual_source_bytes,
                work.comparison_bias,
                work.expected_per_byte,
                work.scan_work,
                work.expected_candidates,
                work.adversarial_candidates,
                work.verifier_work,
                work.restart_work,
                work.automaton_width,
                work.expected_matches,
                work.adversarial_matches,
                work.match_publication_cost,
                work.capture_publication_cost,
                work.operation_work,
                work.early_termination_credit,
                work.limit_credit,
                work.density_scale,
                work.restart_factor,
                work.sparse_scan_work
                    .map_or(String::new(), |value| value.to_string()),
                work.sparse_setup_cost
                    .map_or(String::new(), |value| value.to_string()),
            );
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--backends") {
        // B8: "every pair of portfolio members has measured crossover cells
        // or a proof that one dominates". This is the *predicted* half of
        // that proof -- every backend the (unforced) analysis attempted for
        // each pattern, with its calibrated score where it was eligible or
        // its structured decline where it was not, and the work equation's
        // complexity bound either way. `calibrate_plans.py` cross-references
        // this against the measured winner in `regime.tsv` to check the
        // model never prefers an unbounded candidate over a bounded one
        // (P12/P14's safety floor) and to report which pairs of backends
        // this pattern set never distinguishes.
        println!("pattern\tbackend\toutcome\tscore\tcomplexity");
        for pattern in PATTERNS {
            let facts = RegexBuilder::new("MatrixPlan", pattern.pattern)
                .codegen_facts()
                .expect("matrix plan compiles");
            for attempt in facts.backends.iter() {
                let (outcome, score) = match attempt.outcome {
                    Ok(score) => ("eligible", score.total),
                    Err(_decline) => ("declined", 0),
                };
                println!(
                    "{}\t{:?}\t{outcome}\t{score}\t{:?}",
                    pattern.name, attempt.backend, attempt.complexity
                );
            }
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--list-promoted") {
        // B7: the deterministic Gungraun tier is a *filter* over `PATTERNS`,
        // not a contiguous slice like training/holdout, so it gets its own
        // branch rather than joining the `match` below.
        for pattern in PATTERNS.iter().filter(|p| p.promoted) {
            for regime in HaystackRegime::ALL {
                println!("{}/{}", pattern.name, regime.name());
            }
        }
        return;
    }
    if args.first().is_some_and(|arg| arg.starts_with("--list")) {
        let partition = match args[0].as_str() {
            "--list" => None,
            "--list-training" => Some("training"),
            "--list-holdout" => Some("holdout"),
            other => panic!("unknown listing mode `{other}`"),
        };
        for pattern in PATTERNS {
            for regime in HaystackRegime::ALL {
                if partition.is_none_or(|partition| partition == regime.partition()) {
                    println!("{}/{}", pattern.name, regime.name());
                }
            }
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--check") {
        let cell = args.get(1).expect("usage: regime_matrix --check <cell>");
        let (pattern, regime) = parse_case(cell);
        let text = regime.materialize(pattern.sample);
        let expected = reference(pattern.pattern).find_iter(&text).count();
        let got = (pattern.ours)(std::hint::black_box(&text));
        assert_eq!(got, expected, "{cell} differs from regex");
        return;
    }
    let cell = args
        .first()
        .expect("usage: regime_matrix <cell> <ours|regex>");
    let engine = args
        .get(1)
        .expect("usage: regime_matrix <cell> <ours|regex>");
    let (pattern, regime) = parse_case(cell);
    let text = regime.materialize(pattern.sample);
    let reference = reference(pattern.pattern);
    let repetitions = args
        .iter()
        .find_map(|arg| arg.strip_prefix("--repeat="))
        .map(|value| {
            value
                .parse::<usize>()
                .expect("repeat count must be a number")
        })
        .unwrap_or(1);
    assert!(repetitions > 0, "repeat count must be positive");
    if args.iter().any(|arg| arg == "--empty") {
        for _ in 0..repetitions {
            std::hint::black_box(&text);
        }
        println!("{cell}\t{engine}\t0");
        return;
    }

    let mut got = 0;
    for _ in 0..repetitions {
        got += match engine.as_str() {
            "ours" => (pattern.ours)(std::hint::black_box(&text)),
            "regex" => reference.find_iter(std::hint::black_box(&text)).count(),
            other => panic!("unknown engine `{other}`"),
        };
    }
    println!("{cell}\t{engine}\t{got}");
}
