//! Nullable-prefix Count may omit prefix work, never suffix validation or matches.

use regexity::{Regex, regex};

regex!(
    Noqa,
    r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)"
);
regex!(
    NoqaDfa,
    r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)",
    force_operation = CountDfa
);
regex!(
    NoqaSpan,
    r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)",
    force_operation = CountSpan
);
regex!(Flat, r"([ \t]*)([#!])([A-Z]{2})([0-9]+)(?:;[a-z]+)?");
regex!(
    FlatDfa,
    r"([ \t]*)([#!])([A-Z]{2})([0-9]+)(?:;[a-z]+)?",
    force_operation = CountDfa
);
regex!(
    Overlap,
    r"([ #]*)(#)([A-Z]{2})([0-9]+)",
    force_operation = CountDfa
);
regex!(
    Nullable,
    r"([ \t]*)(#?)([A-Z]?)([0-9]?)",
    force_operation = CountDfa
);
regex!(
    Boundary,
    r"(\s*)(#)(\b[A-Z]+)([0-9]+)\b",
    force_operation = CountDfa
);
regex!(
    Line,
    r"(?m)([ \t]*)(#)([A-Z]{2})([0-9]+)$",
    force_operation = CountDfa
);
regex!(
    DotAll,
    r"(?s)(.*)(#)([A-Z]{2})([0-9]+)",
    force_operation = CountDfa
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
#[track_caller]
fn check<R: Regex>(matcher: R, text: &str) {
    let oracle = regex::Regex::new(matcher.as_str()).expect("shared Rust syntax");
    let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(matcher.count(text), expected.len(), "{text:?}");
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "{text:?}"
    );
    let actual: Vec<Vec<_>> = matcher
        .captures_iter(text)
        .map(|caps| {
            (0..matcher.captures_len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect()
        })
        .collect();
    let expected: Vec<Vec<_>> = oracle
        .captures_iter(text)
        .map(|caps| {
            (0..oracle.captures_len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect()
        })
        .collect();
    assert_eq!(actual, expected, "{text:?}");
    for from in (0..=text.len()).filter(|&from| text.is_char_boundary(from)) {
        assert_eq!(
            matcher.find_at(text, from).map(|m| m.range()),
            oracle.find_at(text, from).map(|m| m.range()),
            "{text:?} from {from}"
        );
        let actual = matcher.captures_at(text, from).map(|caps| {
            (0..matcher.captures_len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        let expected = oracle.captures_at(text, from).map(|caps| {
            (0..oracle.captures_len())
                .map(|i| caps.get(i).map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "{text:?} from {from}");
    }
    for from in [text.len() + 1, usize::MAX] {
        assert!(matcher.find_at(text, from).is_none());
        assert!(matcher.captures_at(text, from).is_none());
        assert!(!matcher.is_match_at(text, from));
    }
}

#[test]
fn noqa_natural_dfa_and_span_counts_validate_the_complete_suffix() {
    for text in [
        "",
        "# NOQA",
        "   # noqa: E12, F456 # NoQa:ABC1",
        "# NOQX # NOQA: # NOQA: E1,\n F2",
        "\u{2003}\u{a0}# NOQA: A1\u{2028}# noqa: B2",
        "\u{3bb}# NOQA: E1\u{1f680} #noqa # NOQA",
        " \r\n # NOQA: A1,A2,A3; # NOQA",
    ] {
        check(Noqa, text);
        check(NoqaDfa, text);
        check(NoqaSpan, text);
    }
}

#[test]
fn flattened_suffix_with_multiple_start_bytes_does_not_count_candidates() {
    for text in [
        "",
        "   #AB12;tail !CD34",
        "#A1 #AB !ABx !AB12;ok #ZZ0",
        " \t!AB12#CD3 #EF45;x",
        "\u{1f680} \t#AB12\u{3bb}!CD34",
    ] {
        check(Flat, text);
        check(FlatDfa, text);
    }
}

#[test]
fn overlapping_prefix_cannot_skip_earliest_match_start() {
    for text in ["", " ##AB12", "###AB1#CD2", "#x #AB1", "\u{e9} ##AB2"] {
        check(Overlap, text);
    }
}

#[test]
fn nullable_suffix_keeps_empty_matches_and_cursor_progress() {
    for text in ["", " ", "\t#A1", "xx", "\u{e9}\u{1f680}", "\n#Z9"] {
        check(Nullable, text);
    }
}

#[test]
fn suffix_word_and_line_assertions_keep_original_positions() {
    for text in [
        "#AB12 #AB12x",
        "\u{3bb} #AB12\u{3bb}\n#CD34",
        " \t#AB12\r\n #CD34\n",
        "\u{2003}#AB12\u{2028}#CD34",
    ] {
        check(Boundary, text);
        check(Line, text);
    }
}

#[test]
fn dotall_overlapping_first_set_preserves_greedy_end_choice() {
    for text in ["", "#AB1\n#CD2", "\u{1f680}\n #AB12 tail", "#ABx #CD34"] {
        check(DotAll, text);
    }
}

#[test]
fn sparse_and_dense_count_gates_preserve_all_matches() {
    for padding in [0, 1, 31, 255, 256, 257, 4095, 4096, 4097] {
        let text = format!("{} # NOQX # NOQA: E12 # NOQA", "~".repeat(padding));
        check(Noqa, &text);
        check(NoqaDfa, &text);
        let text = format!("{}!AB12#CD34", " #AX ".repeat(padding / 5));
        check(FlatDfa, &text);
    }
}
