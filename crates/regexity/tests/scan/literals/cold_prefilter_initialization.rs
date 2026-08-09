//! Independent byte-oracle and native generated-matcher prefilter contracts.

use std::thread;

use regexity::{_private::helpers::Prefilter, Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};
use std::panic;

#[path = "../../../../regexity_macros_impl/tests/support/selected_count.rs"]
mod selected_count;
#[macro_use]
#[path = "../../support/prefix_guard_expression.rs"]
mod expression;

macro_rules! canonical_matchers {
    ($pattern:literal) => {
        const CANONICAL: &str = $pattern;
        regex!(Canonical, $pattern, dialect = Rust);
        regex!(ColdCanonical, $pattern, dialect = Rust);
    };
}
with_prefix_guard_expression!(canonical_matchers);

const GENERIC: &str = r"(prefix-stone.*[ab].*z|marker-steel.*[xy].*w|prefix-stone.*[uv].*q)";
const CONTEXT: &str = r"(?m:\b(prefix-stone.*[ab].*z|marker-steel.*[xy].*w)$)";
const UNICODE: &str =
    r"(\x{e9}\x{4e2d}\x{1f642}-stone.*[ab].*z|\x{1f642}\x{4e2d}\x{e9}-steel.*[xy].*w)";

regex!(
    GenericDfa,
    r"(prefix-stone.*[ab].*z|marker-steel.*[xy].*w|prefix-stone.*[uv].*q)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    GenericCps,
    r"(prefix-stone.*[ab].*z|marker-steel.*[xy].*w|prefix-stone.*[uv].*q)",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    ContextDfa,
    r"(?m:\b(prefix-stone.*[ab].*z|marker-steel.*[xy].*w)$)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    UnicodeDfa,
    r"(\x{e9}\x{4e2d}\x{1f642}-stone.*[ab].*z|\x{1f642}\x{4e2d}\x{e9}-steel.*[xy].*w)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    GenericBytes,
    r"(?-u:(prefix-stone.*[ab].*z|marker-steel.*[xy].*w))",
    bytes,
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    PriorityDfa,
    r"(abcdefgh(?P<first>.*[ab].*z)|abcdef(?P<second>.*[ab].*z))",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    PriorityCps,
    r"(abcdefgh(?P<first>.*[ab].*z)|abcdef(?P<second>.*[ab].*z))",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    AbsoluteDfa,
    r"\A(prefix-stone.*[ab].*z|marker-steel.*[xy].*w)\z",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    Credential,
    r"(?:^|[^A-Za-z0-9])(?:AKIA[A-Z0-9]{16}|ASIA[A-Z0-9]{16}|ghp_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{40,60}|xoxb-[0-9]{10,13}-[0-9]{10,13}-[A-Za-z0-9]{24}|AIza[0-9A-Za-z_-]{35}|sk_live_[0-9A-Za-z]{24}|SG\.[A-Za-z0-9_-]{22}\.[A-Za-z0-9_-]{43})",
    dialect = Rust
);

fn canonical_number() -> &'static str {
    concat!(
        " # Match numbers\n",
        "                    \n",
        "                        -12.5e+2  # Floats or scientific notation\n",
        "                    \n",
        "                ",
    )
}

fn literal_start(patterns: &[&str], bytes: &[u8], from: usize) -> Option<usize> {
    (from..=bytes.len()).find(|&start| {
        patterns
            .iter()
            .any(|pattern| bytes[start..].starts_with(pattern.as_bytes()))
    })
}

fn check_prefilter(patterns: &[&str], samples: &[Vec<u8>]) {
    let prefilter = Prefilter::new(patterns, false);
    for bytes in samples {
        for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
            assert_eq!(
                prefilter.find(bytes, from),
                literal_start(patterns, bytes, from),
                "patterns={patterns:?}, bytes={bytes:?}, from={from}"
            );
        }
    }
}

