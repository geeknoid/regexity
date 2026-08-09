#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "benchmark harness"
)]

//! B9: attribute the generated-code advantage against equivalent data-driven
//! engines.
//!
//! `PlanBackend::OnePass`'s own doc comment names the mechanism this bench
//! measures: below the state and emitted-code-unit ceilings in
//! `emit/onepass.rs`, a captured program is emitted as a direct
//! `match`/branch walk over byte ranges; above either ceiling, the same
//! eligibility analysis instead packs the states into the same kind of static
//! tables the NFA/Pike-VM emitter uses. Both forms publish identical captures
//! for identical semantics, so this bench holds the pattern *family* fixed (an
//! anchored increasing run of single-character capture groups) and grows only
//! the machine and its capture-write footprint, crossing the threshold within
//! one sweep.
//!
//! Every matcher here is declared with `force_backend = OnePass`, and the
//! `--plans` route asserts `CodegenFacts::backends::chosen` really is
//! `OnePass` before it records a form. B9 asks for exactly that ("use the P7
//! forcing interface for both Regexity forms so the comparison cannot
//! silently select a different backend"). One-pass now has an ordinary
//! candidate route too, but forcing remains the attribution control: a cost
//! calibration change cannot silently substitute another backend. The
//! direct/table choice stays internal, which is why the form is read from the
//! generated source rather than forced too.

use std::env;
use std::hint;

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

const ITERATIONS: usize = 1024;

regex!(Groups2, r"\A(a)(b)", force_backend = OnePass);
regex!(Groups4, r"\A(a)(b)(c)(d)", force_backend = OnePass);
regex!(
    Groups8,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
    force_backend = OnePass
);
regex!(
    Groups12,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)",
    force_backend = OnePass
);
regex!(
    Groups20,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)",
    force_backend = OnePass
);
regex!(
    Groups28,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)(a)(b)",
    force_backend = OnePass
);
regex!(
    Groups40,
    r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)\
     (a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)",
    force_backend = OnePass
);

struct Case {
    groups: usize,
    pattern: &'static str,
    haystack: &'static str,
    run: fn(&str) -> bool,
}

const CASES: &[Case] = &[
    Case {
        groups: 2,
        pattern: r"\A(a)(b)",
        haystack: "ab",
        run: |s| Groups2.captures(s).is_some(),
    },
    Case {
        groups: 4,
        pattern: r"\A(a)(b)(c)(d)",
        haystack: "abcd",
        run: |s| Groups4.captures(s).is_some(),
    },
    Case {
        groups: 8,
        pattern: r"\A(a)(b)(c)(d)(e)(f)(g)(h)",
        haystack: "abcdefgh",
        run: |s| Groups8.captures(s).is_some(),
    },
    Case {
        groups: 12,
        pattern: r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)",
        haystack: "abcdefghijkl",
        run: |s| Groups12.captures(s).is_some(),
    },
    Case {
        groups: 20,
        pattern: r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)",
        haystack: "abcdefghijklmnopqrst",
        run: |s| Groups20.captures(s).is_some(),
    },
    Case {
        groups: 28,
        pattern: r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)(a)(b)",
        haystack: "abcdefghijklmnopqrstuvwxyzab",
        run: |s| Groups28.captures(s).is_some(),
    },
    Case {
        groups: 40,
        pattern: r"\A(a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)(o)(p)(q)(r)(s)(t)(u)(v)(w)(x)(y)(z)\
                  (a)(b)(c)(d)(e)(f)(g)(h)(i)(j)(k)(l)(m)(n)",
        haystack: "abcdefghijklmnopqrstuvwxyzabcdefghijklmn",
        run: |s| Groups40.captures(s).is_some(),
    },
];

fn find_case(groups: usize) -> &'static Case {
    CASES
        .iter()
        .find(|c| c.groups == groups)
        .unwrap_or_else(|| panic!("no CASES entry for {groups} groups"))
}

fn reference(pattern: &str) -> regex::Regex {
    regex::Regex::new(pattern).expect("attribution pattern compiles in regex")
}

