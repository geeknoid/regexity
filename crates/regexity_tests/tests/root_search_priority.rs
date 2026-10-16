//! Independent leftmost-first contracts for run restarts and bounded repetition.

#![allow(
    clippy::unwrap_used,
    reason = "test fixtures and independent regex oracle must compile"
)]

use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

fn compare<T: std::fmt::Debug + PartialEq>(
    failures: &mut Vec<String>,
    actual: T,
    expected: T,
    context: &str,
) {
    if actual != expected {
        failures.push(format!(
            "{context}: actual {actual:?}, expected {expected:?}"
        ));
    }
}

fn check(ours: &impl Regex<str>, reference: &regex::Regex, text: &str) {
    check_declared_slots(ours, reference, text, None);
}

fn check_declared_slots(
    ours: &impl Regex<str>,
    reference: &regex::Regex,
    text: &str,
    declared_slots: Option<usize>,
) {
    let declared_groups = |mut groups: Groups| {
        if let Some(slots) = declared_slots {
            assert_eq!(ours.captures_len(), slots);
            assert_eq!(reference.captures_len() + 1, slots);
            assert_eq!(groups.len() + 1, slots);
            groups.push(None);
        }
        groups
    };
    let context = format!("/{}/ on {text:?}", ours.as_str());
    let mut failures = Vec::new();
    let expected = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    compare(
        &mut failures,
        ours.find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected.clone(),
        &format!("ordered FindIter: {context}"),
    );
    compare(
        &mut failures,
        ours.count(text),
        expected.len(),
        &format!("Count: {context}"),
    );
    compare(
        &mut failures,
        ours.is_match(text),
        !expected.is_empty(),
        &format!("IsMatch: {context}"),
    );
    let expected_captures = reference
        .captures_iter(text)
        .map(|captures| {
            declared_groups(
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Groups>(),
            )
        })
        .collect::<Vec<_>>();
    compare(
        &mut failures,
        ours.captures_iter(text)
            .map(|captures| {
                declared_groups(
                    captures
                        .iter()
                        .map(|m| m.map(|m| (m.start(), m.end())))
                        .collect::<Groups>(),
                )
            })
            .collect::<Vec<_>>(),
        expected_captures,
        &format!("capture priority: {context}"),
    );
    let mut locations = ours.capture_locations();
    for from in text
        .char_indices()
        .map(|(at, _)| at)
        .chain(std::iter::once(text.len()))
    {
        let span = reference.find_at(text, from).map(|m| (m.start(), m.end()));
        compare(
            &mut failures,
            ours.find_at(text, from).map(|m| (m.start(), m.end())),
            span,
            &format!("FindAt {from}: {context}"),
        );
        let groups = reference.captures_at(text, from).map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Groups>()
        });
        compare(
            &mut failures,
            ours.captures_at(text, from).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Groups>()
            }),
            groups.clone(),
            &format!("CapturesAt {from}: {context}"),
        );
        compare(
            &mut failures,
            ours.captures_read_at(&mut locations, text, from)
                .map(|m| (m.start(), m.end())),
            span,
            &format!("reused capture locations {from}: {context}"),
        );
        if let Some(groups) = groups {
            for (group, expected) in groups.into_iter().enumerate() {
                compare(
                    &mut failures,
                    locations.get(group),
                    expected,
                    &format!("{context}, group {group}"),
                );
            }
            assert!(failures.is_empty(), "{}", failures.join("\n"));
        }
    }
}

fn corpus(ours: &impl Regex<str>) {
    corpus_declared_slots(ours, None);
}

