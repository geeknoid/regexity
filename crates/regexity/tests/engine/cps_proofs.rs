//! Independent operation parity on the frozen selected-CPS proof boundary.

#![allow(clippy::unwrap_used, reason = "test assertions")]

use std::process::Command;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use regexity::{Regex, regex};
use std::env;
use std::iter;

fn check(ours: &impl Regex<str>, pattern: &str, text: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    let expected = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    let actual = ours
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        expected,
        "Find {} {pattern:?} {text:?}",
        std::any::type_name_of_val(ours)
    );
    assert_eq!(
        ours.count(text),
        expected.len(),
        "Count {} {pattern:?} {text:?}",
        std::any::type_name_of_val(ours)
    );
    assert_eq!(ours.is_match(text), reference.is_match(text));
    let expected_captures = reference
        .captures_iter(text)
        .map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let actual_captures = ours
        .captures_iter(text)
        .map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        actual_captures, expected_captures,
        "ordered Captures {pattern:?} {text:?}"
    );
    for at in text
        .char_indices()
        .map(|(at, _)| at)
        .chain(iter::once(text.len()))
    {
        let expected = reference.find_at(text, at).map(|m| (m.start(), m.end()));
        let actual = ours.find_at(text, at).map(|m| (m.start(), m.end()));
        assert_eq!(actual, expected, "FindAt {pattern:?} {text:?} {at}");
        let expected = reference.captures_at(text, at).map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        let actual = ours.captures_at(text, at).map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "CapturesAt {pattern:?} {text:?} {at}");
    }
}

macro_rules! fixture {
    ($name:ident, $pattern:literal, [$($text:expr),* $(,)?]) => {
        mod $name {
            use super::*;
            regex!(pub(super) Selected, $pattern, dialect = Rust);
            regex!(Forced, $pattern, dialect = Rust, force_backend = Cps);

            #[test]
            fn selected_operations_and_offsets_agree_with_reference() {
                for text in ["", "\u{e9}\u{1f603}", $($text),*] {
                    check(&Selected, $pattern, text);
                }
            }

            #[test]
            fn forced_operations_and_offsets_agree_with_reference() {
                for text in ["", "\u{e9}\u{1f603}", $($text),*] {
                    check(&Forced, $pattern, text);
                }
            }
        }
    };
}

fixture!(
    arrow,
    r".* -> \(.*\)",
    [
        "ab01_- ",
        "     ",
        " -> ()",
        "x -> (a) -> (b)",
        "bad -> (\n\u{e9} -> (\u{1f603})\nlast -> (ok)",
    ]
);
fixture!(
    repository,
    r".* repository .* does not exist.*",
    [
        "ab01_- ",
        "     ",
        " repository  does not exist",
        "a repository b does not exist tail repository c does not exist",
        "decoy repository\n\u{e9} repository \u{1f603} does not exist!\nnext",
    ]
);
fixture!(
    bind,
    r#".*bind.*""#,
    [
        "ab01_- ",
        "     ",
        "bind",
        "xxbindyy",
        "bind\"",
        "xbindy\"zbindq\"",
        "bind\n\u{e9}bind\u{1f603}\"\nlastbind\"",
    ]
);
fixture!(
    puppet,
    r".*puppet_stack\.rb.*in.*`stack'",
    [
        "puppet_stackXrb in `stack'",
        "puppet_stack.rb in `stack'",
        "decoy\n\u{e9}puppet_stack.rb x in `stack'\nlast",
    ]
);
fixture!(
    checkstyle,
    r".*checkstylemeta-.*\.xml",
    [
        "checkstylemeta-x.xml",
        "checkstylemeta-xxml",
        "badcheckstylemeta-\n\u{e9}checkstylemeta-\u{1f603}.xml",
    ]
);
fixture!(
    clipping,
    r".*note:.*is clipping its content",
    [
        "note:x is clipping its content",
        "note: missing",
        "decoy note:\n\u{e9}note:\u{1f603} is clipping its content",
    ]
);
fixture!(
    jenkins,
    r".+/jenkins-test-harness-.+[.]jar",
    [
        "/jenkins-test-harness-a.jar",
        "x/jenkins-test-harness-.jar",
        "a/jenkins-test-harness-b.jar/c/jenkins-test-harness-d.jar",
        "bad\n\u{e9}/jenkins-test-harness-\u{1f603}.jar",
    ]
);
fixture!(
    stack_lines,
    r"(?m)^\s*(?:\t+at\s.*|goroutine\s+\d+.*|\.\.\.[/\w.\-]+\.go:\d+(?:\s+.*)?)$",
    [
        "\t at missing",
        "\tat method",
        "goroutine 12 [running]:",
        "bad\n\tat method\n.../src/main.go:42 detail\ngoroutine 3\n",
        "\u{e9}\n.../\u{e9}.go:7\n",
    ]
);

