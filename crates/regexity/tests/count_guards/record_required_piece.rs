//! Independent public-operation oracles for the Record absence-only guard.

#![allow(missing_docs, reason = "integration test fixtures")]

use std::sync::Barrier;
use std::thread;

use regexity::{Regex, regex};

regex!(Original, r" (=>|eq|in|as|\|\||[<>/+]) ");
regex!(Reordered, r" ([+/<>]|\|\||as|in|eq|=>) ");
regex!(Subset, r" (eq|[<>]) ");
regex!(Bounded, r" ([<>]{1,3}|eq) ");
regex!(Optional, r" ([<>]{0,3}|eq) ");
regex!(Nullable, r"(?: ([<>]|eq) )?");
regex!(Negated, r" ([^a-z]{1,2}|eq) ");
regex!(Intersection, r" ([a-z&&[^aeiou]]{1,2}|eq) ");
regex!(Folded, r" (?i:k|s|eq|[<>]) ");
regex!(AsciiFolded, r" (?-u:(?i:k|s|eq|[<>])) ");
regex!(UnicodeField, r" ([<>\x{e9}]{1,2}|eq) ");
regex!(DifferentAnchors, r"key[<>]{1,2}!|tag[+/]{1,2}\?");
regex!(Priority, r" (e|eq|[<>]{1,2}) ");
regex!(PriorityReversed, r" ([<>]{1,2}|eq|e) ");
regex!(Boundary, r"\b(eq|[<>]) ");
regex!(ByteOriginal, r" (=>|eq|in|as|\|\||[<>/+]) ", bytes);
regex!(ByteMixed, r" ((?-u:[\x80-\xff])|[<>]|eq) ", bytes);
regex!(Backreference, r" (e|q)\1 ", dialect = Pcre);
regex!(Assertion, r" (?=eq|[<>])(eq|[<>]) ", dialect = Pcre);
regex!(Concurrent, r" (=>|eq|in|as|\|\||[<>/+]{1,2}) ");
regex!(SuffixOriginal, r"\{([0-9]+)\}\r\n");
regex!(SuffixOverlap, r"\{[0-9]+\}\{1\}");
regex!(CapturedSuffixOverlap, r"\{([0-9]+)\}\{1\}");
regex!(UnicodeSuffix, r"\{([0-9\x{e9}]+)\}\{1\}");
regex!(BoundedSuffix, r"\{([0-9]{1,3})\}\{1\}");
regex!(LongestLiteral, r"\n[ ]* , [ ]*\n");
regex!(AlternateSuffix, r"\[([a-f]+)\]end");

#[track_caller]
fn parity(matcher: &impl Regex, reference: &regex::Regex, haystack: &str) {
    let expected: Vec<_> = reference.find_iter(haystack).map(|m| m.range()).collect();
    let actual: Vec<_> = matcher.find_iter(haystack).map(|m| m.range()).collect();
    assert_eq!(actual, expected, "spans on {haystack:?}");
    assert_eq!(
        matcher.count(haystack),
        expected.len(),
        "count on {haystack:?}"
    );
    let ours = matcher.captures(haystack);
    let theirs = reference.captures(haystack);
    for group in 0..matcher.captures_len() {
        assert_eq!(
            ours.as_ref().and_then(|c| c.get(group)).map(|m| m.range()),
            theirs
                .as_ref()
                .and_then(|c| c.get(group))
                .map(|m| m.range()),
            "capture {group} on {haystack:?}"
        );
    }
    let actual_captures: Vec<Vec<_>> = matcher
        .captures_iter(haystack)
        .map(|c| {
            (0..matcher.captures_len())
                .map(|i| c.get(i).map(|m| m.range()))
                .collect()
        })
        .collect();
    let expected_captures: Vec<Vec<_>> = reference
        .captures_iter(haystack)
        .map(|c| {
            (0..reference.captures_len())
                .map(|i| c.get(i).map(|m| m.range()))
                .collect()
        })
        .collect();
    assert_eq!(
        actual_captures, expected_captures,
        "capture iteration on {haystack:?}"
    );
}

fn check(matcher: &impl Regex, haystacks: &[&str]) {
    let reference = regex::Regex::new(matcher.as_str()).expect("reference fixture");
    for haystack in haystacks {
        parity(matcher, &reference, haystack);
    }
}

#[test]
fn original_all_branches_shared_spaces_and_failed_verification() {
    check(
        &Original,
        &[
            "",
            " ",
            "  ",
            " => ",
            " eq ",
            " in ",
            " as ",
            " || ",
            " < ",
            " > ",
            " / ",
            " + ",
            " eq in as ",
            " eq  in  as ",
            " = > e q i n a s | | < > / + ",
            "=>eqinas||<>/+",
            " eqx ",
            " \u{e9} ",
            "\u{1f600} eq \u{e9} / ",
            " eq\n",
            " eq\t",
        ],
    );
    assert_eq!(Original.count("=>eqinas||<>/+"), 0);
    assert_eq!(Original.count(" eq in as "), 2);
}

