//! Answer-parity checks for every engine in the benchmark corpus.

use std::env;

use super::customer_parity::benchmark_scenario;
#[path = "../../benches/corpus/mod.rs"]
mod corpus;

use corpus::support::EngineArm;
use corpus::{COMPARISON_SCENARIOS, EXPECTED_COUNTS, SCENARIOS};

use corpus::support::RE2_UNAVAILABLE;

fn re2_unavailable() -> bool {
    matches!(
        COMPARISON_SCENARIOS[0].re2,
        EngineArm::Unsupported(RE2_UNAVAILABLE)
    )
}

#[test]
fn required_re2_engine_is_available() {
    if env::var_os("REGEXITY_REQUIRE_RE2").is_some() {
        assert!(
            !re2_unavailable(),
            "REGEXITY_REQUIRE_RE2 is set, but the RE2/Abseil comparison shim did not build (enable bench-re2 and provide RE2/Abseil)"
        );
    }
}

#[test]
#[should_panic(expected = "PCRE2 find_iter match")]
fn pcre2_count_rejects_match_errors_instead_of_retrying_forever() {
    let regex =
        pcre2::bytes::Regex::new("(*LIMIT_MATCH=1)(a+)+$").expect("the test pattern must compile");
    let input = b"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa!";
    regex
        .find(input)
        .expect_err("the test input must exhaust the match limit");
    corpus::support::run_pcre2(corpus::support::Model::Count, &regex, input);
}

/// Both arms must reproduce the recorded answer for every case, not just agree
/// with each other.
#[test]
fn both_arms_match_recorded_counts() {
    assert_eq!(SCENARIOS.len(), EXPECTED_COUNTS.len());
    for (scenario, (name, expected)) in SCENARIOS.iter().zip(EXPECTED_COUNTS) {
        assert_eq!(scenario.name, *name);
        let input = (scenario.input)();
        let ours = (scenario.ours)(input);
        let theirs = (scenario.theirs)(input);
        assert_eq!(
            ours, *expected,
            "{name}: regexity disagrees with the recorded count"
        );
        assert_eq!(
            theirs, *expected,
            "{name}: regex disagrees with the recorded count"
        );
    }
}

/// Every corpus case has one same-named comparison scenario, and every
/// supported native-engine arm must reproduce the recorded answer.
#[test]
fn comparison_arms_match_recorded_counts_where_supported() {
    assert_eq!(SCENARIOS.len(), COMPARISON_SCENARIOS.len());
    for (scenario, (comparison, (name, expected))) in SCENARIOS
        .iter()
        .zip(COMPARISON_SCENARIOS.iter().zip(EXPECTED_COUNTS))
    {
        assert_eq!(scenario.name, *name);
        assert_eq!(comparison.name, *name);
        let input = (scenario.input)();

        match comparison.pcre2 {
            EngineArm::Supported(run) => assert_eq!(
                run(input),
                *expected,
                "{name}: PCRE2 disagrees with the recorded count"
            ),
            EngineArm::Unsupported(reason) => assert!(
                !reason.is_empty(),
                "{name}: PCRE2 unsupported reason must not be empty"
            ),
        }

        match comparison.re2 {
            EngineArm::Supported(run) => assert_eq!(
                run(input),
                *expected,
                "{name}: RE2 disagrees with the recorded count"
            ),
            EngineArm::Unsupported(reason) => assert!(
                !reason.is_empty(),
                "{name}: RE2 unsupported reason must not be empty"
            ),
        }
    }
}

/// Pins the exact unsupported corpus cases and their recorded reasons.
#[test]
fn unsupported_cases_are_exactly_the_recorded_ones() {
    let pcre2_unsupported: Vec<(&str, &str)> = COMPARISON_SCENARIOS
        .iter()
        .filter_map(|comparison| match comparison.pcre2 {
            EngineArm::Unsupported(reason) => Some((comparison.name, reason)),
            EngineArm::Supported(_) => None,
        })
        .collect();
    assert_eq!(
        pcre2_unsupported,
        vec![(
            "12-dictionary/single",
            "PCRE2's default 8-bit build uses a 2-byte internal offset width \
             (LINK_SIZE=2), capping compiled pattern size; this ~44 KB, \
             2,663-branch literal alternation exceeds it, so PCRE2 refuses to \
             compile with \"regular expression is too large\" (both the system \
             library and pcre2-sys's vendored static build share this default).",
        )],
        "PCRE2's unsupported corpus cases changed; update this test alongside \
         `benches/corpus/workloads.rs` and `docs/PERF.md`"
    );

    let re2_unsupported: Vec<(&str, &str)> = COMPARISON_SCENARIOS
        .iter()
        .filter_map(|comparison| match comparison.re2 {
            EngineArm::Unsupported(reason) => Some((comparison.name, reason)),
            EngineArm::Supported(_) => None,
        })
        .collect();
    if re2_unavailable() {
        assert_eq!(re2_unsupported.len(), COMPARISON_SCENARIOS.len());
        assert!(
            re2_unsupported
                .iter()
                .all(|(_, reason)| *reason == RE2_UNAVAILABLE),
            "every RE2 arm must report the missing native dependency"
        );
        return;
    }
    let ascii_digit_space_reason = "RE2 always treats \\d and \\s as ASCII-only Perl \
         classes, never Unicode-aware, regardless of the UTF-8/Latin-1 encoding \
         option; this case's Unicode-aware variant needs Unicode-aware \\d/\\s \
         semantics that RE2 cannot provide, so it returns the ASCII-mode count \
         instead of the expected one.";
    let ascii_word_reason = "RE2 always treats \\w (and \\b's word-character test) as \
         ASCII-only, never Unicode-aware, so it cannot recognise Cyrillic word \
         characters; see https://github.com/google/re2/wiki/Syntax.";
    let repetition_bound_reason = "RE2's parser hardcodes a maximum counted-repetition \
         bound of 1000 (not configurable via RE2::Options); this pattern's combined \
         rule set includes a {20,1024} bound, exceeding it, so RE2 refuses to compile \
         with \"invalid repetition size\".";
    assert_eq!(
        re2_unsupported,
        vec![
            ("03-date/unicode", ascii_digit_space_reason),
            ("08-words/all-russian", ascii_word_reason),
            ("08-words/long-russian", ascii_word_reason),
            ("13-noseyparker/single", repetition_bound_reason),
        ],
        "RE2's unsupported corpus cases changed; update this test alongside \
         `benches/corpus/workloads.rs` and `docs/PERF.md`"
    );
}

/// Every case outside the pinned gaps must run on both native engines.
#[test]
fn all_other_cases_are_supported_by_both_engines() {
    let known_pcre2_gaps = ["12-dictionary/single"];
    let known_re2_gaps = [
        "03-date/unicode",
        "08-words/all-russian",
        "08-words/long-russian",
        "13-noseyparker/single",
    ];
    for comparison in COMPARISON_SCENARIOS {
        if !known_pcre2_gaps.contains(&comparison.name) {
            assert!(
                matches!(comparison.pcre2, EngineArm::Supported(_)),
                "{}: expected PCRE2 to support this case",
                comparison.name
            );
        }
        if !re2_unavailable() && !known_re2_gaps.contains(&comparison.name) {
            assert!(
                matches!(comparison.re2, EngineArm::Supported(_)),
                "{}: expected RE2 to support this case",
                comparison.name
            );
        }
    }
}
