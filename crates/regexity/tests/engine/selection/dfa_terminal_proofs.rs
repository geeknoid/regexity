//! Held-out public contracts for nullable-prefix, terminal, and absolute-start proofs.

#![allow(missing_docs, reason = "independent semantic test fixtures")]

use std::thread;

use regexity::{Regex, regex};

type Groups = Vec<Option<(usize, usize)>>;

fn parity<R: Regex>(ours: &R, text: &str) {
    let reference = regex::Regex::new(ours.as_str()).expect("shared Rust syntax");
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect();
    let context = (ours.as_str(), text);
    assert_eq!(ours.count(text), expected.len(), "{context:?}");
    assert_eq!(
        ours.find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        expected,
        "{context:?}"
    );
    assert_eq!(
        ours.count_span_bytes(text),
        expected
            .iter()
            .map(|(start, end)| end - start)
            .sum::<usize>(),
        "{context:?}"
    );
    let groups: Vec<Groups> = reference
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(
        ours.captures_iter(text)
            .map(|caps| (0..caps.len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect::<Groups>())
            .collect::<Vec<_>>(),
        groups,
        "{context:?}"
    );
    let mut locations = ours.capture_locations();
    for at in text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len(), text.len() + 1, usize::MAX])
    {
        let expected = reference
            .find_at(text, at.min(text.len() + 1))
            .map(|m| (m.start(), m.end()));
        assert_eq!(
            ours.find_at(text, at).map(|m| (m.start(), m.end())),
            expected,
            "{context:?}, at={at}"
        );
        assert_eq!(
            ours.captures_read_at(&mut locations, text, at)
                .map(|m| (m.start(), m.end())),
            expected,
            "{context:?}, at={at}"
        );
        if expected.is_some() {
            let expected_groups: Groups = reference
                .captures_at(text, at)
                .expect("matching span has captures")
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect();
            assert_eq!(
                (0..locations.len())
                    .map(|i| locations.get(i))
                    .collect::<Groups>(),
                expected_groups,
                "{context:?}, at={at}"
            );
        }
    }
}

fn cases<R: Regex>(ours: &R) {
    for text in [
        "",
        " ",
        "\n",
        "X",
        "XX",
        "aXaXX",
        "aaXaaXtail",
        " \t# TAG: A1 # TAG: B22, C3",
        "# TAG# TAG",
        "@AB:12 @C",
        "\u{2003}# TAG: A1\u{e9}# TAG",
        " ab abbb aab ",
        "Xtail\nabX\n",
        "ab\nab",
        "\u{e9}X\u{1f980}",
        "a\u{e9}XX\u{1f980}tail",
        "abZtail",
        "abZ\n",
        "xxxZ",
        "xXxXtail",
        "abXabXX",
        "a\0a\0tail",
        "a\u{7f}tail",
    ] {
        parity(ours, text);
    }
    for length in [0, 1, 2, 15, 16, 17, 31, 32, 33, 63, 64, 65, 129] {
        for tail in ["", "X", "XX", "\u{e9}", "\u{1f980}", "\n"] {
            let text = format!(
                "{}a{}X\u{e9}# TAG: A1 # TAG: B2 abX{tail}{}",
                " ".repeat(length),
                "aX".repeat(length),
                "_".repeat(length)
            );
            parity(ours, &text);
        }
    }
}

macro_rules! contract {
    ($test:ident, $auto:ident, $dfa:ident, $pattern:literal) => {
        regex!($auto, $pattern, dialect = Rust);
        regex!($dfa, $pattern, dialect = Rust, force_backend = Dfa);
        #[test]
        fn $test() {
            cases(&$auto);
            cases(&$dfa);
        }
    };
}

