#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! The correctness guard behind the feature-level benchmark numbers.
//!
//! Two distinct failures are worth catching, and they need different checks.
//!
//! A benchmark whose expected value drifts silently stops measuring what its
//! name says, and an instruction-count *drop* caused by a matcher that stopped
//! matching looks exactly like a win. [`expected_values_still_hold`] pins every
//! case against the value recorded in the registry.
//!
//! That alone would only prove this crate is self-consistent, including in its
//! bugs. [`portable_cases_agree_with_the_regex_crate`] re-derives the same
//! counts with an independent engine wherever the pattern is expressible in it,
//! so the recorded numbers rest on something other than our own output.

#![allow(
    dead_code,
    reason = "contract tests include the actual benchmark harness but do not invoke its measurement entrypoints"
)]

include!("../../benches/feature_harness.rs");

#[test]
fn expected_values_still_hold() {
    let mut failures = Vec::new();
    for f in FEATURES {
        let got = (f.run)(f.corpus);
        if got != f.expected {
            failures.push(format!(
                "`{}` ({} on {}): got {got}, registry says {}",
                f.name,
                f.pattern,
                f.corpus.tag(),
                f.expected
            ));
        }
    }
    for f in SET_FEATURES {
        let got = (f.run)(f.corpus.text());
        if got != f.expected {
            failures.push(format!(
                "`{}`: got {got}, registry says {}",
                f.name, f.expected
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} feature case(s) no longer produce their recorded value:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn portable_cases_agree_with_the_regex_crate() {
    let mut failures = Vec::new();
    let mut checked = 0;
    for f in FEATURES {
        let Some(re) = regex_for(f) else { continue };
        checked += 1;
        let theirs = re.find_iter(f.corpus.text()).count();
        if theirs != f.expected {
            failures.push(format!(
                "`{}` ({} on {}): ours={} regex={theirs}",
                f.name,
                f.pattern,
                f.corpus.tag(),
                f.expected
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "{} of {checked} portable case(s) disagree with the regex crate:\n{}",
        failures.len(),
        failures.join("\n")
    );
    // A refactor that accidentally marked everything unportable would make the
    // check above vacuous while still passing.
    assert!(
        checked >= 30,
        "only {checked} cases were cross-checked; the independent guard has eroded"
    );
}

/// The per-record validation cases cannot be cross-checked by the whole-corpus
/// `find_iter` above, because their workload counts *records that validate*, not
/// matches in the haystack. Re-derive the same number with the `regex` crate one
/// line at a time so those values rest on an independent engine too.
#[test]
fn validate_cases_agree_with_the_regex_crate() {
    let mut checked = 0;
    for f in FEATURES {
        if f.axis != "length" {
            continue;
        }

        let re = regex::Regex::new(f.pattern)
            .expect("test fixture must compile or produce the expected match");
        let theirs = f.corpus.text().lines().filter(|l| re.is_match(l)).count();
        assert_eq!(
            theirs,
            f.expected,
            "`{}` ({} on {}): regex crate says {theirs}, registry says {}",
            f.name,
            f.pattern,
            f.corpus.tag(),
            f.expected
        );
        checked += 1;
    }
    assert!(
        checked >= 3,
        "only {checked} validation case(s) were cross-checked"
    );
}

#[test]
fn competitive_features_preserve_the_operation_and_recorded_answer() {
    let rust_cases: Vec<_> = FEATURES
        .iter()
        .enumerate()
        .filter(|(_, case)| {
            !case.flags.contains("dialect") && !case.flags.contains("right_to_left")
        })
        .map(|(index, _)| index)
        .collect();
    assert_eq!(
        COMPETITIVE_FEATURE_INDICES.as_slice(),
        rust_cases.as_slice()
    );
    for &index in &COMPETITIVE_FEATURE_INDICES {
        let input = setup_competitive_feature(index);
        assert_eq!(
            run_competitive_feature(input),
            (input.case.run)(input.case.corpus),
            "{}",
            input.case.name
        );
    }
}

#[test]
fn competitive_sets_preserve_match_membership_and_boolean_operations() {
    for index in 0..SET_FEATURES.len() {
        let input = setup_competitive_set(index);
        assert_eq!(
            run_competitive_set(input),
            (input.case.run)(input.case.corpus.text()),
            "{}",
            input.case.name
        );
    }
}