fn profile_main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    if args.first().is_some_and(|arg| arg == "--plans") {
        // `CodegenFacts` does not expose direct versus packed OnePass code shape.
        // Inspect generated source: only the packed form emits `onepass_find` or `OnePassTables`.
        println!("groups\tform\tsource_bytes");
        for case in CASES {
            let (tokens, facts) = RegexBuilder::new(format!("Plan{}", case.groups), case.pattern)
                .force_backend(PlanBackend::OnePass)
                .build_reporting()
                .expect("attribution pattern compiles");
            // Forcing an ineligible backend falls back to the unforced
            // decision rather than failing the build, so only `chosen` proves
            // the one-pass engine is what these numbers describe. The
            // `regex!` declarations above force the same backend for the same
            // patterns, so this also stands for the code that is measured.
            assert_eq!(
                facts.backends.chosen,
                PlanBackend::OnePass,
                "{} did not compile through the one-pass backend; \
                 every number this bench reports would be attributed to the wrong engine",
                case.pattern
            );
            let source = tokens.to_string();
            let form = if source.contains("OnePassTables") {
                "table"
            } else {
                // The direct walk's own `unreachable!` arm, which the packed
                // form never emits; asserted rather than assumed so a third
                // lowering (or a fallback that slipped past the check above)
                // cannot be silently labelled "direct".
                assert!(
                    source.contains("one-pass program has no such state"),
                    "{} emitted neither one-pass lowering",
                    case.pattern
                );
                "direct"
            };
            println!("{}\t{form}\t{}", case.groups, source.len());
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--list") {
        for case in CASES {
            println!("{}", case.groups);
        }
        return;
    }
    if args.first().is_some_and(|arg| arg == "--iterations") {
        println!("{ITERATIONS}");
        return;
    }
    if args.first().is_some_and(|arg| arg == "--check") {
        let groups: usize = args[1].parse().expect("usage: --check <groups>");
        let case = find_case(groups);
        let expected = reference(case.pattern).captures(case.haystack).is_some();
        let got = (case.run)(hint::black_box(case.haystack));
        assert_eq!(got, expected, "{groups} groups differs from regex");
        return;
    }
    let groups: usize = args
        .first()
        .expect("usage: backend_attribution <groups> <ours|regex> [--empty]")
        .parse()
        .expect("<groups> must be an integer");
    let engine = args.get(1).expect("usage: ... <ours|regex>");
    let case = find_case(groups);
    // Each single-character capture group matches exactly one byte and the
    // leading `\A` fixes the only start, so this is capture publication rather
    // than an unanchored candidate scan. Calling `captures` makes the
    // operation's semantic requirement observable instead of relying on an
    // optimizer to retain writes an `is_match` caller never reads.
    let text = case.haystack;
    let reference = reference(case.pattern);
    if args.get(2).is_some_and(|arg| arg == "--empty") {
        // Mirrors `regime_matrix.rs`'s own `--empty` convention: build the
        // `regex` reference unconditionally, even when isolating `ours`, so
        // the same baseline is subtracted from both engines' measurements.
        // `ours`'s own compilation happened at build time and costs nothing
        // here; `regex`'s costs exactly this.
        println!("{} {}", text.len(), reference.as_str().len());
        return;
    }
    let got: usize = match engine.as_str() {
        "ours" => (0..ITERATIONS)
            .map(|_| usize::from((case.run)(hint::black_box(text))))
            .sum(),
        "regex" => (0..ITERATIONS)
            .map(|_| usize::from(reference.captures(hint::black_box(text)).is_some()))
            .sum(),
        other => panic!("unknown engine `{other}`"),
    };
    println!("{groups}\t{engine}\t{got}");
}

include!("support/attribution_benchmark.rs");

struct AttributionInput {
    case: &'static Case,
    reference: regex::Regex,
}
fn prepare_attribution(index: usize) -> AttributionInput {
    let case = &CASES[index];
    let reference = reference(case.pattern);
    assert_eq!(
        (case.run)(case.haystack),
        reference.captures(case.haystack).is_some()
    );
    AttributionInput { case, reference }
}
fn run_attribution(input: &AttributionInput) -> usize {
    (0..ITERATIONS)
        .map(|_| usize::from((input.case.run)(hint::black_box(input.case.haystack))))
        .sum()
}
fn run_attribution_competitive(input: &AttributionInput) -> usize {
    (0..ITERATIONS)
        .map(|_| {
            usize::from(
                input
                    .reference
                    .captures(hint::black_box(input.case.haystack))
                    .is_some(),
            )
        })
        .sum()
}

paired_attribution_benchmarks!("backend_attribution", "captures", AttributionInput, prepare_attribution, run_attribution, run_attribution_competitive;
    captures_2_groups, captures_2_groups_competitive => (0; 0usize);
    captures_4_groups, captures_4_groups_competitive => (1; 1usize);
    captures_8_groups, captures_8_groups_competitive => (2; 2usize);
    captures_12_groups, captures_12_groups_competitive => (3; 3usize);
    captures_20_groups, captures_20_groups_competitive => (4; 4usize);
    captures_28_groups, captures_28_groups_competitive => (5; 5usize);
    captures_40_groups, captures_40_groups_competitive => (6; 6usize);
);