fixture!(
    word_greedy,
    r"\b(?s:.)*needle",
    [
        "!bad needle! ok needle",
        "!!needle",
        "x!needle",
        "\u{e9} ! \u{1f603}needle",
        "!\nneedle\nneedle",
    ]
);
fixture!(
    word_lazy,
    r"\b(?s:.)*?needle",
    [
        "!bad needle! ok needle",
        "!!needle",
        "x!needle",
        "\u{e9} ! \u{1f603}needle",
        "!\nneedle\nneedle",
    ]
);
fixture!(
    nonword_greedy,
    r"\B(?s:.)*needle",
    [
        "x!needle",
        "a needle bneedle",
        "!!needle",
        "\u{e9}!needle \u{1f603}needle",
        "a\nneedle\nneedle",
    ]
);
fixture!(
    line_greedy,
    r"(?m)^(?s:.)*needle",
    [
        "bad\nneedle\nneedle",
        "\u{e9}bad\n\u{1f603}needle\nneedle",
        "xxneedle\n",
        "\n\nneedle",
    ]
);
fixture!(
    line_lazy,
    r"(?m)^(?s:.)*?needle",
    [
        "bad\nneedle\nneedle",
        "\u{e9}bad\n\u{1f603}needle\nneedle",
        "xxneedle\n",
        "\n\nneedle",
    ]
);
fixture!(
    class_min_one,
    r"([ab]+)X",
    [
        "X",
        "aX",
        "abXbaX",
        "ab!aX",
        "\u{e9}abX\u{1f603}baX",
        "abaXabX",
    ]
);
fixture!(
    class_min_one_lazy,
    r"([ab]+?)a",
    ["a", "aa", "abaaa", "ab!baa", "\u{e9}abaa\u{1f603}aaa",]
);
fixture!(
    nullable,
    r"((?:ab)*)",
    ["x", "abab", "ab!ab", "\u{e9}ab\u{1f603}ab",]
);
fixture!(
    nullable_lazy,
    r"((?:ab)*?)",
    ["x", "abab", "ab!ab", "\u{e9}ab\u{1f603}ab",]
);
fixture!(
    greedy_capture,
    r"((?s:.)*)(needle)",
    [
        "needle",
        "needle needle",
        "bad\nneedle\nneedle",
        "\u{e9}needle\u{1f603}needle",
    ]
);
fixture!(
    lazy_capture,
    r"((?s:.)*?)(needle)",
    [
        "needle",
        "needle needle",
        "bad\nneedle\nneedle",
        "\u{e9}needle\u{1f603}needle",
    ]
);

