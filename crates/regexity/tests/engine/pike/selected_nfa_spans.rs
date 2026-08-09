//! Public contracts for capture-erased searches beside tagged NFA captures.

#![allow(
    missing_docs,
    clippy::unwrap_used,
    clippy::too_many_lines,
    reason = "independent differential integration tests"
)]

use std::thread;

use regexity::{Regex, regex};
use std::iter;

type Spans = Vec<Option<(usize, usize)>>;

fn groups(captures: &regexity::Captures<'_>) -> Spans {
    captures
        .iter()
        .map(|m| m.map(|m| (m.start(), m.end())))
        .collect()
}

fn parity<R: Regex>(ours: &R, reference: &regex::Regex, text: &str, offsets: &[usize]) {
    let context = (ours.as_str(), text.len());
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(ours.is_match(text), reference.is_match(text), "{context:?}");
    assert_eq!(
        ours.find(text).map(|m| (m.start(), m.end())),
        expected.first().copied(),
        "{context:?}"
    );
    assert_eq!(
        ours.find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected,
        "{context:?}"
    );
    assert_eq!(ours.count(text), expected.len(), "{context:?}");
    assert_eq!(
        ours.count_span_bytes(text),
        expected.iter().map(|(s, e)| e - s).sum::<usize>(),
        "{context:?}"
    );
    let expected_captures: Vec<Spans> = reference
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(
        ours.captures_iter(text)
            .map(|caps| groups(&caps))
            .collect::<Vec<_>>(),
        expected_captures,
        "{context:?}"
    );
    assert_eq!(
        ours.captures(text).as_ref().map(groups),
        expected_captures.first().cloned(),
        "{context:?}"
    );
    assert_eq!(
        ours.capture_names().collect::<Vec<_>>(),
        reference.capture_names().collect::<Vec<_>>()
    );
    let mut locations = ours.capture_locations();
    for &at in offsets.iter().chain(offsets.iter().rev()) {
        let expected_span = reference.find_at(text, at).map(|m| (m.start(), m.end()));
        let expected_groups: Option<Spans> = reference.captures_at(text, at).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        });
        assert_eq!(
            ours.find_at(text, at).map(|m| (m.start(), m.end())),
            expected_span,
            "{context:?}, at={at}"
        );
        assert_eq!(
            ours.is_match_at(text, at),
            reference.is_match_at(text, at),
            "{context:?}, at={at}"
        );
        assert_eq!(
            ours.captures_at(text, at).as_ref().map(groups),
            expected_groups,
            "{context:?}, at={at}"
        );
        let read = ours
            .captures_read_at(&mut locations, text, at)
            .map(|m| (m.start(), m.end()));
        assert_eq!(read, expected_span, "{context:?}, at={at}");
        if read.is_some() {
            assert_eq!(
                Some(
                    (0..locations.len())
                        .map(|i| locations.get(i))
                        .collect::<Spans>()
                ),
                expected_groups,
                "{context:?}, reused locations at={at}"
            );
        }
    }
}

fn short_cases<R: Regex>(ours: &R) {
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
    let mut level = vec![String::new()];
    for _ in 0..=3 {
        for text in &level {
            let offsets: Vec<_> = text
                .char_indices()
                .map(|(at, _)| at)
                .chain([text.len()])
                .collect();
            parity(ours, &reference, text, &offsets);
        }
        level = level
            .iter()
            .flat_map(|prefix| ['a', 'b', ' ', '\0', '\u{e9}'].map(|ch| format!("{prefix}{ch}")))
            .collect();
    }
    for text in ["ababa", "aaabbb", "baaaab", "\naba\nab\n", "\u{1f980}ab\0a"] {
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect();
        parity(ours, &reference, text, &offsets);
    }
}

macro_rules! rust_case {
    ($test:ident, $matcher:ident, $pattern:literal) => {
        regex!($matcher, $pattern, dialect = Rust, force_backend = Nfa);
        #[test]
        fn $test() {
            short_cases(&$matcher);
        }
    };
}

rust_case!(nullable_optional, Optional, r"a?");
rust_case!(admitted_direct_tagged_program, DirectProbe, r"(a|ab)");
rust_case!(
    admitted_table_tagged_program,
    TableProbe,
    r"((ab|a)+)(b?)(c?)(d?)(e?)"
);
rust_case!(admitted_direct_selected_count_program, CountProbe, r"(a+)");
rust_case!(nullable_star_capture, Star, r"(a?)*");
rust_case!(nullable_plus_capture, Plus, r"(a?)+");
rust_case!(nested_nullable_star, NestedStar, r"((a?)*)*");
rust_case!(nested_nullable_plus, NestedPlus, r"((a?)+)+");
rust_case!(bounded_nullable, Bounded, r"((a?){1,3}){0,2}");
rust_case!(nullable_lazy, LazyNullable, r"((a?)*?)(a*)");
rust_case!(shared_prefix_priority, Prefix, r"(a|ab)(b|)");
rust_case!(reverse_shared_prefix_priority, ReversePrefix, r"(ab|a)(b|)");
rust_case!(greedy_capture_priority, Greedy, r"(a*)(a*)");
rust_case!(lazy_capture_priority, Lazy, r"(a*?)(a*)");
rust_case!(branch_capture_participation, Branches, r"(?:(a)|(b))+");
rust_case!(nullable_branch_priority, EmptyBranch, r"(a|b|)+");
rust_case!(line_assertion_context, Lines, r"(?m:^)(a|ab)*(b?)$");
rust_case!(unicode_word_context, Words, r"\b(\w+?)(\d*)\b");

