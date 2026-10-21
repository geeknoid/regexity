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

use regexity_fuzz_tests::{
    BACKEND_FORCE_CASES, Case, Checked, Snap, check_backend_force, check_backend_force_to,
};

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
    let mut seen = std::collections::HashSet::new();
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
    let has = |predicate: fn(&regexity_fuzz_tests::Case) -> bool| {
        BACKEND_FORCE_CASES.iter().any(|c| predicate(c))
    };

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
    // P8: an *ambiguous* captured pattern published by the tagged Pike walk.
    // One-pass declines exactly this shape, so if the pool ever loses it the
    // only bounded capture-publishing backend goes untested.
    assert!(
        has(|c| c.pattern == "(a|ab)(c|bc)" && c.forced_backend == Some("Nfa")),
        "no case forces the tagged Pike walk on an ambiguous captured pattern"
    );
    // P10: an end-anchored captured pattern, whose groups the backward walk
    // cannot establish and a forward confirmation must.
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
}

const DISPATCH_LENGTHS: &[usize] = &[255, 256, 257, 4095, 4096, 4097, 65535, 65536, 65537];

/// Keep candidates a bounded distance apart: full Snap searches from *every*
/// origin, so a linear engine on a sparse long fixture can still make this
/// harness quadratic. These patterns have bounded validation on these inputs.
fn boundary_haystack(len: usize, unit: &str, tail: &str) -> String {
    let mut text = unit.repeat((len - tail.len()) / unit.len());
    text.extend(std::iter::repeat_n('~', len - tail.len() - text.len()));
    text.push_str(tail);
    assert_eq!(text.len(), len);
    text
}

#[test]
fn forced_backends_match_full_snapshots_across_dispatch_lengths() {
    let mut backends = std::collections::HashSet::new();
    let mut compared = 0;
    for case in BACKEND_FORCE_CASES {
        let (unit, tail) = match case.pattern {
            "a|ab" => ("ab~", "ab"),
            "[a-z]{16,32}xq" => ("abcdefghijklmnopqrstxq~", "abcdefghijklmnopqrstxq"),
            // The reverse arm checks the suffix without rescanning all prior
            // candidates. Other arms already have bounded dense probes above.
            r"[a-z]{16,32}xq\z" if case.forced_backend == Some("Reverse") => {
                ("~", "abcdefghijklmnopqrstxq")
            }
            _ => continue,
        };
        backends.insert(case.forced_backend.unwrap());
        for &len in DISPATCH_LENGTHS {
            for separator in ["~", "\u{e9}", "\u{1f600}"] {
                let unit = format!("{unit}{separator}");
                let haystack = boundary_haystack(len, &unit, tail);
                assert_eq!(
                    check_backend_force_to(case, &haystack, len).unwrap(),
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
        check_backend_force_to(&case, &haystack, 258).unwrap(),
        Checked::Compared
    );
}