fn corpus_declared_slots(ours: &impl Regex<str>, declared_slots: Option<usize>) {
    let reference = regex::Regex::new(ours.as_str()).unwrap();
    for text in [
        "",
        "a",
        "b",
        "c",
        "ab",
        "abc",
        "abcc",
        "abcabc",
        "ababc",
        "ababcabcc",
        "abcabccabc",
        "aabbc",
        "bbbbbcc",
        "xabcx",
        " abc\nabcc\nc",
        "\u{1f642}ab",
        "\u{e9}ab \u{1f642}ab\nab",
        "a\u{e9}b\nab",
        "\u{e9}c\u{1f642}c",
        "\u{e9}\u{e9}cc",
        "ab\n\u{1f642}ab\nab",
        "\n\n",
    ] {
        check_declared_slots(ours, &reference, text, declared_slots);
    }
}

macro_rules! contract {
    ($test:ident, $name:ident, $pattern:literal $(, $backend:ident)?) => {
        regex!($name, $pattern, dialect = Rust $(, force_backend = $backend)?);
        #[test]
        fn $test() {
            corpus(&$name);
        }
    };
}

contract!(word_restart, WordRestart, r"(\b.*a.*b)");
contract!(nonword_restart, NonwordRestart, r"(\B.*a.*b)");
contract!(line_restart, LineRestart, r"(?m)(^.*a.*b)");
contract!(text_start_restart, TextStartRestart, r"(\A.*a.*b)");
contract!(
    ascii_boundary_restart,
    AsciiBoundaryRestart,
    r"((?-u:\b).*a.*b)"
);
contract!(forced_cps_restart, CpsRestart, r"(\b.*a.*b)", Cps);
contract!(unconditional_run, Unconditional, r"(.*a.*b)");
contract!(unconditional_cps_run, UnconditionalCps, r"(.*a.*b)", Cps);
contract!(
    unconditional_boundary_run,
    UnconditionalBoundary,
    r"(.*a.*b)\b"
);
contract!(lazy_zero_two, LazyZeroTwo, r"(a|abc|b){0,2}?c");
contract!(greedy_zero_two, GreedyZeroTwo, r"(a|abc|b){0,2}c");
contract!(lazy_cps, LazyCps, r"(a|abc|b){0,2}?c", Cps);
contract!(lazy_nfa, LazyNfa, r"(a|abc|b){0,2}?c", Nfa);
contract!(lazy_dfa, LazyDfa, r"(a|abc|b){0,2}?c", Dfa);
contract!(greedy_nfa, GreedyNfa, r"(a|abc|b){0,2}c", Nfa);
contract!(greedy_dfa, GreedyDfa, r"(a|abc|b){0,2}c", Dfa);
regex!(ZeroCopies, r"(a|abc|b){0,0}?c", dialect = Rust);

#[test]
fn zero_copies() {
    // regex drops the zero-repeat group; regexity retains its declared slot.
    assert_eq!(ZeroCopies.captures_len(), 2);
    assert_eq!(ZeroCopies.capture_names().collect::<Vec<_>>(), [None, None]);
    assert_eq!(
        ZeroCopies
            .captures("c")
            .unwrap()
            .iter()
            .map(|capture| capture.map(|m| (m.start(), m.end())))
            .collect::<Groups>(),
        [Some((0, 1)), None]
    );
    corpus_declared_slots(&ZeroCopies, Some(2));
}
contract!(one_optional, OneOptional, r"(a|abc|b){0,1}?c");
contract!(five_optional, FiveOptional, r"(a|abc|b){0,5}?c");
contract!(one_mandatory, OneMandatory, r"(a|abc|b){1,2}?c");
contract!(two_mandatory, TwoMandatory, r"(a|abc|b){2,5}?c");
contract!(one_to_five_greedy, OneToFiveGreedy, r"(a|abc|b){1,5}c");
contract!(fixed_two, FixedTwo, r"(a|abc|b){2,2}?c");
contract!(nested_alternation, Nested, r"((a|ab)c|a|b){0,2}?c");
contract!(unicode_alternation, Unicode, r"(\x{e9}|\x{e9}c|c){0,2}?c");
contract!(nullable_ending, NullableEnding, r"(a|abc|b){0,2}?c?");
contract!(nullable_nfa, NullableNfa, r"(a|abc|b){0,2}?c?", Nfa);
contract!(onepass_compatible, OnePass, r"(a|b){0,2}?c", OnePass);