regex!(
    Quoted,
    r#""((?:[^"\\]|\\.)*)""#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    Url,
    r"(https?://([^/[:space:]]+)(/([^?#[:space:]]*))?)(\?([^#[:space:]]*))?",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    SelectedQuote,
    r#""[^"]*""#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    SelectedNestedUrl,
    r"(?:https?://)?(?:[a-z0-9-]+\.){4}[a-z]{2,8}/Z",
    dialect = Rust,
    force_backend = Nfa
);

#[test]
fn escaped_quoted_strings_keep_all_capture_slices() {
    let reference = regex::Regex::new(Quoted.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        "\"\"",
        r#""a" "b\"c" "" "\\""#,
        "\"\u{e9}\0\u{1f980}\"",
        "\"unterminated",
        "\"bad\\",
        "\n\"a\nb\"\n",
    ] {
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect();
        parity(&Quoted, &reference, text, &offsets);
    }
}

#[test]
fn nested_url_optional_absent_and_empty_captures() {
    let reference = regex::Regex::new(Url.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        "ftp://bad",
        "http://a https://b/ http://c/? https://d/path?query",
        "\u{e9}\0https://example.test/\u{e9}?\u{1f980}#tail",
        "http:// http://a?\nhttps://b/x?y#z",
    ] {
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect();
        parity(&Url, &reference, text, &offsets);
    }
}

fn long_cases<R: Regex>(ours: &R, hit: &str) {
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
    let padding = "!\0\u{e9}".repeat(16_385);
    for text in [
        padding.clone(),
        format!("{padding}{hit}"),
        format!("{hit}{padding}"),
        format!("{padding}{hit}{padding}{hit}{padding}"),
        hit.repeat(24_000),
    ] {
        let offsets: Vec<_> = [
            0,
            1,
            padding.len(),
            text.len().saturating_sub(hit.len()),
            text.len(),
        ]
        .into_iter()
        .filter(|&at| text.is_char_boundary(at))
        .collect();
        parity(ours, &reference, &text, &offsets);
    }
}

#[test]
fn direct_tagged_long_dense_sparse_late_and_miss() {
    long_cases(&Prefix, "ab");
}

#[test]
fn memoized_tagged_long_dense_sparse_late_and_miss() {
    long_cases(&Url, "http://x/p?q ");
}

#[test]
fn quoted_long_prefix_suffix_and_dense_matches() {
    long_cases(&Quoted, "\"x\" ");
}

#[test]
fn exact_selected_quoted_string_surface() {
    let reference = regex::Regex::new(SelectedQuote.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in ["", "\"\"", "\"a\"\"b\"", "\"\0\u{e9}\n\"", "\"missing"] {
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect();
        parity(&SelectedQuote, &reference, text, &offsets);
    }
    long_cases(&SelectedQuote, "\"a\" ");
}

#[test]
fn exact_selected_nested_url_surface() {
    let reference = regex::Regex::new(SelectedNestedUrl.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "",
        "http://a.b.c.d.xy/Z",
        "https://ab.cd.ef.gh.ijk/Z a.b.c.d.xy/Z",
        "http://a.b.c.xy/Z https://a.b.c.d.x/Z",
        "a.b.c.d.abcdefgh/Z a.b.c.d.abcdefghi/Z",
        "\u{e9}\0a-.b0.c.d.xy/Z\n",
    ] {
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect();
        parity(&SelectedNestedUrl, &reference, text, &offsets);
    }
    long_cases(&SelectedNestedUrl, "https://a.b.c.d.xy/Z ");
}

#[test]
fn automatic_lazy_candidate_semantics_without_claiming_nfa_selection() {
    regex!(AutomaticLazy, "(a+?)b", dialect = Rust);
    short_cases(&AutomaticLazy);
    long_cases(&AutomaticLazy, "aaab ");
}

#[test]
fn nullable_progress_across_more_than_u16_input_positions() {
    long_cases(&Star, "aa");
}

#[test]
fn non_ascii_digits_word_and_line_boundaries_keep_byte_spans() {
    let reference = regex::Regex::new(Words.as_str())
        .expect("test fixture must compile or produce the expected match");
    for text in [
        "\u{e9}123 \u{3b2}\u{663} \u{ff11}\u{ff12}",
        "\0a1\n\u{1f980}b2\n\u{e9}\0",
    ] {
        let offsets: Vec<_> = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect();
        parity(&Words, &reference, text, &offsets);
    }
}

fn retained_captures<R: Regex>(ours: &R, text: &str) {
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
    let mut iter = ours.captures_iter(text);
    let first = iter
        .next()
        .expect("test fixture must compile or produce the expected match");
    let saved = first.clone();
    let first_text = first
        .get(0)
        .expect("test fixture must compile or produce the expected match")
        .as_str();
    let rest: Vec<_> = iter.collect();
    assert_eq!(rest.len() + 1, reference.captures_iter(text).count());
    assert_eq!(
        first_text,
        saved
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str()
    );
    assert_eq!(groups(&first), groups(&saved));
    for (actual, expected) in iter::once(&first)
        .chain(&rest)
        .zip(reference.captures_iter(text))
    {
        assert_eq!(actual.len(), expected.len());
        for (i, expected) in expected.iter().enumerate() {
            assert_eq!(
                actual.get(i).map(|m| m.as_str()),
                expected.map(|m| m.as_str())
            );
            if let Some(m) = actual.get(i) {
                assert_eq!(m.as_str().as_ptr(), text[m.range()].as_ptr());
            }
        }
    }
    for _ in 0..3 {
        parity(ours, &reference, text, &[text.len(), 0, text.len(), 0]);
    }
}

#[test]
fn retained_inline_captures_survive_iterator_advance_and_exhaustion() {
    retained_captures(&Prefix, "ab a ab a");
}

#[test]
fn retained_heap_captures_and_reused_locations_clear_absent_groups() {
    regex!(
        Many,
        r"(?P<a>a)(b)?(c?)(d)?(e?)(f)?(g?)(h)?(i?)(j)?(k?)(l)?",
        dialect = Rust,
        force_backend = Nfa
    );
    retained_captures(&Many, "abcdefghijkl a ab ac a");
    let caps = Many
        .captures("a")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        caps.name("a")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a"
    );
    assert!(caps.get(2).is_none());
    assert_eq!(
        caps.get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        ""
    );
    assert!(caps.get(caps.len()).is_none());
    assert!(caps.name("missing").is_none());
}