contract!(
    captured_disjoint_prefix,
    PrefixCapture,
    PrefixCaptureDfa,
    r"(\s*)((?:# TAG)(?:: ([A-Z][0-9]+(?:, [A-Z][0-9]+)*))?)"
);
contract!(
    lazy_disjoint_prefix,
    PrefixLazy,
    PrefixLazyDfa,
    r"(\s*?)((?:# TAG|# T)(?:: [A-Z][0-9]+)?)"
);
contract!(
    bounded_disjoint_prefix,
    PrefixBounded,
    PrefixBoundedDfa,
    r"(\s{0,3})((?:# T|# TAG)(?:: [A-Z][0-9]+)?)"
);
contract!(
    overlapping_prefix_is_not_discardable,
    PrefixOverlap,
    PrefixOverlapDfa,
    r"([ab]*)(ab|a)"
);
contract!(
    nullable_suffix_keeps_empty_matches,
    PrefixNullable,
    PrefixNullableDfa,
    r"(\s*)((?:# TAG)?)"
);
contract!(
    prefix_with_boundary_observes_original_position,
    PrefixBoundary,
    PrefixBoundaryDfa,
    r"(\s*)(\b(?:ab|a))"
);
contract!(
    prefix_with_end_assertion_keeps_original_end,
    PrefixEnd,
    PrefixEndDfa,
    r"(\s*)((?:# TAG)\z)"
);
contract!(
    greedy_terminal_preserves_priority,
    TailGreedy,
    TailGreedyDfa,
    r"([aX]*)(X)"
);
contract!(
    lazy_terminal_preserves_priority,
    TailLazy,
    TailLazyDfa,
    r"([aX]*?)(X)"
);
contract!(
    zero_byte_terminal_is_mandatory,
    TailZero,
    TailZeroDfa,
    r"([a\x00]*)(\x00)"
);
contract!(
    highest_ascii_terminal_is_mandatory,
    TailDelete,
    TailDeleteDfa,
    r"([a\x7f]*?)(\x7f)"
);
contract!(
    ordered_terminal_alternatives,
    TailOrdered,
    TailOrderedDfa,
    r"((?:a|aX)+)(X)"
);
contract!(
    reverse_ordered_terminal_alternatives,
    TailReverse,
    TailReverseDfa,
    r"((?:aX|a)+)(X)"
);
contract!(
    unicode_before_ascii_terminal,
    TailUnicode,
    TailUnicodeDfa,
    r"((?:a|\x{e9})*)(X)"
);
contract!(
    unicode_terminal_is_not_an_ascii_cap,
    TailNonAscii,
    TailNonAsciiDfa,
    r"([aX]*)(\x{e9})"
);
contract!(
    scoped_case_folding_changes_terminal_alphabet,
    TailFold,
    TailFoldDfa,
    r"([axX]*)(?i:x)"
);
contract!(
    scoped_case_sensitive_terminal,
    TailSensitive,
    TailSensitiveDfa,
    r"(?i:([ax]*))(?-i:X)"
);
contract!(
    dotall_terminal_keeps_newlines,
    TailDotAll,
    TailDotAllDfa,
    r"(?s:(.*?))(X)"
);
contract!(
    absolute_end_is_not_a_tail_cap,
    TailEnd,
    TailEndDfa,
    r"([aX]*X)\z"
);
contract!(
    word_boundary_after_terminal_is_not_a_tail_cap,
    TailBoundary,
    TailBoundaryDfa,
    r"([aX]*X)\b"
);
contract!(absolute_beginning, Begin, BeginDfa, r"\A((?:ab|a)+)");
contract!(
    all_branches_absolute_beginning,
    BeginBranches,
    BeginBranchesDfa,
    r"(?:\A(ab+)|\A(a+X))"
);
contract!(
    mixed_anchor_branch_still_searches,
    MixedBegin,
    MixedBeginDfa,
    r"(?:\A(ab+)|(a+X))"
);
contract!(
    multiline_beginning_still_searches,
    MultiBegin,
    MultiBeginDfa,
    r"(?m:^((?:ab|aX)+))"
);
contract!(
    optional_absolute_anchor_does_not_anchor_search,
    OptionalBegin,
    OptionalBeginDfa,
    r"(?:\A)?((?:ab|aX)+)"
);

regex!(
    CountPrefix,
    r"(\s*)((?:# TAG|# T)(?:: [A-Z][0-9]+)?)",
    dialect = Rust,
    force_operation = CountDfa
);
regex!(
    CountTail,
    r"([aX]*?)(X)",
    dialect = Rust,
    force_operation = CountDfa
);