#[test]
fn mandatory_boundary_count_and_supplied_start_witnesses() {
    assert_eq!(WordRestart.count("\u{1f642}ab"), 1);
    assert_eq!(
        WordRestart
            .find_at("\u{e9}ab \u{1f642}ab\nab", 2)
            .map(|m| (m.start(), m.end())),
        Some((4, 11))
    );
    corpus(&WordRestart);
}

#[test]
fn mandatory_bounded_repeat_preserves_order_and_last_capture() {
    let reference = regex::Regex::new(r"(a|abc|b){0,2}?c").unwrap();
    assert_eq!(
        reference
            .find_iter("abcc")
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        [(0, 3), (3, 4)]
    );
    assert_eq!(
        reference
            .captures("abcc")
            .unwrap()
            .get(1)
            .map(|m| m.range()),
        Some(1..2)
    );
    check(&LazyZeroTwo, &reference, "abcc");
}

#[test]
fn mandatory_bounded_cps_priority() {
    let reference = regex::Regex::new(r"(a|abc|b){0,2}?c").unwrap();
    check(&LazyCps, &reference, "abcc");
}

#[test]
fn mandatory_bounded_nfa_priority() {
    let reference = regex::Regex::new(r"(a|abc|b){0,2}?c").unwrap();
    check(&LazyNfa, &reference, "abcc");
}

#[test]
fn mandatory_bounded_dfa_priority() {
    let reference = regex::Regex::new(r"(a|abc|b){0,2}?c").unwrap();
    check(&LazyDfa, &reference, "abcc");
}

#[test]
fn exhaustive_short_bounded_priority() {
    let mut texts = vec![String::new()];
    let mut layer = vec![String::new()];
    for _ in 0..4 {
        layer = layer
            .into_iter()
            .flat_map(|prefix| {
                ['a', 'b', 'c'].into_iter().map(move |ch| {
                    let mut text = prefix.clone();
                    text.push(ch);
                    text
                })
            })
            .collect();
        texts.extend(layer.iter().cloned());
    }
    fn exhaustive(matcher: &impl Regex<str>, texts: &[String]) {
        let oracle = regex::Regex::new(matcher.as_str()).unwrap();
        for text in texts {
            check(matcher, &oracle, text);
        }
    }
    exhaustive(&LazyZeroTwo, &texts);
    exhaustive(&GreedyZeroTwo, &texts);
    exhaustive(&LazyNfa, &texts);
    exhaustive(&LazyDfa, &texts);
    exhaustive(&Nested, &texts);
}

regex!(Lookahead, r"((?=a).*a.*b)", dialect = Pcre);
regex!(Lookbehind, r"((?<=x).*a.*b)", dialect = Pcre);

#[test]
fn assertion_dependent_lookaround_retries_inside_the_run() {
    assert_eq!(Lookahead.count("\u{1f642}ab"), 1);
    assert_eq!(Lookahead.find("\u{1f642}ab").map(|m| m.range()), Some(4..6));
    assert_eq!(Lookbehind.count("yxab"), 1);
    assert_eq!(Lookbehind.find("yxab").map(|m| m.range()), Some(2..4));
    assert_eq!(
        Lookbehind
            .captures("yxab")
            .unwrap()
            .get(1)
            .map(|m| m.range()),
        Some(2..4)
    );
}

#[test]
fn concurrent_restarts_and_nfa_capture_histories_are_independent() {
    let barrier = std::sync::Barrier::new(4);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                let boundary = regex::Regex::new(WordRestart.as_str()).unwrap();
                let bounded = regex::Regex::new(LazyNfa.as_str()).unwrap();
                for _ in 0..8 {
                    check(&WordRestart, &boundary, "\u{e9}ab \u{1f642}ab\nab");
                    check(&LazyNfa, &bounded, "abcc ababcabcc");
                }
            });
        }
    });
}