#[test]
fn past_end_and_maximum_start_follow_safe_public_contract() {
    for text in ["", "ab", "\u{e9}ab\0"] {
        for at in [text.len() + 1, usize::MAX] {
            assert!(Prefix.find_at(text, at).is_none());
            assert!(!Prefix.is_match_at(text, at));
            assert!(Prefix.captures_at(text, at).is_none());
            assert!(Url.find_at(text, at).is_none());
            assert!(!Url.is_match_at(text, at));
            assert!(Url.captures_at(text, at).is_none());
            assert!(Star.find_at(text, at).is_none());
            let mut locations = Url.capture_locations();
            assert!(Url.captures_read_at(&mut locations, text, at).is_none());
        }
        assert_eq!(
            Star.find_at("a", 1)
                .expect("test fixture must compile or produce the expected match")
                .range(),
            1..1
        );
        assert!(Prefix.find_at("a", 1).is_none());
    }
}

#[test]
#[should_panic(expected = "boundary")]
fn direct_find_rejects_inside_utf8_character() {
    let _ = Prefix.find_at("\u{e9}ab", 1);
}

#[test]
#[should_panic(expected = "boundary")]
fn memoized_captures_reject_inside_utf8_character() {
    let _ = Url.captures_at("\u{e9}http://x", 1);
}

#[test]
fn pcre_nullable_final_empty_iteration_is_not_rust_capture_semantics() {
    regex!(Pcre, r"(a|b|)+", dialect = Pcre, force_backend = Nfa);
    for (text, expected) in [
        ("", vec![Some((0, 0)), Some((0, 0))]),
        ("ab", vec![Some((0, 2)), Some((2, 2))]),
        ("ba", vec![Some((0, 2)), Some((2, 2))]),
    ] {
        let caps = Pcre
            .captures(text)
            .expect("test fixture must compile or produce the expected match");
        assert_eq!(groups(&caps), expected);
        assert_eq!(
            Pcre.find(text).map(|m| (m.start(), m.end())),
            Some((0, text.len()))
        );
        assert!(Pcre.is_match(text));
        assert_eq!(Pcre.count(text), 1);
        assert_eq!(Pcre.find_iter(text).count(), 1);
        let all: Vec<_> = Pcre.captures_iter(text).collect();
        assert_eq!(all.len(), 1);
        assert_eq!(groups(&all[0]), expected);
    }
    assert_eq!(
        Plus.captures("a")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a"
    );
}

#[test]
fn shared_matchers_have_no_cross_thread_capture_or_cursor_state() {
    thread::scope(|scope| {
        let handles: Vec<_> = (0..4)
            .map(|_| {
                scope.spawn(|| {
                    let reference = regex::Regex::new(Url.as_str())
                        .expect("test fixture must compile or produce the expected match");
                    for _ in 0..12 {
                        parity(&Url, &reference, "http://a https://b/p?q ", &[0, 8, 21]);
                        retained_captures(&Prefix, "ab a ab");
                    }
                })
            })
            .collect();
        for handle in handles {
            handle
                .join()
                .expect("test fixture must compile or produce the expected match");
        }
    });
}
