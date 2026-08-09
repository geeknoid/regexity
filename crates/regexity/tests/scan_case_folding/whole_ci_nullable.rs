//! Independent public contracts for complete CI literals and nullable captures.
#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "heldout assertions use independently compiled Rust regex oracles"
)]

use std::thread;

use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

fn groups<R: Regex>(re: &R, haystack: &str, start: usize) -> Option<Groups> {
    re.captures_at(haystack, start).map(|captures| {
        (0..captures.len())
            .map(|group| captures.get(group).map(|m| (m.start(), m.end())))
            .collect()
    })
}

fn equivalent<R: Regex>(re: &R, haystacks: &[&str]) {
    let oracle = regex::Regex::new(re.as_str())
        .expect("test fixture must compile or produce the expected match");
    let mut locations = re.capture_locations();
    for &haystack in haystacks {
        let label = (re.as_str(), haystack);
        assert_eq!(
            re.is_match(haystack),
            oracle.is_match(haystack),
            "{label:?}"
        );
        assert_eq!(
            re.find_iter(haystack)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            oracle
                .find_iter(haystack)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            "{label:?}"
        );
        assert_eq!(
            re.captures_iter(haystack)
                .map(|caps| {
                    (0..caps.len())
                        .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                        .collect::<Groups>()
                })
                .collect::<Vec<_>>(),
            oracle
                .captures_iter(haystack)
                .map(|caps| {
                    caps.iter()
                        .map(|m| m.map(|m| (m.start(), m.end())))
                        .collect::<Groups>()
                })
                .collect::<Vec<_>>(),
            "{label:?}"
        );
        assert_eq!(
            re.count(haystack),
            oracle.find_iter(haystack).count(),
            "{label:?}"
        );
        for start in (0..=haystack.len()).filter(|&at| haystack.is_char_boundary(at)) {
            let expected = oracle.captures_at(haystack, start).map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            });
            assert_eq!(groups(re, haystack, start), expected, "{label:?}@{start}");
            let expected_span = oracle
                .find_at(haystack, start)
                .map(|m| (m.start(), m.end()));
            assert_eq!(
                re.find_at(haystack, start).map(|m| (m.start(), m.end())),
                expected_span,
                "{label:?}@{start}"
            );
            assert_eq!(
                re.is_match_at(haystack, start),
                expected_span.is_some(),
                "{label:?}@{start}"
            );
            assert_eq!(
                re.captures_read_at(&mut locations, haystack, start)
                    .map(|m| (m.start(), m.end())),
                expected_span,
                "{label:?}@{start}"
            );
            if let Some(expected) = expected {
                assert_eq!(
                    (0..re.captures_len())
                        .map(|i| locations.get(i))
                        .collect::<Groups>(),
                    expected,
                    "reused capture buffer: {label:?}@{start}"
                );
            }
        }
    }
}

fn beyond_end<R: Regex>(re: &R, haystack: &str) {
    let mut locations = re.capture_locations();
    for start in [haystack.len() + 1, usize::MAX - 1, usize::MAX] {
        assert!(!re.is_match_at(haystack, start), "{start}");
        assert!(re.find_at(haystack, start).is_none(), "{start}");
        assert!(re.captures_at(haystack, start).is_none(), "{start}");
        assert!(
            re.captures_read_at(&mut locations, haystack, start)
                .is_none(),
            "{start}"
        );
    }
}

fn whole_literal<R: Regex>(re: &R, literal: &str) {
    assert!([33, 65, 68].contains(&literal.len()));
    let upper = literal.to_ascii_uppercase();
    let mut decoys = Vec::new();
    // Every suffix position must be checked, not only a selected short prefix.
    for at in 0..literal.len() {
        let mut decoy = literal.to_owned();
        decoy.replace_range(at..=at, "!");
        decoys.push(decoy);
    }
    for decoy in &decoys {
        equivalent(re, &[decoy]);
    }
    for end in 0..literal.len() {
        equivalent(re, &[&literal[..end]]);
    }
    for offset in [0, 1, 15, 16, 31, 32, 33, 63, 64, 65, 127, 128] {
        let haystack = format!("{}{}|{}|{}", ".".repeat(offset), decoys[32], upper, literal);
        equivalent(re, &[&haystack, "", &upper, &decoys[0], literal]);
    }
    equivalent(re, &[&format!("\u{e9}{upper}\u{1f642}{literal}"), literal]);
    beyond_end(re, literal);
    beyond_end(re, "");
    assert_eq!(
        re.static_captures_len(),
        regex::Regex::new(re.as_str())
            .expect("test fixture must compile or produce the expected match")
            .static_captures_len()
    );
}