fn literal_samples(patterns: &[&str]) -> Vec<Vec<u8>> {
    let mut samples = vec![vec![], b"absent".to_vec(), vec![0xff, 0x80, 0xc0]];
    for first in patterns {
        for second in patterns {
            for separator in ["", "/", "a", "\u{e9}\u{4e2d}\u{1f642}"] {
                for padding in [0, 1, 15, 16, 31, 32, 63, 64, 127, 256] {
                    let mut bytes = vec![b'a'; padding];
                    bytes.extend_from_slice(first.as_bytes());
                    bytes.extend_from_slice(separator.as_bytes());
                    bytes.extend_from_slice(second.as_bytes());
                    samples.push(bytes.clone());
                    bytes.insert(0, 0xff);
                    bytes.push(0x80);
                    samples.push(bytes);
                }
            }
        }
        for end in 0..first.len() {
            samples.push(first.as_bytes()[..end].to_vec());
        }
    }
    samples
}

#[test]
fn two_long_literals_use_earliest_start_not_first_completed_needle() {
    for patterns in [
        ["abcdefghij", "defg"],
        ["defg", "abcdefghij"],
        ["abcde", "bcdefghij"],
        ["qabcdefghij", "abcde"],
        ["aaaaaz", "zaaaaa"],
        ["long-prefix-one", "long-prefix-two"],
    ] {
        check_prefilter(&patterns, &literal_samples(&patterns));
    }
}

#[test]
fn equal_prefix_suffix_and_differing_probe_offsets_preserve_candidates() {
    for patterns in [
        ["abcdef", "abcdef"],
        ["abcdef", "abcdefgh"],
        ["abcdefgh", "abcdef"],
        ["aaaaaqaaaaaa", "qaaaaa"],
        ["qaaaaa", "aaaaaqaaaaaa"],
        ["abcq", "qabcq"],
        ["qabc", "abcq"],
        ["ababababq", "babq"],
    ] {
        check_prefilter(&patterns, &literal_samples(&patterns));
    }
}

#[test]
fn reused_literal_set_preserves_ordered_span_and_pattern_id_contract() {
    for patterns in [
        ["abcdefghij", "defg"],
        ["defg", "abcdefghij"],
        ["abcdef", "abcdefgh"],
        ["abcdefgh", "abcdef"],
        ["abcdef", "abcdef"],
        ["aaaaaqaaaaaa", "qaaaaa"],
        ["qaaaaa", "aaaaaqaaaaaa"],
        ["\u{e9}\u{4e2d}\u{1f642}", "\u{4e2d}\u{1f642}"],
        ["long-prefix-one", "long-prefix-two"],
    ] {
        let set = regexity::_private::helpers::LiteralSet::new(&patterns, false);
        for bytes in literal_samples(&patterns) {
            let find = |from: usize| {
                (from..=bytes.len()).find_map(|start| {
                    patterns.iter().enumerate().find_map(|(id, pattern)| {
                        bytes[start..].starts_with(pattern.as_bytes()).then_some((
                            start,
                            start + pattern.len(),
                            id,
                        ))
                    })
                })
            };
            for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
                let expected = find(from);
                assert_eq!(
                    set.find_pattern(&bytes, from),
                    expected,
                    "{patterns:?} {bytes:?} {from}"
                );
                assert_eq!(
                    set.find(&bytes, from),
                    expected.map(|(start, end, _)| (start, end))
                );
            }
            let mut from = 0;
            let mut expected_count = 0;
            while let Some((_, end, _)) = find(from) {
                expected_count += 1;
                from = end;
            }
            assert_eq!(set.count(&bytes), expected_count);
        }
    }
}

#[test]
fn unicode_needles_and_invalid_utf8_haystacks_keep_byte_offsets() {
    for patterns in [
        ["\u{e9}-needle", "\u{4e2d}-needle"],
        ["\u{1f642}-needle", "needle-\u{e9}\u{4e2d}\u{1f642}"],
        ["\u{e9}\u{4e2d}\u{1f642}", "\u{4e2d}\u{1f642}"],
        ["\0long\0needle", "other\0needle"],
    ] {
        check_prefilter(&patterns, &literal_samples(&patterns));
    }
}