fixture!(
    line_crossing_literal,
    r".*a\nb",
    [
        "a\nba\nb",
        "xa\nbya\nb",
        "\u{e9}a\nb\u{1f603}a\nb",
        "\na\nb\n",
        "a\n",
    ]
);
fixture!(
    uncaptured_dotall,
    r"(?s:.)*needle",
    [
        "bad\nneedle\nneedle",
        "\u{e9}needle\r\n\u{1f603}needle",
        "needle\u{2028}needle",
        "missing\n",
    ]
);
fixture!(
    captured_line_crossing_literal,
    r"(.*)(a\nb)",
    [
        "a\nba\nb",
        "xa\nbya\nb",
        "\u{e9}a\nb\u{1f603}a\nb",
        "\na\nb\n"
    ]
);
fixture!(
    bounded_captured_prefix,
    r"(VERTU) ([^;/]{1,100}?)(?: Build|\) AppleWebKit)",
    [
        "VERTU alpha Build VERTU beta) AppleWebKit",
        "VERTU a/b Build VERTU beta) AppleWebKit",
        "VERTU a; Build VERTU beta) AppleWebKit",
        "\u{e9}VERTU \u{1f603} Build\u{1f603}VERTU \u{e9}) AppleWebKit",
        "VERTU x Build",
        "VERTU  Build",
        "VERTU x Build VERTU x) AppleWebKi",
        &format!("VERTU {} Build", "a".repeat(100)),
        &format!("VERTU {} Build", "a".repeat(101)),
        &format!("VERTU {}) AppleWebKit", "\u{e9}".repeat(100)),
        &format!("VERTU {}) AppleWebKit", "\u{e9}".repeat(101)),
    ]
);
fixture!(
    finite_prefix_fifty,
    r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    [
        ";; HP abc Build",
        "; HP abc Build/; HP de) AppleWebKit",
        "; HP abc Build; HP de) AppleWebKit",
        "\u{e9};; HP \u{1f603} Build/;  HP \u{e9}) AppleWebKit",
        "; HP a/b Build/; HP z Build",
        &format!("; HP {} Build", "a".repeat(50)),
        &format!("; HP {} Build", "a".repeat(51)),
    ]
);
fixture!(
    finite_prefix_four,
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    [
        ";; HP abc Build",
        "; HP abc Build/; HP de) AppleWebKit",
        "; HP abcde Build/; HP z Build",
        "\u{e9};; HP \u{1f603} Build/;  HP \u{e9}) AppleWebKit",
        "; HP a/b Build/; HP z Build",
    ]
);

fn check_prefix_bytes(ours: &impl Regex<[u8]>, pattern: &str) {
    let reference = regex::bytes::Regex::new(&format!("(?-u:{pattern})"))
        .expect("test fixture must compile or produce the expected match");
    let fifty = format!("; HP {} Build", "a".repeat(50));
    let fifty_one = format!("; HP {} Build", "a".repeat(51));
    for text in [
        b"".as_slice(),
        b";; HP abc Build",
        b"; HP abc Build/; HP de) AppleWebKit",
        b"; HP abcde Build/; HP z Build",
        b"\xff\x80;; HP \xfe Build/;  HP \x80) AppleWebKit",
        b"; HP a/b Build/; HP z Build",
        fifty.as_bytes(),
        fifty_one.as_bytes(),
    ] {
        let expected = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>();
        assert_eq!(
            ours.find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            expected
        );
        assert_eq!(ours.count(text), expected.len(), "{pattern:?}/{text:?}");
        for at in 0..=text.len() {
            let expected = reference.captures_at(text, at).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            let actual = ours.captures_at(text, at).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            assert_eq!(actual, expected, "{pattern:?}/{text:?}/{at}");
        }
    }
}

macro_rules! prefix_count_fixture {
    ($name:ident, $pattern:literal) => {
        mod $name {
            use super::*;
            regex!(
                TextCountCps,
                $pattern,
                dialect = Rust,
                force_operation = CountCps
            );
            regex!(Bytes, $pattern, bytes, dialect = Rust);
            regex!(
                BytesCountCps,
                $pattern,
                bytes,
                dialect = Rust,
                force_operation = CountCps
            );

            #[test]
            fn forced_count_cps_preserves_overlap_and_captures() {
                for text in [
                    "",
                    ";; HP abc Build",
                    "; HP abc Build/; HP de) AppleWebKit",
                    "; HP abcde Build/; HP z Build",
                    "\u{e9};; HP \u{1f603} Build/; HP \u{e9}) AppleWebKit",
                ] {
                    check(&TextCountCps, $pattern, text);
                }
            }

            #[test]
            fn selected_byte_count_preserves_invalid_utf8_and_bounds() {
                check_prefix_bytes(&Bytes, $pattern);
            }

            #[test]
            fn forced_byte_count_cps_preserves_invalid_utf8_and_bounds() {
                check_prefix_bytes(&BytesCountCps, $pattern);
            }
        }
    };
}

