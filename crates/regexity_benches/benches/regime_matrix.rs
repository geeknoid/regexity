#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

use std::env;
use std::hint;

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
// These witnesses pin end-anchor scanning and other named complexity regressions.
// Retrying an end anchor at every forward position can turn this long-input case
// from linear to quadratic work; reverse-anchored search must avoid those retries.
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
                while text.len() + sample.len() < size {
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

#[expect(
    clippy::too_many_lines,
    reason = "the attribution entrypoint keeps its fixed workload matrix together"
)]
fn profile_main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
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
        // Record every attempted backend's score or structured decline and complexity bound.
        // `calibrate_plans.py` compares these predictions with `regime.tsv`, checks the bounded
        // work floor, and identifies backend pairs the measured workloads do not distinguish.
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
        let got = (pattern.ours)(hint::black_box(&text));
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
        .map_or(1, |value| {
            value
                .parse::<usize>()
                .expect("repeat count must be a number")
        });
    assert!(repetitions > 0, "repeat count must be positive");
    if args.iter().any(|arg| arg == "--empty") {
        for _ in 0..repetitions {
            hint::black_box(&text);
        }
        println!("{cell}\t{engine}\t0");
        return;
    }

    let mut got = 0;
    for _ in 0..repetitions {
        got += match engine.as_str() {
            "ours" => (pattern.ours)(hint::black_box(&text)),
            "regex" => reference.find_iter(hint::black_box(&text)).count(),
            other => panic!("unknown engine `{other}`"),
        };
    }
    println!("{cell}\t{engine}\t{got}");
}

include!("support/attribution_benchmark.rs");

struct AttributionInput {
    run: fn(&str) -> usize,
    reference_run: fn(&regex::Regex, &str) -> usize,
    reference: regex::Regex,
    text: String,
    repetitions: usize,
}

fn finish_attribution(input: AttributionInput) -> AttributionInput {
    assert_eq!(
        run_attribution(&input),
        run_attribution_competitive(&input),
        "competitive operation disagrees"
    );
    input
}

fn run_attribution(input: &AttributionInput) -> usize {
    (0..input.repetitions)
        .map(|_| (input.run)(hint::black_box(&input.text)))
        .sum()
}

fn run_attribution_competitive(input: &AttributionInput) -> usize {
    (0..input.repetitions)
        .map(|_| (input.reference_run)(&input.reference, hint::black_box(&input.text)))
        .sum()
}

fn prepare_attribution(index: usize, regime: usize) -> AttributionInput {
    let case = &PATTERNS[index];
    finish_attribution(AttributionInput {
        run: case.ours,
        reference_run: |reference, text| reference.find_iter(text).count(),
        reference: reference(case.pattern),
        text: HaystackRegime::ALL[regime].materialize(case.sample),
        repetitions: 1,
    })
}