#[test]
fn empty_set_and_empty_needles_preserve_existing_candidate_contract() {
    for patterns in [
        &[][..],
        &["single"][..],
        &["a", "b"][..],
        &["one", "two", "three"][..],
    ] {
        check_prefilter(patterns, &literal_samples(patterns));
    }
    // An empty needle matches at every byte, so the prefilter reports the
    // requested byte. Upstream LeftmostFirst can report a later candidate.
    for patterns in [["", "long-needle"], ["long-needle", ""], ["", ""]] {
        let prefilter = Prefilter::new(&patterns, false);
        for bytes in literal_samples(&patterns) {
            for from in 0..=bytes.len() {
                assert_eq!(prefilter.find(&bytes, from), Some(from));
            }
            assert_eq!(prefilter.find(&bytes, bytes.len() + 1), None);
            assert_eq!(prefilter.find(&bytes, usize::MAX), None);
        }
    }
}

#[test]
fn dense_false_probes_and_long_absent_tails_do_not_drop_matches() {
    for patterns in [
        ["aaaaaqaaaaaa", "qaaaaa"],
        ["common-prefix-long-one", "common-prefix-long-two"],
    ] {
        let mut samples = literal_samples(&patterns);
        for byte in [b'a', b'q', b'-', 0x80] {
            for len in [511, 512, 4097] {
                let mut bytes = vec![byte; len];
                samples.push(bytes.clone());
                bytes.extend_from_slice(patterns[0].as_bytes());
                bytes.extend_from_slice(patterns[1].as_bytes());
                samples.push(bytes);
            }
        }
        check_prefilter(&patterns, &samples);
    }
}