prefix_count_fixture!(
    prefix_count_fifty,
    r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)"
);
prefix_count_fixture!(
    prefix_count_four,
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)"
);

regex!(Atomic, r"(?>[ab]*)ab", dialect = Pcre);
regex!(
    AtomicForced,
    r"(?>[ab]*)ab",
    dialect = Pcre,
    force_backend = Cps
);
regex!(Possessive, r"[ab]*+ab", dialect = Pcre);
regex!(AtomicBroad, r"(?>.*)needle", dialect = Pcre);
regex!(AtomicDotall, r"(?>(?s:.)*)needle", dialect = Pcre);
regex!(PossessiveBroad, r".*+needle", dialect = Pcre);
regex!(AtomicWhole, r"(?>.*needle)", dialect = Pcre);
regex!(AtomicLazy, r"(?>[ab]*?)ab", dialect = Pcre);
regex!(
    AtomicLazyForced,
    r"(?>[ab]*?)ab",
    dialect = Pcre,
    force_backend = Cps
);
regex!(Backref, r"([ab]+)-\1", dialect = Pcre);
regex!(
    BackrefForced,
    r"([ab]+)-\1",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    CountForced,
    r".*note:.*is clipping its content",
    dialect = Rust,
    force_operation = CountDeterministic
);

#[test]
fn atomic_and_possessive_commitment_is_not_a_retryable_run() {
    fn check_commitment(matcher: &impl Regex<str>, text: &str) {
        assert!(matcher.find(text).is_none(), "{text:?}");
        assert!(matcher.captures(text).is_none(), "{text:?}");
        assert_eq!(matcher.count(text), 0, "{text:?}");
    }
    for text in ["", "ab", "aab", "!ab!aab", "\u{e9}ab\u{1f603}aab"] {
        check_commitment(&Atomic, text);
        check_commitment(&AtomicForced, text);
        check_commitment(&Possessive, text);
    }
}

#[test]
fn lazy_atomic_prefix_keeps_later_viable_starts() {
    for text in ["", "ab", "aab", "!aab!aaab", "\u{e9}aab\u{1f603}aaab"] {
        check(&AtomicLazy, "ab", text);
        check(&AtomicLazyForced, "ab", text);
    }
}

#[test]
fn greedy_atomic_broad_prefix_does_not_become_a_literal_count() {
    for text in [
        "",
        "needle",
        "xneedle\nneedle",
        "\u{e9}needle\u{1f603}needle",
    ] {
        check(&AtomicBroad, r"\b\B", text);
    }
}

#[test]
fn greedy_atomic_dotall_prefix_does_not_become_a_literal_count() {
    for text in [
        "",
        "needle",
        "xneedle\nneedle",
        "\u{e9}needle\u{1f603}needle",
    ] {
        check(&AtomicDotall, r"\b\B", text);
    }
}

#[test]
fn greedy_possessive_broad_prefix_does_not_become_a_literal_count() {
    for text in [
        "",
        "needle",
        "xneedle\nneedle",
        "\u{e9}needle\u{1f603}needle",
    ] {
        check(&PossessiveBroad, r"\b\B", text);
    }
}

#[test]
fn committing_the_complete_match_preserves_greedy_line_semantics() {
    for text in [
        "",
        "needle",
        "xneedle\nneedle",
        "\u{e9}needle\u{1f603}needle",
    ] {
        check(&AtomicWhole, r".*needle", text);
    }
}

