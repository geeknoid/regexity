//! T1: force every eligible backend through the differential oracle.
//!
//! `tests/execution_plan.rs` (in `regexity_macros_impl`) pins the *shape* of
//! `RegexBuilder::force_backend`'s reporting -- which backend was chosen, which
//! were attempted, and why a decline was a decline. What it explicitly leaves
//! outstanding is the differential-oracle side: forcing every eligible
//! backend/operation pair through `regex` and asserting the answers agree. This
//! is that side.
//!
//! [`regexity_fuzz_tests::BACKEND_FORCE_CASES`] is a curated pool -- not the random
//! one the rest of this crate draws from -- because the property under test is
//! "every backend `RegexBuilder::force_backend` can pin was genuinely
//! exercised", and a random draw cannot guarantee it reaches every one of them.
//! `build.rs` already confirmed, per case, that `CodegenFacts::backends::chosen`
//! actually equals the requested backend before emitting it (forcing an
//! ineligible backend gracefully falls back to the unforced decision rather
//! than failing the build, so a naive pool would silently test the *wrong*
//! backend under a misleading name); what remains is comparing what each
//! forced backend actually computes against the semantic oracle across the
//! full [`regexity_fuzz_tests::Snap`] surface -- spans, captures, replacement, split
//! and empty-match advancement together, not spans alone.

#![allow(missing_docs, clippy::panic, clippy::unwrap_used, reason = "test code")]

use std::collections::HashSet;

use regexity_fuzz_tests::{
    BACKEND_FORCE_CASES, BYTE_BACKEND_FORCE_CASES, Case, Checked, FULL_BACKEND_FORCE_CASES, Snap,
    check_backend_force, check_backend_force_to, check_byte_backend_force,
};
use std::iter;

/// Haystacks chosen to reach every field in `Snap`, not just `is_match`: an
/// empty string (empty-match advancement), a haystack with no match (`find`
/// returns `None`), one with exactly one match, and one with several
/// (`find_iter`, `replace` vs `replace_all` vs `replacen2`, `split` vs
/// `splitn3`).
const HAYSTACKS: &[&str] = &[
    "",
    "xxxxxxxxxx",
    "needle",
    "aaabbbc",
    "aabbccxyz",
    "123-4567",
    "abcabcabc",
    "fooBARfoo",
    "ΑΒΓαβγ",
    "abxyzabxyz",
    // Reach the end-anchored shapes: hits for `([a-z]+)-([0-9]+)\z`, for
    // `(a|ab)(b*)\z` whose two branches overlap, for the named-group case, for
    // the wide alternation that takes the cached reverse driver, and for the
    // bounded class run that takes the eager mirrored table.
    "abc-1234",
    "aabb",
    "word=42",
    "alphabeta",
    "abcdefghijklmnopqrstxq",
    // Curated regression shapes: class-first alternatives, empty assignment
    // tails, repeated prose, multiple markers, and closed/unclosed quotes.
    "123 fooabc 456",
    "key= other=val empty=",
    "the quick and brown for fox and the hound",
    "##one @@two ::three ##",
    r#""closed" "unclosed 'single"#,
];

/// Every forceable backend was genuinely exercised by at least one case.
///
/// `build.rs` already asserts this at build time (`backend_force_pool`'s own
/// coverage check), which is what keeps the pool from silently losing an arm
/// as the generator or the patterns above drift. This is the redundant runtime
/// witness: if it and the build-time assertion ever disagree, the pool's
/// invariant itself has a bug, which is worth knowing separately from a build
/// failure that could be dismissed as unrelated.
#[test]
fn every_forceable_backend_is_represented() {
    assert!(
        !BACKEND_FORCE_CASES.is_empty(),
        "the backend-forcing pool compiled no cases at all"
    );
    let mut seen = HashSet::new();
    for case in BACKEND_FORCE_CASES {
        if let Some(backend) = case.forced_backend {
            seen.insert(backend);
        } else {
            panic!(
                "{:?} is in BACKEND_FORCE_CASES without a forced_backend",
                case.pattern
            );
        }
    }
    for backend in ["Cps", "Dfa", "Nfa", "OnePass", "Reverse", "LazyDfa"] {
        assert!(
            seen.contains(backend),
            "no case in BACKEND_FORCE_CASES genuinely forced {backend}"
        );
    }
}