paired_attribution_benchmarks!("regime_matrix", "count", AttributionInput, prepare_attribution, run_attribution, run_attribution_competitive;
    literal_1_short_miss, literal_1_short_miss_competitive => (0; 0usize, 0usize);
    literal_1_long_miss, literal_1_long_miss_competitive => (1; 0usize, 1usize);
    literal_1_short_dense, literal_1_short_dense_competitive => (2; 0usize, 2usize);
    literal_1_long_dense, literal_1_long_dense_competitive => (3; 0usize, 3usize);
    literal_1_long_sparse, literal_1_long_sparse_competitive => (4; 0usize, 4usize);
    literal_1_long_early, literal_1_long_early_competitive => (5; 0usize, 5usize);
    literal_1_long_late, literal_1_long_late_competitive => (6; 0usize, 6usize);
    literal_2_short_miss, literal_2_short_miss_competitive => (7; 1usize, 0usize);
    literal_2_long_miss, literal_2_long_miss_competitive => (8; 1usize, 1usize);
    literal_2_short_dense, literal_2_short_dense_competitive => (9; 1usize, 2usize);
    literal_2_long_dense, literal_2_long_dense_competitive => (10; 1usize, 3usize);
    literal_2_long_sparse, literal_2_long_sparse_competitive => (11; 1usize, 4usize);
    literal_2_long_early, literal_2_long_early_competitive => (12; 1usize, 5usize);
    literal_2_long_late, literal_2_long_late_competitive => (13; 1usize, 6usize);
    literal_3_short_miss, literal_3_short_miss_competitive => (14; 2usize, 0usize);
    literal_3_long_miss, literal_3_long_miss_competitive => (15; 2usize, 1usize);
    literal_3_short_dense, literal_3_short_dense_competitive => (16; 2usize, 2usize);
    literal_3_long_dense, literal_3_long_dense_competitive => (17; 2usize, 3usize);
    literal_3_long_sparse, literal_3_long_sparse_competitive => (18; 2usize, 4usize);
    literal_3_long_early, literal_3_long_early_competitive => (19; 2usize, 5usize);
    literal_3_long_late, literal_3_long_late_competitive => (20; 2usize, 6usize);
    literal_8_short_miss, literal_8_short_miss_competitive => (21; 3usize, 0usize);
    literal_8_long_miss, literal_8_long_miss_competitive => (22; 3usize, 1usize);
    literal_8_short_dense, literal_8_short_dense_competitive => (23; 3usize, 2usize);
    literal_8_long_dense, literal_8_long_dense_competitive => (24; 3usize, 3usize);
    literal_8_long_sparse, literal_8_long_sparse_competitive => (25; 3usize, 4usize);
    literal_8_long_early, literal_8_long_early_competitive => (26; 3usize, 5usize);
    literal_8_long_late, literal_8_long_late_competitive => (27; 3usize, 6usize);
    set_2_short_miss, set_2_short_miss_competitive => (28; 4usize, 0usize);
    set_2_long_miss, set_2_long_miss_competitive => (29; 4usize, 1usize);
    set_2_short_dense, set_2_short_dense_competitive => (30; 4usize, 2usize);
    set_2_long_dense, set_2_long_dense_competitive => (31; 4usize, 3usize);
    set_2_long_sparse, set_2_long_sparse_competitive => (32; 4usize, 4usize);
    set_2_long_early, set_2_long_early_competitive => (33; 4usize, 5usize);
    set_2_long_late, set_2_long_late_competitive => (34; 4usize, 6usize);
    set_3_short_miss, set_3_short_miss_competitive => (35; 5usize, 0usize);
    set_3_long_miss, set_3_long_miss_competitive => (36; 5usize, 1usize);
    set_3_short_dense, set_3_short_dense_competitive => (37; 5usize, 2usize);
    set_3_long_dense, set_3_long_dense_competitive => (38; 5usize, 3usize);
    set_3_long_sparse, set_3_long_sparse_competitive => (39; 5usize, 4usize);
    set_3_long_early, set_3_long_early_competitive => (40; 5usize, 5usize);
    set_3_long_late, set_3_long_late_competitive => (41; 5usize, 6usize);
    set_4_short_miss, set_4_short_miss_competitive => (42; 6usize, 0usize);
    set_4_long_miss, set_4_long_miss_competitive => (43; 6usize, 1usize);
    set_4_short_dense, set_4_short_dense_competitive => (44; 6usize, 2usize);
    set_4_long_dense, set_4_long_dense_competitive => (45; 6usize, 3usize);
    set_4_long_sparse, set_4_long_sparse_competitive => (46; 6usize, 4usize);
    set_4_long_early, set_4_long_early_competitive => (47; 6usize, 5usize);
    set_4_long_late, set_4_long_late_competitive => (48; 6usize, 6usize);
    set_8_short_miss, set_8_short_miss_competitive => (49; 7usize, 0usize);
    set_8_long_miss, set_8_long_miss_competitive => (50; 7usize, 1usize);
    set_8_short_dense, set_8_short_dense_competitive => (51; 7usize, 2usize);
    set_8_long_dense, set_8_long_dense_competitive => (52; 7usize, 3usize);
    set_8_long_sparse, set_8_long_sparse_competitive => (53; 7usize, 4usize);
    set_8_long_early, set_8_long_early_competitive => (54; 7usize, 5usize);
    set_8_long_late, set_8_long_late_competitive => (55; 7usize, 6usize);
    set_9_short_miss, set_9_short_miss_competitive => (56; 8usize, 0usize);
    set_9_long_miss, set_9_long_miss_competitive => (57; 8usize, 1usize);
    set_9_short_dense, set_9_short_dense_competitive => (58; 8usize, 2usize);
    set_9_long_dense, set_9_long_dense_competitive => (59; 8usize, 3usize);
    set_9_long_sparse, set_9_long_sparse_competitive => (60; 8usize, 4usize);
    set_9_long_early, set_9_long_early_competitive => (61; 8usize, 5usize);
    set_9_long_late, set_9_long_late_competitive => (62; 8usize, 6usize);
    set_16_short_miss, set_16_short_miss_competitive => (63; 9usize, 0usize);
    set_16_long_miss, set_16_long_miss_competitive => (64; 9usize, 1usize);
    set_16_short_dense, set_16_short_dense_competitive => (65; 9usize, 2usize);
    set_16_long_dense, set_16_long_dense_competitive => (66; 9usize, 3usize);
    set_16_long_sparse, set_16_long_sparse_competitive => (67; 9usize, 4usize);
    set_16_long_early, set_16_long_early_competitive => (68; 9usize, 5usize);
    set_16_long_late, set_16_long_late_competitive => (69; 9usize, 6usize);
    preference_shadow_short_miss, preference_shadow_short_miss_competitive => (70; 10usize, 0usize);
    preference_shadow_long_miss, preference_shadow_long_miss_competitive => (71; 10usize, 1usize);
    preference_shadow_short_dense, preference_shadow_short_dense_competitive => (72; 10usize, 2usize);
    preference_shadow_long_dense, preference_shadow_long_dense_competitive => (73; 10usize, 3usize);
    preference_shadow_long_sparse, preference_shadow_long_sparse_competitive => (74; 10usize, 4usize);
    preference_shadow_long_early, preference_shadow_long_early_competitive => (75; 10usize, 5usize);
    preference_shadow_long_late, preference_shadow_long_late_competitive => (76; 10usize, 6usize);
    poisoned_set_short_miss, poisoned_set_short_miss_competitive => (77; 11usize, 0usize);
    poisoned_set_long_miss, poisoned_set_long_miss_competitive => (78; 11usize, 1usize);
    poisoned_set_short_dense, poisoned_set_short_dense_competitive => (79; 11usize, 2usize);
    poisoned_set_long_dense, poisoned_set_long_dense_competitive => (80; 11usize, 3usize);
    poisoned_set_long_sparse, poisoned_set_long_sparse_competitive => (81; 11usize, 4usize);
    poisoned_set_long_early, poisoned_set_long_early_competitive => (82; 11usize, 5usize);
    poisoned_set_long_late, poisoned_set_long_late_competitive => (83; 11usize, 6usize);
    set_inexact_short_miss, set_inexact_short_miss_competitive => (84; 12usize, 0usize);
    set_inexact_long_miss, set_inexact_long_miss_competitive => (85; 12usize, 1usize);
    set_inexact_short_dense, set_inexact_short_dense_competitive => (86; 12usize, 2usize);
    set_inexact_long_dense, set_inexact_long_dense_competitive => (87; 12usize, 3usize);
    set_inexact_long_sparse, set_inexact_long_sparse_competitive => (88; 12usize, 4usize);
    set_inexact_long_early, set_inexact_long_early_competitive => (89; 12usize, 5usize);
    set_inexact_long_late, set_inexact_long_late_competitive => (90; 12usize, 6usize);
    anchored_short_miss, anchored_short_miss_competitive => (91; 13usize, 0usize);
    anchored_long_miss, anchored_long_miss_competitive => (92; 13usize, 1usize);
    anchored_short_dense, anchored_short_dense_competitive => (93; 13usize, 2usize);
    anchored_long_dense, anchored_long_dense_competitive => (94; 13usize, 3usize);
    anchored_long_sparse, anchored_long_sparse_competitive => (95; 13usize, 4usize);
    anchored_long_early, anchored_long_early_competitive => (96; 13usize, 5usize);
    anchored_long_late, anchored_long_late_competitive => (97; 13usize, 6usize);
    line_anchored_short_miss, line_anchored_short_miss_competitive => (98; 14usize, 0usize);
    line_anchored_long_miss, line_anchored_long_miss_competitive => (99; 14usize, 1usize);
    line_anchored_short_dense, line_anchored_short_dense_competitive => (100; 14usize, 2usize);
    line_anchored_long_dense, line_anchored_long_dense_competitive => (101; 14usize, 3usize);
    line_anchored_long_sparse, line_anchored_long_sparse_competitive => (102; 14usize, 4usize);
    line_anchored_long_early, line_anchored_long_early_competitive => (103; 14usize, 5usize);
    line_anchored_long_late, line_anchored_long_late_competitive => (104; 14usize, 6usize);
    class_run_short_miss, class_run_short_miss_competitive => (105; 15usize, 0usize);
    class_run_long_miss, class_run_long_miss_competitive => (106; 15usize, 1usize);
    class_run_short_dense, class_run_short_dense_competitive => (107; 15usize, 2usize);
    class_run_long_dense, class_run_long_dense_competitive => (108; 15usize, 3usize);
    class_run_long_sparse, class_run_long_sparse_competitive => (109; 15usize, 4usize);
    class_run_long_early, class_run_long_early_competitive => (110; 15usize, 5usize);
    class_run_long_late, class_run_long_late_competitive => (111; 15usize, 6usize);
    bounded_run_short_miss, bounded_run_short_miss_competitive => (112; 16usize, 0usize);
    bounded_run_long_miss, bounded_run_long_miss_competitive => (113; 16usize, 1usize);
    bounded_run_short_dense, bounded_run_short_dense_competitive => (114; 16usize, 2usize);
    bounded_run_long_dense, bounded_run_long_dense_competitive => (115; 16usize, 3usize);
    bounded_run_long_sparse, bounded_run_long_sparse_competitive => (116; 16usize, 4usize);
    bounded_run_long_early, bounded_run_long_early_competitive => (117; 16usize, 5usize);
    bounded_run_long_late, bounded_run_long_late_competitive => (118; 16usize, 6usize);
    capture_short_miss, capture_short_miss_competitive => (119; 17usize, 0usize);
    capture_long_miss, capture_long_miss_competitive => (120; 17usize, 1usize);
    capture_short_dense, capture_short_dense_competitive => (121; 17usize, 2usize);
    capture_long_dense, capture_long_dense_competitive => (122; 17usize, 3usize);
    capture_long_sparse, capture_long_sparse_competitive => (123; 17usize, 4usize);
    capture_long_early, capture_long_early_competitive => (124; 17usize, 5usize);
    capture_long_late, capture_long_late_competitive => (125; 17usize, 6usize);
    unicode_class_short_miss, unicode_class_short_miss_competitive => (126; 18usize, 0usize);
    unicode_class_long_miss, unicode_class_long_miss_competitive => (127; 18usize, 1usize);
    unicode_class_short_dense, unicode_class_short_dense_competitive => (128; 18usize, 2usize);
    unicode_class_long_dense, unicode_class_long_dense_competitive => (129; 18usize, 3usize);
    unicode_class_long_sparse, unicode_class_long_sparse_competitive => (130; 18usize, 4usize);
    unicode_class_long_early, unicode_class_long_early_competitive => (131; 18usize, 5usize);
    unicode_class_long_late, unicode_class_long_late_competitive => (132; 18usize, 6usize);
    word_boundary_short_miss, word_boundary_short_miss_competitive => (133; 19usize, 0usize);
    word_boundary_long_miss, word_boundary_long_miss_competitive => (134; 19usize, 1usize);
    word_boundary_short_dense, word_boundary_short_dense_competitive => (135; 19usize, 2usize);
    word_boundary_long_dense, word_boundary_long_dense_competitive => (136; 19usize, 3usize);
    word_boundary_long_sparse, word_boundary_long_sparse_competitive => (137; 19usize, 4usize);
    word_boundary_long_early, word_boundary_long_early_competitive => (138; 19usize, 5usize);
    word_boundary_long_late, word_boundary_long_late_competitive => (139; 19usize, 6usize);
    end_anchor_regression_short_miss, end_anchor_regression_short_miss_competitive => (140; 20usize, 0usize);
    end_anchor_regression_long_miss, end_anchor_regression_long_miss_competitive => (141; 20usize, 1usize);
    end_anchor_regression_short_dense, end_anchor_regression_short_dense_competitive => (142; 20usize, 2usize);
    end_anchor_regression_long_dense, end_anchor_regression_long_dense_competitive => (143; 20usize, 3usize);
    end_anchor_regression_long_sparse, end_anchor_regression_long_sparse_competitive => (144; 20usize, 4usize);
    end_anchor_regression_long_early, end_anchor_regression_long_early_competitive => (145; 20usize, 5usize);
    end_anchor_regression_long_late, end_anchor_regression_long_late_competitive => (146; 20usize, 6usize);
    captured_ambiguous_loop_short_miss, captured_ambiguous_loop_short_miss_competitive => (147; 21usize, 0usize);
    captured_ambiguous_loop_long_miss, captured_ambiguous_loop_long_miss_competitive => (148; 21usize, 1usize);
    captured_ambiguous_loop_short_dense, captured_ambiguous_loop_short_dense_competitive => (149; 21usize, 2usize);
    captured_ambiguous_loop_long_dense, captured_ambiguous_loop_long_dense_competitive => (150; 21usize, 3usize);
    captured_ambiguous_loop_long_sparse, captured_ambiguous_loop_long_sparse_competitive => (151; 21usize, 4usize);
    captured_ambiguous_loop_long_early, captured_ambiguous_loop_long_early_competitive => (152; 21usize, 5usize);
    captured_ambiguous_loop_long_late, captured_ambiguous_loop_long_late_competitive => (153; 21usize, 6usize);
);