macro_rules! whole_case {
    ($module:ident, $pattern:literal, $literal:literal) => {
        mod $module {
            use super::*;
            regex!(pub(super) Automatic, $pattern, dialect = Rust);
            regex!(pub(super) OnePass, $pattern, dialect = Rust, force_backend = OnePass);

            #[test]
            fn automatic_complete_literal() {
                whole_literal(&Automatic, $literal);
            }

            #[test]
            fn forced_onepass_complete_literal() {
                whole_literal(&OnePass, $literal);
            }
        }
    };
}

whole_case!(
    direct_width33,
    r"(?i-u:(?P<outer>(abcdefghijklmnop)(abcdefghijklmnop))(?P<tail>q))",
    "abcdefghijklmnopabcdefghijklmnopq"
);
whole_case!(
    direct_width68,
    r"(?i-u:((abcdefghijklmnop)(abcdefghijklmnop))((abcdefghijklmnop)(abcdefghijklmnop))(qrst))",
    "abcdefghijklmnopabcdefghijklmnopabcdefghijklmnopabcdefghijklmnopqrst"
);
whole_case!(
    width33,
    r"(?i-u:(?P<outer>(abcdefghijklmnop)()(abcdefghijklmnop))(?P<tail>q))",
    "abcdefghijklmnopabcdefghijklmnopq"
);
whole_case!(
    width65,
    r"(?i-u:((abcdefghijklmnop)(abcdefghijklmnop))((abcdefghijklmnop)(abcdefghijklmnop))(q))",
    "abcdefghijklmnopabcdefghijklmnopabcdefghijklmnopabcdefghijklmnopq"
);
whole_case!(
    width68,
    r"(?i-u:((abcdefghijklmnop)(abcdefghijklmnop))((abcdefghijklmnop)(abcdefghijklmnop))(qrst)())",
    "abcdefghijklmnopabcdefghijklmnopabcdefghijklmnopabcdefghijklmnopqrst"
);

macro_rules! nullable_case {
    ($module:ident, $pattern:literal) => {
        mod $module {
            use super::*;
            regex!(pub(super) Automatic, $pattern, dialect = Rust);
            regex!(pub(super) OnePass, $pattern, dialect = Rust, force_backend = OnePass);
            regex!(Reverse, $pattern, dialect = Rust, force_backend = Reverse);
            regex!(Nfa, $pattern, dialect = Rust, force_backend = Nfa);

            fn check<R: Regex>(re: &R) {
                equivalent(
                    re,
                    &[
                        "aaab", "", "b", "a", "aa", "aaa", "ba", "baa", "aab",
                        "abab", "\n", "a\n", "\u{e9}a", "\u{1f642}b", "",
                    ],
                );
                beyond_end(re, "");
                beyond_end(re, "ba");
            }

            #[test]
            fn automatic() {
                check(&Automatic);
            }
            #[test]
            fn forced_onepass() {
                check(&OnePass);
            }
            #[test]
            fn forced_reverse() {
                check(&Reverse);
            }
            #[test]
            fn forced_nfa() {
                check(&Nfa);
            }
        }
    };
}

nullable_case!(star, r"(a?)*\z");
nullable_case!(plus, r"(a?)+\z");
nullable_case!(minimum_two, r"(a?){2,}\z");
nullable_case!(minimum_three, r"(a?){3,}\z");
nullable_case!(bounded_two, r"(a?){2,3}\z");
nullable_case!(bounded_three, r"(a?){3,4}\z");
nullable_case!(lazy_star, r"(a?)*?\z");
nullable_case!(lazy_plus, r"(a?)+?\z");
nullable_case!(lazy_minimum_two, r"(a?){2,}?\z");
nullable_case!(lazy_minimum_three, r"(a?){3,}?\z");
nullable_case!(nested, r"((a?)*)\z");
nullable_case!(nested_lazy, r"((a?)+?){2,3}\z");
nullable_case!(alternative_empty, r"((a)|())*\z");
nullable_case!(assertion_body, r"((?:a|(?m:$)))*\z");
nullable_case!(boundary_body, r"((?:a|\b)){3,}\z");

