//! Rust-dialect differential coverage independent of the benchmark expressions.

use regexity::{Regex, regex};
use regexity_differential_tests::{BSnap, Opts, Snap, snap};

const REPL: &str = "<${0}|${1}>";

// Reuse the existing seventeen-observation oracle without widening the library API.
#[path = "../src/harness.rs"]
#[expect(
    dead_code,
    unreachable_pub,
    clippy::unused_peekable,
    reason = "reuse the private harness module; only the string snapshot oracle is needed"
)]
mod oracle;

fn haystacks() -> Vec<String> {
    let mut inputs = [
        "",
        "a",
        "ab",
        "aba",
        "ababab",
        "ababbaba",
        "aaaaab",
        "aaaaac",
        "abcabcabd",
        "prefix=one suffix=two missing=",
        "foo foobar food fool",
        "\n",
        "\r\n",
        "a\n",
        "a\r\n",
        "\na\n\nb\r\n",
        "caf\u{e9} na\u{ef}ve",
        "\u{3b2}_2 e\u{301} \u{4e2d}",
        "\u{1f980}a\u{e9}\u{1f980}",
        "\u{2003}\t42\u{a0}\u{663}",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();

    for (alphabet, depth) in [
        (&["a", "b", "=", " "][..], 4),
        (&["a", "\u{e9}", "\u{1f980}", "\n"][..], 3),
    ] {
        let mut level = vec![String::new()];
        for _ in 0..depth {
            level = level
                .iter()
                .flat_map(|prefix| alphabet.iter().map(move |ch| format!("{prefix}{ch}")))
                .collect();
            inputs.extend(level.iter().cloned());
        }
    }
    inputs.sort_unstable();
    inputs.dedup();
    inputs
}

fn compare<R: Regex>(matcher: &R, inputs: &[String]) {
    let reference = regex::Regex::new(matcher.as_str()).expect("shared Rust syntax");
    assert_eq!(matcher.captures_len(), reference.captures_len());
    assert_eq!(
        matcher.static_captures_len(),
        reference.static_captures_len(),
        "capture metadata for {:?}",
        matcher.as_str()
    );
    assert_eq!(
        matcher.capture_names().collect::<Vec<_>>(),
        reference.capture_names().collect::<Vec<_>>()
    );
    for input in inputs {
        assert_eq!(
            snap(matcher, input),
            oracle::oracle_snap(&reference, input),
            "pattern {:?} on {input:?}",
            matcher.as_str()
        );
    }
}

macro_rules! differential {
    ($name:ident, $pattern:literal) => {
        #[test]
        fn $name() {
            regex!(Matcher, $pattern, dialect = Rust);
            compare(&Matcher, &haystacks());
        }
    };
}

differential!(absolute_anchors, r"\A(?:ab|a)*\z");
differential!(start_anchor, r"^(?:ab|a)");
differential!(end_anchor_including_final_newline, r"(?:ab|a)$");
differential!(multiline_anchors, r"(?m)^(?<line>[ab]*)$");
differential!(crlf_anchors, r"(?mR)^(?<line>[ab]*)$");
differential!(empty_line_anchors, r"(?m)^$");
differential!(short_branch_first, r"(?<token>a|ab|aba)");
differential!(long_branch_first, r"(?<token>aba|ab|a)");
differential!(empty_branch_first, r"(?:|ab)");
differential!(empty_branch_last, r"(?:ab|)");
differential!(shared_prefix_near_misses, r"(?:abcabd|abcabc|ababb)");
differential!(alternation_with_suffix, r"(?<part>ab|a)b");
differential!(greedy_repetition, r"(?<run>a+)(?<tail>a?)");
differential!(lazy_repetition, r"(?<run>a+?)(?<tail>a?)");
differential!(bounded_greedy_repetition, r"(?<run>[ab]{1,3})(b?)");
differential!(bounded_lazy_repetition, r"(?<run>[ab]{1,3}?)(b?)");
differential!(nullable_repetition, r"(?:a?)*b");
differential!(nullable_lazy_repetition, r"(?:a?)*?b");
differential!(nullable_alternation, r"(?:ab|a?)+");
differential!(nullable_capture, r"(?<run>a*)");
differential!(optional_captures, r"(?<left>a)?(?<right>b)?");
differential!(repeated_captures, r"(?:(?<a>a)|(?<b>b))+");
differential!(empty_pattern, r"");
differential!(lazy_empty_matches, r"a*?");
differential!(unicode_dot, r"(?<scalar>.)");
differential!(unicode_dotall_lazy, r"(?s:.+?)");
differential!(unicode_words, r"\b(?<word>\w+)\b");
differential!(unicode_boundaries, r"\b|\B");
differential!(unicode_space_and_digits, r"\s*(?<digits>\d+)");
differential!(ascii_word_boundaries, r"(?-u:\b[a-z]+\b)");
differential!(unicode_case_folding, r"(?i:k|\x{e9}|\x{3b2})+");
differential!(class_intersection, r"[a-z&&[^aeiou]]+");
differential!(assignment_markers, r"(?<key>[A-Za-z_][A-Za-z0-9_]*)=");
differential!(wildcard_delimiters_greedy, r"a.*b");
differential!(wildcard_delimiters_lazy, r"a.*?b");
differential!(scoped_flags, r"(?i:a)(?-i:b)|(?s:a.b)");
differential!(unicode_class_run, r"[\p{L}\p{N}_]+");
differential!(
    overlapping_unicode_alternatives,
    r"(?<first>[\p{L}_]+)a|(?<second>[\p{L}\p{N}]+)b"
);
differential!(
    reversed_unicode_alternatives,
    r"(?<second>[\p{L}\p{N}]+)b|(?<first>[\p{L}_]+)a"
);
differential!(nullable_priority_cutoff, r"(?:[ab]+|)[bc]");
differential!(empty_priority_cutoff, r"(?:|[ab]+)[bc]");
differential!(
    quoted_or_bare_assignment,
    r#"[^\s"'=<>`]+(?:=(?:"[^"]*"|'[^']*'|[^\s"'=<>`]+))?"#
);

fn compare_search<R: Regex>(matcher: &R, reference: &regex::Regex, input: &str) {
    let actual = matcher
        .find_iter(input)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    let expected = reference
        .find_iter(input)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    assert_eq!(
        actual,
        expected,
        "pattern {:?}, input length {}",
        matcher.as_str(),
        input.len()
    );
    assert_eq!(matcher.is_match(input), !expected.is_empty());
    assert_eq!(matcher.count(input), expected.len());
    assert_eq!(
        matcher.count_span_bytes(input),
        expected
            .iter()
            .map(|(start, end)| end - start)
            .sum::<usize>()
    );
    for start in [0, input.len() / 2, input.len()] {
        if input.is_char_boundary(start) {
            assert_eq!(
                matcher.find_at(input, start).map(|m| m.range()),
                reference.find_at(input, start).map(|m| m.range()),
                "pattern {:?}, length {}, start {start}",
                matcher.as_str(),
                input.len()
            );
        }
    }
}

#[test]
fn repeated_prefixes_and_utf8_across_search_regime_boundaries() {
    regex!(Literal, r"ababa|abab|aba", dialect = Rust);
    regex!(Repeated, r"(?:ab|a)+z", dialect = Rust);
    regex!(Assignment, r"[A-Za-z_][A-Za-z0-9_]*=", dialect = Rust);
    regex!(Unicode, r"\x{e9}+|ab+", dialect = Rust);

    let literal = regex::Regex::new(Literal.as_str()).expect("literal oracle");
    let repeated = regex::Regex::new(Repeated.as_str()).expect("repeat oracle");
    let assignment = regex::Regex::new(Assignment.as_str()).expect("assignment oracle");
    let unicode = regex::Regex::new(Unicode.as_str()).expect("Unicode oracle");
    for length in [
        15, 16, 31, 32, 63, 64, 255, 256, 4095, 4096, 65_535, 65_536, 65_537,
    ] {
        let prefix = "abx ".repeat(length / 4);
        let prefix = format!("{prefix}{}", "x".repeat(length % 4));
        for suffix in ["", "ababaz", " key=value ababa", "\u{e9}\u{e9}abb"] {
            let input = format!("{prefix}{suffix}");
            compare_search(&Literal, &literal, &input);
            compare_search(&Repeated, &repeated, &input);
            compare_search(&Assignment, &assignment, &input);
            compare_search(&Unicode, &unicode, &input);
        }
    }
}

#[test]
fn wide_class_marker_fallbacks_preserve_match_priority_and_count() {
    regex!(
        Matcher,
        r#"[^\s"'=<>`]+(?:=(?:"[^"]*"|'[^']*'|[^\s"'=<>`]+))?"#,
        dialect = Rust
    );
    let reference = regex::Regex::new(Matcher.as_str()).expect("wide class oracle");
    for length in [31, 32, 4095, 4096, 4097, 65_535, 65_536, 65_537] {
        let prefix = format!("{}{}", "ab".repeat(length / 2), "x".repeat(length % 2));
        for suffix in [
            "",
            "=",
            "=\"closed value\" tail",
            "='closed value' tail",
            "=\"unclosed value",
            "='unclosed value",
            "=bare tail",
            "\u{e9}=\"\u{1f980}\" tail",
            " <bad> good=value",
        ] {
            compare_search(&Matcher, &reference, &format!("{prefix}{suffix}"));
        }
    }
    compare(
        &Matcher,
        &[
            "a=\"\" b='c' tail".to_owned(),
            "a=\"unclosed b=value".to_owned(),
            "a=bare b=\"ok\" c='bad".to_owned(),
            "\u{e9}=\u{4e2d} \u{1f980}=\"a b\"".to_owned(),
        ],
    );
    for fragment in [
        "a b=bare c=\"quoted value\" d='value' ",
        "\u{e9}=bare a=\"unterminated b=next ",
        "a= b='' c=\"\" <bad> d=tail ",
    ] {
        compare_search(&Matcher, &reference, &fragment.repeat(1024));
    }
}

#[test]
fn capture_location_reuse_and_named_replacement_templates() {
    regex!(
        Matcher,
        r"(?<key>[ab]+)(?:=(?<value>[ab]+))?",
        dialect = Rust
    );
    let reference = regex::Regex::new(Matcher.as_str()).expect("capture oracle");
    let mut actual_locations = Matcher.capture_locations();
    let mut expected_locations = reference.capture_locations();
    for input in ["aa=bb", "a", "!", "bb=aa a bb=b", "\u{e9}ab=b", "", "b"] {
        let actual = Matcher.captures_read(&mut actual_locations, input);
        let expected = reference.captures_read(&mut expected_locations, input);
        assert_eq!(
            actual.map(|m| m.range()),
            expected.map(|m| m.range()),
            "location reuse on {input:?}"
        );
        if expected.is_some() {
            for index in 0..reference.captures_len() {
                assert_eq!(
                    actual_locations.get(index),
                    expected_locations.get(index),
                    "group {index} after location reuse on {input:?}"
                );
            }
        }
        for template in [
            "${key}:${value}",
            "$key/$value/$$",
            "$0:${1}:${2}:${missing}",
            "${key}x",
        ] {
            assert_eq!(
                Matcher.replace_all(input, template),
                reference.replace_all(input, template),
                "replacement {template:?} on {input:?}"
            );
        }
    }
}
