//! P11 acceptance: every operation/backend pair is forced or declines explicitly.

#![allow(missing_docs, clippy::panic, reason = "test code")]

use std::collections::{BTreeMap, HashSet};

use regexity_fuzz_tests::{
    OPERATION_FORCE_CASES, OPERATION_FORCE_DECLINES, OPERATION_FORCE_MATRIX_TOTAL, PushSnap,
    regex_snap,
};

const HAYSTACKS: &[&str] = &[
    "",
    "xxxxxxxxxx",
    "needle",
    "aaabbbc",
    "ababab",
    "abc-1234",
    "prefixHellossuffix",
    "node_modules/webpack and node_modules/css-loader",
    "Α1Β2Γ3!",
];

#[test]
fn every_operation_backend_pair_is_classified_once() {
    let mut pairs = HashSet::new();
    let mut eligible_by_operation = BTreeMap::new();
    for case in OPERATION_FORCE_CASES {
        *eligible_by_operation
            .entry(case.operation)
            .or_insert(0usize) += 1;
        assert!(
            pairs.insert((case.operation, case.backend)),
            "duplicate eligible pair {}/{}",
            case.operation,
            case.backend
        );
    }
    for decline in OPERATION_FORCE_DECLINES {
        assert_ne!(decline.reason, "NotCompetitive");
        assert!(
            pairs.insert((decline.operation, decline.backend)),
            "pair classified as both eligible and declined: {}/{}",
            decline.operation,
            decline.backend
        );
    }
    assert_eq!(pairs.len(), OPERATION_FORCE_MATRIX_TOTAL);
    eprintln!(
        "operation/backend matrix: {} eligible, {} structured declines, {} total; eligible by operation: {:?}",
        OPERATION_FORCE_CASES.len(),
        OPERATION_FORCE_DECLINES.len(),
        pairs.len(),
        eligible_by_operation
    );
}

#[test]
fn every_eligible_forced_pair_matches_the_oracle() {
    for case in OPERATION_FORCE_CASES {
        for &haystack in HAYSTACKS {
            let got = (case.eval)(haystack);
            let want = regex_snap(case.pattern, haystack);
            assert_eq!(
                got, want,
                "forced {}/{} disagreed for {:?} on {:?}",
                case.operation, case.backend, case.pattern, haystack
            );
            if let Some(push_eval) = case.push_eval {
                let got = push_eval(haystack);
                let cuts = haystack.chars().count() + 1;
                let expected_matches = want
                    .find_iter
                    .iter()
                    .map(|&(start, end)| (start as u64, end as u64))
                    .collect::<Vec<_>>();
                let expected = PushSnap {
                    find: vec![expected_matches; cuts],
                    replacement: vec![want.replace_all.clone(); cuts],
                    split: vec![want.split.clone(); cuts],
                };
                assert_eq!(
                    got, expected,
                    "forced push {}/{} disagreed for {:?} on {:?}",
                    case.operation, case.backend, case.pattern, haystack
                );
            }
        }
    }
}