regex!(
    PcreStar,
    r"(a?)*\z",
    dialect = Pcre,
    force_backend = OnePass
);
regex!(
    PcreReverse,
    r"(a?)*\z",
    dialect = Pcre,
    force_backend = Reverse
);
regex!(PcreAutomatic, r"(a?)*\z", dialect = Pcre);

#[test]
fn explicit_pcre_retains_legacy_nullable_capture_priority() {
    for (haystack, expected) in [
        ("", vec![Some((0, 0)), None]),
        ("b", vec![Some((1, 1)), None]),
        ("a", vec![Some((0, 1)), Some((0, 1))]),
        ("aa", vec![Some((0, 2)), Some((1, 2))]),
    ] {
        assert_eq!(groups(&PcreStar, haystack, 0), Some(expected.clone()));
        assert_eq!(groups(&PcreAutomatic, haystack, 0), Some(expected.clone()));
        assert_eq!(groups(&PcreReverse, haystack, 0), Some(expected));
    }
}

macro_rules! decline_case {
    ($name:ident, $pattern:literal, $haystacks:expr) => {
        #[test]
        fn $name() {
            regex!(Automatic, $pattern, dialect = Rust);
            regex!(
                RequestedOnePass,
                $pattern,
                dialect = Rust,
                force_backend = OnePass
            );
            equivalent(&Automatic, $haystacks);
            equivalent(&RequestedOnePass, $haystacks);
        }
    };
}

decline_case!(
    unicode_fold_orbits_keep_variable_byte_captures,
    r"(?i:(k)(s))(a)(b)(c)",
    &["", "KSabc", "\u{212a}\u{17f}abc", "x\u{212a}Sabc", "ksab!"]
);
decline_case!(
    word_context_is_not_erased,
    r"(?i-u:(abc))\b",
    &["abc", "abcx ABC!", "abc_", "xabc", "abc\u{e9}", ""]
);
decline_case!(
    end_context_is_not_erased,
    r"(?i-u:(abc))\z",
    &["abc", "ABCabc", "abc\n", "abc!", ""]
);
decline_case!(
    variable_capture_width_is_preserved,
    r"(?i-u:(abc))(d?)",
    &["abcd", "ABCdd", "abc ABCd", "abc!", ""]
);
decline_case!(
    lazy_capture_priority_is_preserved,
    r"(?i-u:(abc))(d+?)",
    &["abcdddd", "ABCd ABCddd", "abc", ""]
);
decline_case!(
    alternation_capture_participation_is_preserved,
    r"(?i-u:((ab)|(abc)))",
    &["abc", "AB abC", "ab", "a", ""]
);
decline_case!(
    repeated_capture_records_last_iteration,
    r"(?i-u:(ab)){2}",
    &["abab", "ABabABab", "aba", "ababab", ""]
);

regex!(
    ResetCapture,
    r"(?i-u:(abc))\K(d)",
    dialect = Pcre,
    force_backend = OnePass
);

#[test]
fn reset_keeps_consumed_capture_outside_reported_match() {
    assert_eq!(
        groups(&ResetCapture, "xxABCd", 0),
        Some(vec![Some((5, 6)), Some((2, 5)), Some((5, 6))])
    );
    assert!(ResetCapture.find("ABC!").is_none());
    assert!(!ResetCapture.is_match("ABC"));
    assert_eq!(
        ResetCapture
            .find_at("xxABCd", 3)
            .map(|m| (m.start(), m.end())),
        None
    );
    let mut locations = ResetCapture.capture_locations();
    assert!(ResetCapture.captures_read(&mut locations, "ABCd").is_some());
    assert_eq!(locations.get(0), Some((3, 4)));
    assert_eq!(locations.get(1), Some((0, 3)));
}

#[test]
fn shared_whole_literal_and_nullable_matchers_are_thread_safe() {
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..16 {
                    equivalent(
                        &direct_width68::OnePass,
                        &[
                            "ABCDEFGHIJKLMNOPABCDEFGHIJKLMNOPABCDEFGHIJKLMNOPABCDEFGHIJKLMNOPQRST",
                            "abcdefghijklmnopabcdefghijklmnopabcdefghijklmnopabcdefghijklmnopqrs!",
                            "",
                        ],
                    );
                    equivalent(&star::Automatic, &["a", "", "b", "aa"]);
                    equivalent(&minimum_three::OnePass, &["", "a", "b", "aa"]);
                }
            });
        }
    });
}