fn check_text(ours: &impl Regex, pattern: &str, text: &str) {
    let reference = regex::Regex::new(pattern).expect("independent Rust regex");
    assert_eq!(ours.count(text), reference.find_iter(text).count());
    assert_eq!(
        ours.find_iter(text).map(|m| m.range()).collect::<Vec<_>>(),
        reference
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        "{pattern:?} {text:?}"
    );
    for from in (0..=text.len() + 1)
        .filter(|&from| from > text.len() || text.is_char_boundary(from))
        .chain([usize::MAX])
    {
        let expected = if from > text.len() {
            None
        } else {
            reference.find_at(text, from).map(|m| m.range())
        };
        assert_eq!(ours.find_at(text, from).map(|m| m.range()), expected);
        assert_eq!(ours.is_match_at(text, from), expected.is_some());
        let actual = ours.captures_at(text, from).map(|caps| {
            (0..ours.captures_len())
                .map(|group| caps.get(group).map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        let expected = if from > text.len() {
            None
        } else {
            reference.captures_at(text, from).map(|caps| {
                (0..reference.captures_len())
                    .map(|group| caps.get(group).map(|m| m.range()))
                    .collect::<Vec<_>>()
            })
        };
        assert_eq!(actual, expected, "{pattern:?} {text:?} from={from}");
        let mut locations = ours.capture_locations();
        let found = ours.captures_read_at(&mut locations, text, from);
        assert_eq!(
            found.map(|m| m.range()),
            expected.as_ref().and_then(|groups| groups[0].clone())
        );
        // Capture buffers have no specified contents after an unsuccessful search.
        if let Some(groups) = expected {
            for (group, span) in groups.into_iter().enumerate() {
                assert_eq!(
                    locations.get(group),
                    span.map(|span| (span.start, span.end))
                );
            }
        }
    }
}

#[test]
fn generated_dfa_and_cps_preserve_captures_backtracking_and_offsets() {
    let fragments = [
        "",
        "prefix-stone",
        "marker-steel",
        "prefix-stoneabz",
        "prefix-stoneuvq",
        "marker-steelxyw",
        "prefix-stonez",
        "marker-steelw",
        "prefix-stoneamarker-steelxywz",
        "\u{e9}\u{4e2d}\u{1f642}",
        "\n",
        "\0",
        "!",
    ];
    for first in fragments {
        for second in fragments {
            let text = format!("{first}{second}");
            check_text(&GenericDfa, GENERIC, &text);
            check_text(&GenericCps, GENERIC, &text);
        }
    }
}

#[test]
fn generated_verifiers_keep_original_word_line_and_terminal_context() {
    for text in [
        "",
        "prefix-stoneabz",
        "xprefix-stoneabz",
        " prefix-stoneabz",
        "prefix-stoneabz!",
        "prefix-stoneabz\nmarker-steelxyw",
        "xprefix-stoneabz\n marker-steelxyw\n",
        "\u{e9}prefix-stoneabz\n\u{1f642}marker-steelxyw",
        "prefix-stoneabz\0marker-steelxyw",
    ] {
        check_text(&ContextDfa, CONTEXT, text);
    }
}

#[test]
fn generated_unicode_candidates_use_two_three_and_four_byte_scalars() {
    for text in [
        "",
        "\u{e9}\u{4e2d}\u{1f642}-stoneabz",
        "\u{1f642}\u{4e2d}\u{e9}-steelxyw",
        "!\u{e9}\u{4e2d}\u{1f642}-stonez \u{1f642}\u{4e2d}\u{e9}-steelxyw",
        "\u{e9}\u{4e2d}\u{1f642}-stoneabz\n\u{1f642}\u{4e2d}\u{e9}-steelxyw",
    ] {
        check_text(&UnicodeDfa, UNICODE, text);
    }
}

#[test]
fn overlapping_prefixes_preserve_branch_priority_and_greedy_capture_ends() {
    for text in [
        "",
        "abcdefghabz",
        "abcdefabz",
        "abcdefghabzabcdefabz",
        "abcdefghabz\nabcdefabz",
        "abcdefghz abcdefabz",
        "\u{1f642}abcdefghabz",
    ] {
        check_text(&PriorityDfa, PriorityDfa.as_str(), text);
        check_text(&PriorityCps, PriorityCps.as_str(), text);
    }
}

#[test]
fn absolute_anchors_are_not_reinterpreted_at_candidate_or_requested_offset() {
    for text in [
        "",
        "prefix-stoneabz",
        "marker-steelxyw",
        "xprefix-stoneabz",
        "prefix-stoneabz\n",
        "\nprefix-stoneabz",
        "prefix-stoneabz!marker-steelxyw",
    ] {
        check_text(&AbsoluteDfa, AbsoluteDfa.as_str(), text);
    }
}

#[test]
fn generated_bytes_accept_invalid_utf8_at_every_offset() {
    let pattern = r"(?-u:(prefix-stone.*[ab].*z|marker-steel.*[xy].*w))";
    let reference = regex::bytes::Regex::new(pattern).expect("independent byte regex");
    for text in [
        &b""[..],
        &b"\xffprefix-stonea\x80z\xfe"[..],
        &b"marker-steelx\xc0w\nprefix-stoneabz"[..],
        &b"\x80prefix-stonez\xffmarker-steelxyw"[..],
        &b"\0\xff\x80"[..],
    ] {
        assert_eq!(GenericBytes.count(text), reference.find_iter(text).count());
        for from in (0..=text.len() + 1).chain([usize::MAX]) {
            let expected = if from > text.len() {
                None
            } else {
                reference.find_at(text, from).map(|m| m.range())
            };
            assert_eq!(
                GenericBytes.find_at(text, from).map(|m| m.range()),
                expected
            );
            assert_eq!(GenericBytes.is_match_at(text, from), expected.is_some());
            let actual = GenericBytes.captures_at(text, from).map(|caps| {
                (0..GenericBytes.captures_len())
                    .map(|group| caps.get(group).map(|m| m.range()))
                    .collect::<Vec<_>>()
            });
            let expected = if from > text.len() {
                None
            } else {
                reference.captures_at(text, from).map(|caps| {
                    (0..reference.captures_len())
                        .map(|group| caps.get(group).map(|m| m.range()))
                        .collect::<Vec<_>>()
                })
            };
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn text_interior_utf8_offsets_obey_documented_panic_contract() {
    let text = "\u{e9}\u{4e2d}\u{1f642}prefix-stoneabz";
    for from in (0..text.len()).filter(|&from| !text.is_char_boundary(from)) {
        {
            panic::catch_unwind(|| GenericDfa.find_at(text, from))
                .expect_err("operation must reject the invalid input");
        };
        {
            panic::catch_unwind(|| GenericDfa.captures_at(text, from))
                .expect_err("operation must reject the invalid input");
        };
        {
            panic::catch_unwind(|| GenericDfa.is_match_at(text, from))
                .expect_err("operation must reject the invalid input");
        };
    }
}

#[test]
fn cold_first_operation_is_count_without_prior_search_or_warming() {
    let text = canonical_number();
    let expected = regex::Regex::new(CANONICAL)
        .expect("independent reference")
        .find_iter(text)
        .count();
    assert!(expected > 0);
    assert_eq!(ColdCanonical.count(text), expected);
}

#[test]
fn actual_public_count_binding_reaches_two_long_literal_prefilter() {
    let (tokens, facts) = RegexBuilder::new("ColdLiteralRoute", CANONICAL)
        .dialect(Dialect::Rust)
        .build_reporting()
        .expect("same native matcher fixture compiles");
    assert_eq!(facts.operations.count().backends.chosen, PlanBackend::Dfa);
    // The count walk scans its idle start state for the two literals itself,
    // so the count body calls the table walk without a separate prefilter.
    let all = tokens.to_string();
    let body = selected_count::body(tokens, "ColdLiteralRoute");
    assert!(body.contains("count_f_find_end (bytes , from"), "{body}");
    assert!(!body.contains("find_end_prefiltered ("), "{body}");
    assert!(
        all.contains(
            r#"Prefilter :: new (& ["\n                    # Match colors\n                    " , " # Match numbers\n                    \n                        "] , false)"#
        ),
        "{all}"
    );
    for text in ["", "#123 rgb(1,2,3) 123", CANONICAL, canonical_number()] {
        check_text(&Canonical, CANONICAL, text);
    }
    let text = format!(
        "\u{e9}\u{4e2d}\u{1f642} # Match numbers\n!{}!{}",
        canonical_number(),
        canonical_number()
    );
    check_text(&Canonical, CANONICAL, &text);
}

#[test]
fn original_credential_pattern_retains_near_miss_and_positive_parity() {
    let near_miss = concat!(
        "prefix AKIA0123456789ABCDE! ghp_0123456789abcdefghijklmnopqrstuvw! ",
        "xoxb-1234567890-1234567890-abcdefghijklmnopqrstuvw! "
    );
    for text in [
        String::new(),
        near_miss.to_owned(),
        near_miss.repeat(4),
        format!("!AKIA{}!", "0".repeat(16)),
        format!("\u{e9}!ghp_{}!", "a".repeat(36)),
        format!("xAKIA{} !ASIA{}", "0".repeat(16), "0".repeat(16)),
        format!("{near_miss}!github_pat_{}!", "a_".repeat(24)),
    ] {
        check_text(&Credential, Credential.as_str(), &text);
    }
}

#[test]
fn shared_prefilter_is_safe_for_concurrent_readers() {
    let patterns = ["long-prefix-one", "long-prefix-two"];
    let prefilter = Prefilter::new(&patterns, false);
    thread::scope(|scope| {
        for worker in 0..4 {
            let prefilter = &prefilter;
            scope.spawn(move || {
                for padding in 0..64 {
                    let text = format!("{}{}", "/".repeat(padding), patterns[worker % 2]);
                    for from in 0..=text.len() + 1 {
                        assert_eq!(
                            prefilter.find(text.as_bytes(), from),
                            literal_start(&patterns, text.as_bytes(), from)
                        );
                    }
                }
            });
        }
    });
}
