//! The AT&T POSIX conformance suite, run against both front-ends.
//!
//! These pin leftmost-longest semantics, which no other suite in this crate
//! exercises and which the `regex` crate oracle cannot express.

use super::harness::*;
use crate::*;
use std::collections::HashSet;

/// Parse an AT&T expected string (`"NOMATCH"` or `"(s,e)(s,e)..."`).
fn parse_expected(expected: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    for part in expected.split(')') {
        let part = part.trim_start_matches('(');
        if part.is_empty() {
            continue;
        }
        let mut it = part.split(',');
        let s: usize = it.next().unwrap().parse().unwrap();
        let e: usize = it.next().unwrap().parse().unwrap();
        out.push((s, e));
    }
    out
}

/// The participating capture spans of a `Snap`, as a set of char offsets.
fn actual_char_spans(snap: &Snap, input: &str) -> Option<HashSet<(usize, usize)>> {
    snap.captures.as_ref().map(|groups| {
        groups
            .iter()
            .flatten()
            .map(|&(s, e)| (input[..s].chars().count(), input[..e].chars().count()))
            .collect()
    })
}

#[test]
fn att_posix_regression_plus_oracle_and_front_ends() {
    let mut failures = Vec::new();
    let (mut checked, mut skipped, mut dual, mut oracle_cmp) = (0usize, 0usize, 0usize, 0usize);

    let mut idx = 0usize;
    for (pattern, input, expected) in ATT_CASES {
        for ml in [false, true] {
            let opts = if ml {
                Opts::DEFAULT.ml()
            } else {
                Opts::DEFAULT
            };
            let ev = &ATT_EVALS[idx];
            idx += 1;

            let Some(beval) = ev.builder else {
                skipped += 1;
                continue;
            };
            checked += 1;
            let ours = beval(input);

            // 1) Front-end agreement.
            if let Some(meval) = ev.mac {
                dual += 1;
                let theirs = meval(input);
                if ours != theirs {
                    failures.push(format!(
                        "front-end mismatch for {pattern:?} (ml={ml}) on {input:?}\n   builder: {ours:?}\n   macro  : {theirs:?}"
                    ));
                }
            }

            // 2) Oracle agreement on the overall match, where the regex crate
            //    builds it (internal capture spans may follow .NET semantics).
            if let Some(re) = build_oracle(pattern, &opts) {
                oracle_cmp += 1;
                let theirs = oracle_snap(&re, input);
                // The only sanctioned divergence: `$`/`\Z` before a trailing
                // line terminator (.NET semantics).
                let known_divergence = has_end_anchor(pattern) && input.ends_with('\n');
                if !(overall_match_eq(&ours, &theirs) || known_divergence) {
                    failures.push(format!(
                        "oracle mismatch for {pattern:?} (ml={ml}) on {input:?}\n   regexity: {ours:?}\n   regex   : {theirs:?}"
                    ));
                }
            }

            // 3) AT&T POSIX reference: expected spans must be a subset of the
            //    actual capture spans (char offsets), tolerating extra groups.
            if *expected == "NOMATCH" {
                if ours.captures.is_some() {
                    failures.push(format!(
                        "expected NOMATCH on {input:?} ({pattern:?}, ml={ml}) but matched: {:?}",
                        ours.captures
                    ));
                }
                continue;
            }
            let Some(actual_set) = actual_char_spans(&ours, input) else {
                failures.push(format!(
                    "expected a match on {input:?} ({pattern:?} -> {expected}, ml={ml}) but got none"
                ));
                continue;
            };
            let expected_set: HashSet<(usize, usize)> =
                parse_expected(expected).into_iter().collect();
            if !expected_set.is_subset(&actual_set) {
                failures.push(format!(
                    "POSIX mismatch on {input:?} ({pattern:?}, ml={ml}): expected {expected_set:?} not a subset of actual {actual_set:?}"
                ));
            }
        }
    }

    eprintln!(
        "AT&T: {checked} checked, {skipped} skipped, {dual} front-end comparisons, \
         {oracle_cmp} oracle comparisons"
    );
    assert!(
        failures.is_empty(),
        "{} AT&T failure(s):\n{}",
        failures.len(),
        failures.join("\n")
    );

    // Non-vacuity floor. Everything above reports a *failure* and nothing
    // reports a shortfall, so an empty corpus -- or one whose cases had all
    // become unbuildable and so were skipped -- would pass in silence. The
    // corpus cannot be regenerated (see the provenance header on
    // `att_cases.rs`), which makes a silent shrink permanent.
    assert!(
        checked >= 560,
        "only {checked} AT&T cases were actually run; the corpus or the builder \
         has narrowed"
    );
    assert!(
        oracle_cmp >= 550,
        "only {oracle_cmp} cases reached the oracle; the differential half of \
         this suite has narrowed"
    );
}

/// The corpus is hand-maintained -- no generator survives -- so its size is
/// pinned. Growing it is a deliberate edit that updates this number; shrinking
/// it cannot happen by accident.
#[test]
fn the_att_corpus_is_well_formed_and_has_not_shrunk() {
    assert_eq!(
        ATT_CASES.len(),
        284,
        "the AT&T corpus changed size; update this number in the same commit and \
         say why in the message"
    );

    let mut seen = HashSet::new();
    for &(pattern, input, expected) in ATT_CASES {
        assert!(!pattern.is_empty(), "an empty pattern is not an AT&T case");
        assert!(
            seen.insert((pattern, input)),
            "duplicate case: {pattern:?} on {input:?} -- upstream repeats cases \
             once per syntax flag and the transformation is meant to fold them"
        );
        if expected == "NOMATCH" {
            continue;
        }
        let spans = parse_expected(expected);
        assert!(
            !spans.is_empty(),
            "{pattern:?} on {input:?} expects {expected:?}, which parses to no \
             spans at all -- the case asserts nothing"
        );
        for (s, e) in spans {
            assert!(s <= e, "{pattern:?} on {input:?}: reversed span ({s},{e})");
            assert!(
                e <= input.len(),
                "{pattern:?} on {input:?}: span ({s},{e}) runs past the input"
            );
        }
    }
}