/// Every forced case agrees with the `regex` oracle on every probe haystack.
///
/// This is the differential-oracle side T1 asks for: each case's `eval` ran
/// through a *specific*, confirmed-genuine backend selection (`Dfa`, `Nfa`,
/// `OnePass`, `Reverse`, `LazyDfa` or the `Cps` floor), so a mismatch here
/// names that backend rather than "regexity" undifferentiated -- exactly the
/// resolution ordinary semantic tests (which only ever see the planner's own
/// winner) cannot offer.
#[test]
fn every_forced_backend_matches_the_regex_oracle() {
    let mut compared = 0usize;
    let mut declined = 0usize;
    let mut failures = Vec::new();

    for case in BACKEND_FORCE_CASES {
        for haystack in HAYSTACKS {
            match check_backend_force(case, haystack) {
                Ok(Checked::Compared) => compared += 1,
                Ok(Checked::Declined) => declined += 1,
                Ok(Checked::Excluded(_)) => {}
                Err(report) => failures.push(report),
            }
        }
    }

    assert!(
        failures.is_empty(),
        "{} forced-backend/oracle mismatches:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
    // Every curated pattern is drawn from the `regex`-crate-compatible subset
    // (no backreferences or lookaround reach `Cps` in this pool other than
    // the two patterns that exist specifically to prove `Cps` still runs a
    // construct no other backend can), so an oracle decline on more than a
    // couple of cases means the pool drifted onto a shape `regex` cannot
    // express, and the coverage this test provides silently narrowed.
    assert!(
        declined <= HAYSTACKS.len() * 2,
        "{declined} probes found no usable `regex` oracle; the curated pool may have \
         drifted outside the `regex`-crate-compatible subset (compared: {compared})"
    );
    assert!(
        compared > 0,
        "no probe was ever compared against the oracle"
    );
}

/// The specific bug classes T1 names: greediness, branch priority, capture
/// layout and empty-match advancement, each forced through a backend other
/// than the unforced default.
///
/// These are anchors rather than the detector -- `every_forced_backend_matches_the_regex_oracle`
/// is the detector, running every case in the pool. This pins that the pool
/// actually *contains* a case for each named class, the way `mirror.rs`'s
/// `the_reported_shapes_are_covered` anchors its own pool-wide property. If a
/// future change to `BACKEND_FORCE_PATTERNS` drops the last case that exercises
/// one of these shapes, this fails even though the pool-wide test above could
/// stay green on a smaller, less diagnostic pool.
#[test]
fn the_named_bug_classes_are_each_covered_by_a_forced_case() {
    let has = |predicate: fn(&Case) -> bool| BACKEND_FORCE_CASES.iter().any(&predicate);

    // Greediness: a lazy quantifier forced through a capture-free backend.
    assert!(
        has(|c| c.pattern == "a+?b" && matches!(c.forced_backend, Some("Dfa" | "Nfa" | "LazyDfa"))),
        "no capture-free backend forces the lazy-quantifier case"
    );
    // Branch priority: leftmost-alternative preference between overlapping
    // alternatives.
    assert!(
        has(|c| c.pattern == "a|ab"),
        "no case exercises alternation branch priority"
    );
    // Capture layout: nested and nonadjacent capturing groups.
    assert!(
        has(|c| c.pattern == "(a+)(b+)c" || c.pattern == "((a+)(b+))c"),
        "no case exercises multi-group capture layout"
    );
    // Ambiguous captures must reach the bounded tagged Pike backend, not one-pass.
    assert!(
        has(|c| c.pattern == "(a|ab)(c|bc)" && c.forced_backend == Some("Nfa")),
        "no case forces the tagged Pike walk on an ambiguous captured pattern"
    );
    // End-anchored captures require forward confirmation after the backward walk.
    assert!(
        has(
            |c| matches!(c.pattern, r"([a-z]+)-([0-9]+)\z" | r"(a|ab)(b*)\z")
                && c.forced_backend == Some("Reverse")
        ),
        "no case forces the reverse walk on an end-anchored captured pattern"
    );
    // Empty-match advancement: a nullable star.
    assert!(
        has(|c| c.pattern == "a*"),
        "no case exercises `a*`'s empty matches"
    );
    // Regression shapes: class-first alternatives, empty assignment tails,
    // repeated prose, multiple markers, and unclosed quotes.
    for (label, pattern) in [
        ("class-first alternatives", r"[0-9]+|foo[a-z]+"),
        ("empty assignment tails", r"([a-z]+)=([a-z]*)"),
        ("repeated prose", r"\b(?:the|and|for)\s+\w+"),
        ("multiple markers", r"(?:##|@@|::)[a-z0-9_]+"),
        ("unclosed quotes", r#""[^"]*"|'[^']*'"#),
    ] {
        assert!(
            BACKEND_FORCE_CASES.iter().any(|c| c.pattern == pattern),
            "no forced case covers {label} ({pattern:?})"
        );
    }
}

#[test]
fn full_generated_corpus_forces_all_eligible_backends_against_regex() {
    assert!(
        !FULL_BACKEND_FORCE_CASES.is_empty(),
        "FULL_BACKEND_FORCE_CASES compiled no forced cases"
    );
    let mut backends = HashSet::new();
    let mut compared = 0usize;
    let mut failures = Vec::new();
    let probes = [
        "",
        "a",
        "aaabbb",
        "key= val=",
        "##tag @@tag",
        "\"unclosed",
        "ΑΒΓαβγ",
    ];
    for case in FULL_BACKEND_FORCE_CASES {
        backends.insert(
            case.forced_backend
                .expect("FULL_BACKEND_FORCE_CASES entries always record forced_backend"),
        );
        for haystack in probes {
            match check_backend_force(case, haystack) {
                Ok(Checked::Compared) => compared += 1,
                Ok(Checked::Declined | Checked::Excluded(_)) => {}
                Err(report) => failures.push(report),
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} full-corpus forced-backend/regex mismatches:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
    for required in ["Cps", "Nfa", "OnePass", "LazyDfa"] {
        assert!(
            backends.contains(required),
            "FULL_BACKEND_FORCE_CASES never exercised {required}; saw {backends:?}"
        );
    }
    assert!(compared > 0, "no full-corpus forced probe was compared");
}

#[test]
fn byte_forced_backends_handle_invalid_utf8_against_regex_bytes() {
    assert!(
        !BYTE_BACKEND_FORCE_CASES.is_empty(),
        "BYTE_BACKEND_FORCE_CASES compiled no forced byte cases"
    );
    let mut backends = HashSet::new();
    let mut compared = 0usize;
    let mut failures = Vec::new();
    let probes: &[&[u8]] = &[
        b"",
        b"abc123",
        &[0xff, 0xfe, b'a', 0x80, b'b', 0xc0, 0xaf],
        &[0x80, 0x81, 0xfe, 0xff],
        b"a\xffb\x80c",
    ];
    for case in BYTE_BACKEND_FORCE_CASES {
        backends.insert(
            case.forced_backend
                .expect("BYTE_BACKEND_FORCE_CASES entries always record forced_backend"),
        );
        for haystack in probes {
            match check_byte_backend_force(case, haystack) {
                Ok(Checked::Compared) => compared += 1,
                Ok(Checked::Declined | Checked::Excluded(_)) => {}
                Err(report) => failures.push(report),
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} forced byte-backend/regex::bytes mismatches:\n\n{}",
        failures.len(),
        failures.join("\n\n")
    );
    for required in ["Cps", "Nfa"] {
        assert!(
            backends.contains(required),
            "BYTE_BACKEND_FORCE_CASES never exercised {required}; saw {backends:?}"
        );
    }
    assert!(compared > 0, "no forced byte probe was compared");
}

const DISPATCH_LENGTHS: &[usize] = &[255, 256, 257, 4095, 4096, 4097, 65535, 65536, 65537];

/// Keep candidates a bounded distance apart: full Snap searches from *every*
/// origin, so a linear engine on a sparse long fixture can still make this
/// harness quadratic. These patterns have bounded validation on these inputs.
fn boundary_haystack(len: usize, unit: &str, tail: &str) -> String {
    let mut text = unit.repeat((len - tail.len()) / unit.len());
    text.extend(iter::repeat_n('~', len - tail.len() - text.len()));
    text.push_str(tail);
    assert_eq!(text.len(), len);
    text
}

#[test]
fn forced_backends_match_full_snapshots_across_dispatch_lengths() {
    let mut backends = HashSet::new();
    let mut compared = 0;
    for case in BACKEND_FORCE_CASES {
        let (unit, tail) = match case.pattern {
            "a|ab" => ("ab~", "ab"),
            "[a-z]{16,32}xq" => ("abcdefghijklmnopqrstxq~", "abcdefghijklmnopqrstxq"),
            r"([0-9]{3})-([0-9]{4})" => ("123-4567~", "123-4567"),
            // The reverse arm checks the suffix without rescanning all prior
            // candidates. Other arms already have bounded dense probes above.
            r"[a-z]{16,32}xq\z" if case.forced_backend == Some("Reverse") => {
                ("~", "abcdefghijklmnopqrstxq")
            }
            _ => continue,
        };
        backends.insert(
            case.forced_backend
                .expect("test fixture must compile or produce the expected match"),
        );
        for &len in DISPATCH_LENGTHS {
            for separator in ["~", "\u{e9}", "\u{1f600}"] {
                let unit = format!("{unit}{separator}");
                let haystack = boundary_haystack(len, &unit, tail);
                assert_eq!(
                    check_backend_force_to(case, &haystack, len)
                        .expect("test fixture must compile or produce the expected match"),
                    Checked::Compared,
                    "uncompared boundary: {:?} {:?} len={len}",
                    case.forced_backend,
                    case.pattern
                );
                compared += 1;
            }
        }
    }
    for backend in ["Cps", "Dfa", "Nfa", "OnePass", "Reverse", "LazyDfa"] {
        assert!(
            backends.contains(backend),
            "no long boundary probe for {backend}"
        );
    }
    assert!(compared >= DISPATCH_LENGTHS.len() * 3 * backends.len());
    eprintln!("{compared} full-Snap boundary comparisons across {backends:?}");
}

#[test]
fn explicit_backend_cap_preserves_long_input_and_utf8_origins() {
    fn observed(s: &str) -> Snap {
        assert_eq!(
            s.len(),
            257,
            "the boundary driver silently clamped its input"
        );
        assert!(s.ends_with("needle"));
        regexity_fuzz_tests::regex_snap("needle", s)
    }
    let case = Case {
        pattern: "needle",
        dialect: "Rust",
        unicode: true,
        case_insensitive: false,
        multi_line: false,
        dot_matches_new_line: false,
        swap_greed: false,
        eval: observed,
        eval_unreduced: observed,
        eval_unheuristic: observed,
        forced_backend: None,
        complexity_bound: "Unspecified",
        per_byte_bound_proven: false,
    };
    let haystack = format!("{}~needle\u{e9}", "\u{e9}".repeat(125));
    assert_eq!(haystack.len(), 259);
    assert_eq!(
        check_backend_force_to(&case, &haystack, 258)
            .expect("test fixture must compile or produce the expected match"),
        Checked::Compared
    );
}