#[test]
fn forced_public_count_keeps_capture_and_span_contracts() {
    cases(&CountPrefix);
    cases(&CountTail);
}

regex!(
    RawTail,
    r"([aX\x80-\xff]*)(X)",
    bytes,
    dialect = Rust,
    force_backend = Dfa
);

#[test]
fn byte_terminal_does_not_require_utf8_or_lose_earlier_matches() {
    use regexity::bytes::Regex as _;
    let reference = regex::bytes::Regex::new(r"(?-u:([aX\x80-\xff]*)(X))").expect("byte oracle");
    for text in [
        b"".as_slice(),
        b"\xffaX\xfe",
        b"aXX\xffXtail",
        b"aX\x80\x81",
        b"\xc3\xa9X\xf0\x9f\xa6\x80",
        b"XtailXtail",
    ] {
        let expected: Vec<_> = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect();
        assert_eq!(RawTail.count(text), expected.len(), "{text:?}");
        assert_eq!(
            RawTail
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
            expected,
            "{text:?}"
        );
        for at in 0..=text.len() + 1 {
            assert_eq!(
                RawTail.find_at(text, at).map(|m| (m.start(), m.end())),
                reference.find_at(text, at).map(|m| (m.start(), m.end())),
                "{text:?}@{at}"
            );
        }
    }
}

#[test]
fn shared_generated_matchers_are_reentrant_across_threads() {
    thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for text in [" \t# TAG: A1 # T", "aXXXtail", "\u{e9}aX\u{1f980}"] {
                    parity(&CountPrefix, text);
                    parity(&CountTail, text);
                    parity(&BeginBranchesDfa, text);
                }
            });
        }
    });
}

regex!(LookTail, r"([aX]*X)(?=tail)", dialect = Pcre);
regex!(AtomicTail, r"(?>aX|a)X", dialect = Pcre);
regex!(PossessiveTail, r"a*+aX", dialect = Pcre);
regex!(BackrefTail, r"(a+)\1X", dialect = Pcre);
regex!(LocalAnchor, r"(?:(?=\A)ab|aX)", dialect = Pcre);
regex!(ResetTail, r"a\KX", dialect = Pcre);

#[test]
fn context_and_committed_choices_keep_their_documented_answers() {
    assert_eq!(LookTail.count("aXXtail aXno"), 1);
    assert_eq!(
        LookTail.find("aXXtail aXno").map(|m| m.as_str()),
        Some("aXX")
    );
}

#[test]
fn atomic_alternation_does_not_reconsider_a_committed_branch() {
    assert_eq!(
        AtomicTail.find("aX aXX aX").map(|m| m.as_str()),
        Some("aXX")
    );
    assert_eq!(AtomicTail.count("aX aXX aX"), 1);
}

#[test]
fn possessive_prefix_does_not_backtrack_to_satisfy_the_suffix() {
    assert_eq!(PossessiveTail.count("aaX aX"), 0);
    assert!(PossessiveTail.find("aaX aX").is_none());
}

#[test]
fn backreference_suffix_is_not_an_independent_terminal_proof() {
    assert_eq!(BackrefTail.count("aaX aaaaX aX"), 2);
    assert_eq!(
        BackrefTail.find("aaX aaaaX aX").map(|m| m.as_str()),
        Some("aaX")
    );
}

#[test]
fn lookaround_local_absolute_anchor_does_not_anchor_all_branches() {
    assert_eq!(LocalAnchor.count("!ab aX"), 1);
    assert_eq!(
        LocalAnchor.find("!ab aX").map(|m| (m.start(), m.end())),
        Some((4, 6))
    );
}

#[test]
fn reset_start_keeps_public_spans_and_nonoverlapping_count() {
    assert_eq!(ResetTail.count("aXaX"), 2);
    assert_eq!(
        ResetTail
            .find_iter("aXaX")
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>(),
        [(1, 2), (3, 4)]
    );
}