#[test]
fn branch_subsets_and_structurally_equivalent_orderings() {
    let samples = [
        " < ",
        " > ",
        " + ",
        " eq ",
        " as ",
        " || ",
        " eq  <  > ",
        " e q < > ",
    ];
    check(&Subset, &samples);
    check(&Reordered, &samples);
    for haystack in samples {
        assert_eq!(
            Original
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>(),
            Reordered
                .find_iter(haystack)
                .map(|m| m.range())
                .collect::<Vec<_>>()
        );
    }
}

#[test]
fn finite_bounds_optional_and_nullable_fields() {
    let samples = [
        "", " ", "  ", "   ", " < ", " <<< ", " <<<< ", " eq ", " eq  <> ", " < > ",
    ];
    check(&Bounded, &samples);
    check(&Optional, &samples);
    check(&Nullable, &samples);
}

#[test]
fn negation_intersection_and_unicode_class_membership() {
    let samples = [
        "",
        "  ",
        " b ",
        " bc ",
        " a ",
        " ae ",
        " eq ",
        " < ",
        " <> ",
        " \u{e9} ",
        " \u{e9}< ",
        " \u{1f600} ",
        " 9 ",
        " \n ",
    ];
    check(&Negated, &samples);
    check(&Intersection, &samples);
    check(&UnicodeField, &samples);
}

#[test]
fn unicode_case_closure_and_ascii_flag_scope() {
    let samples = [
        " k ",
        " K ",
        " \u{212a} ",
        " s ",
        " S ",
        " \u{17f} ",
        " EQ ",
        " < ",
        " q ",
    ];
    check(&Folded, &samples);
    check(&AsciiFolded, &samples);
    assert_eq!(Folded.count(" \u{212a} "), 1);
    assert_eq!(AsciiFolded.count(" \u{212a} "), 0);
}

#[test]
fn differing_anchors_and_branch_priority_keep_full_verification() {
    check(
        &DifferentAnchors,
        &[
            "",
            "key",
            "tag",
            "key<!",
            "key<<!",
            "tag+?",
            "tag//?",
            "key<<<!",
            "tag+++?",
            "key!tag?",
            "<>+/",
            "tag+?key<!",
        ],
    );
    let samples = [
        " e ", " eq ", " <> ", " << ", " e eq ", " eq  < ", " e q <> ",
    ];
    check(&Priority, &samples);
    check(&PriorityReversed, &samples);
    check(&Boundary, &samples);
}

#[test]
fn exhaustive_small_alphabet_preserves_ordered_spans_and_captures() {
    let alphabet = [' ', '<', 'e', 'q', '\u{e9}'];
    let reference = regex::Regex::new(Subset.as_str()).expect("reference fixture");
    for length in 0..=6 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut haystack = String::new();
            for _ in 0..length {
                haystack.push(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            parity(&Subset, &reference, &haystack);
        }
    }
}

#[track_caller]
fn byte_parity(matcher: &impl Regex<[u8]>, haystack: &[u8]) {
    let reference = regex::bytes::Regex::new(matcher.as_str()).expect("byte reference");
    let expected: Vec<_> = reference.find_iter(haystack).map(|m| m.range()).collect();
    assert_eq!(
        matcher
            .find_iter(haystack)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "{haystack:?}"
    );
    assert_eq!(matcher.count(haystack), expected.len(), "{haystack:?}");
    let ours = matcher.captures(haystack);
    let theirs = reference.captures(haystack);
    for group in 0..matcher.captures_len() {
        assert_eq!(
            ours.as_ref().and_then(|c| c.get(group)).map(|m| m.range()),
            theirs
                .as_ref()
                .and_then(|c| c.get(group))
                .map(|m| m.range()),
            "byte capture {group} on {haystack:?}"
        );
    }
}

#[test]
fn invalid_bytes_and_mixed_scalar_byte_modes() {
    for haystack in [
        b"".as_slice(),
        b"\xff eq \x80 < ",
        b" \x80 ",
        b" \xff ",
        b" \xc3\xa9 ",
        b"\x80 \xfe  eq ",
        b" \xc3 ",
        b"\xff   \x80",
    ] {
        byte_parity(&ByteOriginal, haystack);
        byte_parity(&ByteMixed, haystack);
    }
}

#[test]
fn assertion_and_backreference_contexts_are_not_accepted_by_a_presence_guard() {
    let reference = regex::Regex::new(r" (eq|[<>]) ").expect("assertion equivalent");
    for haystack in ["", " eq ", " < ", " eq  > ", " e q ", " ee ", " qq "] {
        parity(&Assertion, &reference, haystack);
        let expected = usize::from(haystack == " ee " || haystack == " qq ");
        assert_eq!(Backreference.count(haystack), expected, "{haystack:?}");
        assert_eq!(Backreference.find_iter(haystack).count(), expected);
        assert_eq!(
            usize::from(Backreference.captures(haystack).is_some()),
            expected
        );
    }
}