#[test]
fn backreferences_preserve_capture_state_and_later_candidates() {
    fn check_backref(matcher: &impl Regex<str>, text: &str, spans: &[(usize, usize)]) {
        assert_eq!(
            matcher
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            spans
        );
        assert_eq!(matcher.count(text), spans.len());
        for at in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
            let expected = spans.iter().find(|(start, _)| *start >= at);
            let actual = matcher.captures_at(text, at);
            assert_eq!(
                actual.as_ref().map(|caps| {
                    let m = caps
                        .get(0)
                        .expect("test fixture must compile or produce the expected match");
                    (m.start(), m.end())
                }),
                expected.copied(),
                "{text:?}/{at}"
            );
            if let Some(caps) = actual {
                let whole = caps
                    .get(0)
                    .expect("test fixture must compile or produce the expected match");
                let group = caps
                    .get(1)
                    .expect("test fixture must compile or produce the expected match");
                assert_eq!(
                    &text[group.start()..group.end()],
                    text[whole.start()..whole.end()]
                        .split('-')
                        .next()
                        .expect("test fixture must compile or produce the expected match")
                );
            }
        }
    }
    for (text, spans) in [
        ("", vec![]),
        ("ab-ab", vec![(0, 5)]),
        ("ab-a!ba-ba", vec![(5, 10)]),
        ("\u{e9}ab-ab\u{1f603}b-b", vec![(2, 7), (11, 14)]),
    ] {
        check_backref(&Backref, text, &spans);
        check_backref(&BackrefForced, text, &spans);
    }
}

#[test]
fn independent_count_operation_forcing_keeps_public_semantics() {
    for text in [
        "",
        "note: missing",
        "note:x is clipping its content",
        "\u{e9}note:\u{1f603} is clipping its content\nnote:y is clipping its content",
    ] {
        check(&CountForced, r".*note:.*is clipping its content", text);
    }
}

fn full_fixture(id: usize) {
    fn check_full(matcher: &impl Regex<str>, text: &str) {
        assert_eq!(matcher.count(text), 0);
        assert_eq!(matcher.find_iter(text).count(), 0);
        assert!(matcher.captures(text).is_none());
    }
    let alternating = "ab01_- ".repeat(4096);
    let spaces = " ".repeat(8192);
    assert_eq!(alternating.len(), 28672);
    assert_eq!(spaces.len(), 8192);
    match id {
        0 => check_full(&arrow::Selected, &alternating),
        1 => check_full(&arrow::Selected, &spaces),
        2 => check_full(&repository::Selected, &alternating),
        3 => check_full(&repository::Selected, &spaces),
        4 => check_full(&bind::Selected, &alternating),
        _ => unreachable!("exactly five original timeout fixtures"),
    }
}

#[test]
fn original_five_full_timeout_fixtures_are_resource_bounded() {
    const CHILD: &str = "REGEXITY_SELECTED_CPS_FULL_FIXTURE";
    if let Some(id) = env::var_os(CHILD) {
        full_fixture(
            id.to_str()
                .expect("test fixture must compile or produce the expected match")
                .parse()
                .expect("test fixture must compile or produce the expected match"),
        );
        return;
    }
    // A subprocess watchdog limits a regression's resources; it is not a
    // performance assertion, and timeout is a mandatory test failure.
    let mut failures = Vec::new();
    for id in 0..5 {
        let mut child = Command::new(
            env::current_exe().expect("test fixture must compile or produce the expected match"),
        )
        .args([
            "--exact",
            "original_five_full_timeout_fixtures_are_resource_bounded",
            "--nocapture",
        ])
        .env(CHILD, id.to_string())
        .spawn()
        .expect("test fixture must compile or produce the expected match");
        let deadline = Instant::now() + Duration::from_secs(30);
        let status = loop {
            if let Some(status) = child
                .try_wait()
                .expect("test fixture must compile or produce the expected match")
            {
                break status;
            }
            if Instant::now() >= deadline {
                child
                    .kill()
                    .expect("test fixture must compile or produce the expected match");
                break child
                    .wait()
                    .expect("test fixture must compile or produce the expected match");
            }
            thread::sleep(Duration::from_millis(20));
        };
        if !status.success() {
            failures.push((id, status));
        }
    }
    assert!(
        failures.is_empty(),
        "original full CPS fixtures failed or exceeded the resource watchdog: {failures:?}"
    );
}
