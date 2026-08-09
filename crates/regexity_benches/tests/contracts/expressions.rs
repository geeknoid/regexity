//! Exact input parity and bounded process checks for expression benchmarks.

#![allow(
    dead_code,
    reason = "tests use the benchmark input and process helpers, not the measurement adapters"
)]

#[path = "../../benches/expressions/support.rs"]
mod support;

use std::{
    env,
    process::Command,
    thread,
    time::{Duration, Instant},
};

fn child() -> Command {
    let mut command = Command::new(env::current_exe().expect("test executable"));
    command.args(["--exact", "probe_child", "--nocapture"]);
    command
}

#[test]
fn probe_child() {
    if env::var_os("REGEXITY_PROBE_TEST_SLEEP").is_some() {
        thread::sleep(Duration::from_secs(30));
    }
    println!("probe-ready");
}

#[test]
fn successful_probes_capture_the_child_output() {
    let output = support::probe(&mut child(), Duration::from_secs(5)).expect("successful probe");
    assert!(output.contains("probe-ready"));
}

#[test]
fn hung_probes_are_terminated_and_reported() {
    let started = Instant::now();
    let mut command = child();
    command.env("REGEXITY_PROBE_TEST_SLEEP", "1");
    let error =
        support::probe(&mut command, Duration::from_millis(100)).expect_err("probe must time out");
    assert!(error.contains("timed out"));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn regimes_match_the_expression_runner_inputs() {
    let cases = support::haystacks(r"foo123\d+");
    assert_eq!(
        cases.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        [
            "empty",
            "pattern-text",
            "ascii-prose",
            "unicode-prose",
            "a-run-256",
            "a-run-4096",
            "a-run-65536",
            "zero-run",
            "space-run",
            "newline-run",
            "alternating",
            "literal-sparse",
            "literal-dense",
        ]
    );
    assert_eq!(cases[0].1, "");
    assert_eq!(cases[1].1, r"foo123\d+");
    assert_eq!(
        cases[2].1,
        "The quick brown fox jumps over 13 lazy dogs. status=200 path=/api/v1/users\n".repeat(256)
    );
    assert_eq!(
        cases[3].1,
        "Шерлок Холмс 世界 αβγ café naïve 12345 — ordinary text.\n".repeat(256)
    );
    for (index, character, length) in [
        (4, "a", 256),
        (5, "a", 4096),
        (6, "a", 65_536),
        (7, "0", 8192),
        (8, " ", 8192),
        (9, "\n", 8192),
    ] {
        assert_eq!(cases[index].1, character.repeat(length));
    }
    assert_eq!(cases[10].1, "ab01_- ".repeat(4096));
    assert_eq!(
        cases[11].1,
        format!("{}foo123{}", "x".repeat(4096), "y".repeat(4096))
    );
    assert_eq!(cases[12].1, "foo123".repeat(8192 / 6));
    for ((name, _), case) in cases.iter().zip(support::CASE_IDS) {
        assert_eq!(name.replace('-', "_"), case);
    }
}

#[test]
fn unicode_caps_and_literal_fallback_preserve_existing_rules() {
    let pattern = format!("{}éé", "a".repeat(65_535));
    let cases = support::haystacks(&pattern);
    assert_eq!(cases[1].1.len(), 65_535);
    assert!(pattern.starts_with(&cases[1].1));
    assert_eq!(support::haystacks(r"\W+")[12].1, "match".repeat(8192 / 5));
    let literal = "z".repeat(100);
    assert_eq!(support::haystacks(&literal)[12].1, "z".repeat(8192));
    assert_eq!(support::haystacks("ab_cd")[12].1, "cd".repeat(4096));
}