#[test]
fn scanner_boundaries_densities_and_large_original_fixtures() {
    for length in [0, 1, 2, 15, 16, 17, 31, 32, 33, 63, 64, 65, 255, 256, 257] {
        let spaces = " ".repeat(length);
        check(
            &Original,
            &[
                &spaces,
                &format!("{spaces} < "),
                &format!(" eq {spaces} / "),
            ],
        );
    }

    // Keep the expensive source-shaped fixtures large: these are semantic oracles,
    // not timings or permission to accept any performance regression.
    for filler in [" ", " x", "eq<>/+", " eq ", " < "] {
        let dense = filler.repeat(65_536);
        check(&Original, &[&dense, &format!("{dense} in ")]);
    }
}

#[test]
fn cached_scanner_initialization_is_safe_under_concurrent_public_operations() {
    let barrier = Barrier::new(8);
    thread::scope(|scope| {
        for index in 0..8 {
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                for _ in 0..32 {
                    let haystack = if index % 2 == 0 {
                        "              "
                    } else {
                        " eq  <> "
                    };
                    check(&Concurrent, &[haystack]);
                }
            });
        }
    });
}

#[test]
fn suffix_rejected_overlap_and_accepted_nonoverlap_have_one_match() {
    for haystack in ["}{1}{1}", "{2}{1}{1}"] {
        check(&SuffixOverlap, &[haystack]);
        check(&CapturedSuffixOverlap, &[haystack]);
        assert_eq!(SuffixOverlap.count(haystack), 1, "{haystack:?}");
        assert_eq!(CapturedSuffixOverlap.count(haystack), 1, "{haystack:?}");
    }
    check(
        &CapturedSuffixOverlap,
        &[
            "",
            "{1}",
            "{2}{1}",
            "{22}{1}",
            "{2}{1}{3}{1}",
            "}{1}{1}{1}",
            "{2}{1}{1}{1}",
            "}{1}{1}{2}{1}",
        ],
    );
}

#[test]
fn original_suffix_records_require_the_entire_crlf_suffix() {
    let samples = [
        "",
        "{}",
        "{1}",
        "{1}\n",
        "{1}\r",
        "{1}\r\n",
        "{1}\r\r\n",
        "{12}\r\n{3}\r\n",
        "\u{e9}{12}\r\n\u{1f600}",
        "{\u{661}}\r\n",
        "{1}x\r\n",
        "}\r\n",
        "\r\n{123}\r\n",
    ];
    check(&SuffixOriginal, &samples);
    let dense = "}\n\r\n".repeat(65_536);
    check(&SuffixOriginal, &[&dense, &format!("{dense}{{123}}\r\n")]);
}

#[test]
fn mandatory_longest_literal_is_necessary_but_never_sufficient() {
    check(
        &LongestLiteral,
        &[
            "",
            "\n",
            "\n\n",
            " , ",
            "\n , \n",
            "\n   ,   \n",
            "\n,\n",
            "\n ,\n",
            "\n, \n",
            "\n , \n , \n",
            "\n , x\n",
            "\n\u{e9} , \n",
            "\n\t , \n",
        ],
    );
    for filler in ["\n", "\n    \n", " , "] {
        let dense = filler.repeat(65_536);
        check(&LongestLiteral, &[&dense, &format!("{dense}\n , \n")]);
    }
}

#[test]
fn suffix_fields_preserve_unicode_wrappers_and_finite_fallback_bounds() {
    let samples = [
        "",
        "{1}{1}",
        "{123}{1}",
        "{1234}{1}",
        "{\u{e9}}{1}",
        "{1\u{e9}2}{1}",
        "\u{1f600}{2}{1}\u{e9}",
        "}{1}{1}",
        "{2}{1}{1}",
        "{1}{1}{2}{1}",
    ];
    check(&UnicodeSuffix, &samples);
    check(&BoundedSuffix, &samples);
    check(
        &AlternateSuffix,
        &[
            "[a]end",
            "[abcdef]end",
            "[g]end",
            "[a]en",
            "[a]end[a]end",
            "\u{e9}[abc]end\u{1f600}",
            "]end[a]end",
            "[a]endend",
        ],
    );
}

#[test]
fn exhaustive_suffix_self_overlap_keeps_public_counts_spans_and_captures() {
    let alphabet = ['{', '}', '1', '2'];
    let reference = regex::Regex::new(CapturedSuffixOverlap.as_str()).expect("suffix reference");
    for length in 0..=7 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut haystack = String::new();
            for _ in 0..length {
                haystack.push(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            parity(&CapturedSuffixOverlap, &reference, &haystack);
        }
    }
}
