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
//! Verifies that both arms of every customer benchmark compute the same answer.
//!
//! A comparison benchmark whose arms have quietly diverged is worse than no
//! benchmark: it produces a confident number that means nothing, and the
//! divergence usually flatters whichever side does less work. The criterion
//! bench asserts this too, but only when someone runs it; this runs on every
//! `cargo test`.

include!("../../benches/performance/customer_suite.rs");

#[test]
fn both_arms_agree_on_every_scenario() {
    assert_eq!(SCENARIOS.len(), CUSTOMER_COMPARISON_SCENARIOS.len());
    let mut failures = Vec::new();
    for (s, comparison) in SCENARIOS.iter().zip(CUSTOMER_COMPARISON_SCENARIOS) {
        assert_eq!(s.name, comparison.name);
        let input = (s.input)();
        let (ours, theirs) = ((s.ours)(input), (s.theirs)(input));
        if ours != theirs {
            failures.push(format!(
                "`{}` ({}): ours={ours} regex={theirs}",
                s.name, s.about
            ));
        }
        if let EngineArm::Supported(run) = comparison.pcre2 {
            let pcre2 = run(input);
            if ours != pcre2 {
                failures.push(format!(
                    "`{}` ({}): ours={ours} pcre2={pcre2}",
                    s.name, s.about
                ));
            }
        }
        if let EngineArm::Supported(run) = comparison.re2 {
            let re2 = run(input);
            if ours != re2 {
                failures.push(format!("`{}` ({}): ours={ours} re2={re2}", s.name, s.about));
            }
        }
    }
    let bin = binary_haystack();
    if bytes_ours(bin) != bytes_theirs(bin) {
        failures.push(format!(
            "`bytes/png-signature`: ours={} regex={}",
            bytes_ours(bin),
            bytes_theirs(bin)
        ));
    }
    if bytes_ours(bin) != bytes_pcre2(bin) {
        failures.push(format!(
            "`bytes/png-signature`: ours={} pcre2={}",
            bytes_ours(bin),
            bytes_pcre2(bin)
        ));
    }
    #[cfg(have_re2)]
    if bytes_ours(bin) != bytes_re2(bin) {
        failures.push(format!(
            "`bytes/png-signature`: ours={} re2={}",
            bytes_ours(bin),
            bytes_re2(bin)
        ));
    }
    assert!(
        failures.is_empty(),
        "{} customer scenario(s) disagree across engines:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn png_signature_count_skips_partial_and_adjacent_candidates() {
    let input = b"\x89PNG\r\n\x1aX\x89PNG\r\n\x1a\n\x89PNG\r\n\x1a\n\x89PNG\r\n";
    assert_eq!(bytes_ours(input), 2);
    assert_eq!(bytes_ours(input), bytes_theirs(input));
    assert_eq!(bytes_ours(input), bytes_pcre2(input));
    #[cfg(have_re2)]
    assert_eq!(bytes_ours(input), bytes_re2(input));
}

#[test]
fn every_scenario_actually_does_something() {
    // A scenario whose workload returns zero on every input is usually a
    // pattern that stopped matching, and it benchmarks as very fast.
    let idle: Vec<_> = SCENARIOS
        .iter()
        .filter(|s| (s.ours)((s.input)()) == 0)
        .map(|s| s.name)
        .collect();
    // The deliberate negatives: rejecting input is a real workload, and the
    // cost of rejecting is often where a matcher is at its worst.
    assert_eq!(
        idle,
        [
            "validate-email/reject",
            "validate-uuid/reject",
            "route/miss"
        ],
        "unexpected set of scenarios producing no matches"
    );
}

#[test]
fn short_and_long_haystacks_are_both_represented() {
    // Retain short workloads as well as long throughput-oriented documents.
    let short = SCENARIOS.iter().filter(|s| s.size == "short").count();
    let long = SCENARIOS.iter().filter(|s| s.size == "long").count();
    assert!(short >= 5, "only {short} short-haystack scenarios");
    assert!(long >= 4, "only {long} long-haystack scenarios");
}
