//! Differential holdouts for shared CPS runs and compact mandatory prefixes.

use regexity::{Regex, regex};

regex!(
    Greedy,
    r"[0-9]{2,6}-hs33|[0-9]{2,6}-ir34|[0-9]{2,6}-jq35",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Lazy,
    r"[0-9]{2,6}?-hs33|[0-9]{2,6}?-ir34|[0-9]{2,6}?-jq35",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Max32,
    r"[0-9]{2,32}-hs33|[0-9]{2,32}-ir34",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    Priority,
    r"[0-9]{2,6}-(a|aa)|[0-9]{2,6}-(aa|a)",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    UnicodeTail,
    r"[0-9]{2,6}-\u{e9}|[0-9]{2,6}-\u{1f642}",
    dialect = Rust,
    force_backend = Cps
);
regex!(
    ByteRun,
    r"[0-9]{2,6}-hs33|[0-9]{2,6}-ir34",
    bytes,
    dialect = Rust,
    force_backend = Cps
);
regex!(
    AtomicRun,
    r"[0-9]{2,6}+-hs33|[0-9]{2,6}+-ir34",
    dialect = Pcre,
    force_backend = Cps
);
regex!(Compact, r"long-prefix-(a|aa)+z", dialect = Rust);
regex!(CompactLazy, r"long-prefix-(a|aa)+?z", dialect = Rust);
regex!(Context, r"\blong-prefix-(a|aa)+z", dialect = Rust);
regex!(UnicodePrefix, r"\u{e9}long-prefix-(a|aa)+z", dialect = Rust);
regex!(BytePrefix, r"\x89PNG(a|aa)+z", bytes, dialect = Rust);
regex!(
    ExpressionNine,
    "\n                \\{.*\\}\n                ",
    dialect = Rust
);

fn compare<R: Regex>(ours: &R, pattern: &str, text: &str) {
    let reference = regex::Regex::new(pattern).expect("Rust oracle");
    let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
    let actual: Vec<_> = ours.find_iter(text).map(|m| m.start()..m.end()).collect();
    assert_eq!(actual, expected, "{pattern} on {text:?}");
    assert_eq!(ours.count(text), expected.len(), "{pattern} on {text:?}");
    assert_eq!(ours.is_match(text), reference.is_match(text));
    assert_eq!(
        ours.split(text).collect::<Vec<_>>(),
        reference.split(text).collect::<Vec<_>>()
    );
    assert_eq!(
        ours.replace_all(text, "#"),
        reference.replace_all(text, "#")
    );
    for from in text
        .char_indices()
        .map(|(index, _)| index)
        .chain([text.len()])
    {
        assert_eq!(
            ours.find_at(text, from).map(|m| m.start()..m.end()),
            reference.find_at(text, from).map(|m| m.range()),
            "{pattern} on {text:?} from {from}"
        );
        let actual = ours.captures_at(text, from).map(|caps| {
            (0..reference.captures_len())
                .map(|i| caps.get(i).map(|m| m.start()..m.end()))
                .collect::<Vec<_>>()
        });
        let expected = reference.captures_at(text, from).map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| m.range()))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "offset captures from {from}");
    }
    for from in [text.len() + 1, usize::MAX] {
        assert!(ours.find_at(text, from).is_none());
        assert!(ours.captures_at(text, from).is_none());
    }
    let actual: Vec<_> = ours
        .captures_iter(text)
        .map(|caps| {
            (0..reference.captures_len())
                .map(|i| caps.get(i).map(|m| m.start()..m.end()))
                .collect::<Vec<_>>()
        })
        .collect();
    let expected: Vec<_> = reference
        .captures_iter(text)
        .map(|caps| {
            caps.iter()
                .map(|m| m.map(|m| m.range()))
                .collect::<Vec<_>>()
        })
        .collect();
    assert_eq!(actual, expected, "captures: {pattern} on {text:?}");
}

#[test]
fn shared_run_boundaries_suffix_failures_and_priority() {
    for length in [0, 1, 2, 5, 6, 7, 31, 32, 33, 64] {
        for suffix in [
            "",
            "-",
            "-hs33",
            "-ir34",
            "-jq35",
            "-hs3!",
            "-aa",
            "-\u{e9}",
            "-\u{1f642}",
        ] {
            let text = format!("!{}{suffix}!12-hs33!34-ir34", "7".repeat(length));
            compare(
                &Greedy,
                r"[0-9]{2,6}-hs33|[0-9]{2,6}-ir34|[0-9]{2,6}-jq35",
                &text,
            );
            compare(
                &Lazy,
                r"[0-9]{2,6}?-hs33|[0-9]{2,6}?-ir34|[0-9]{2,6}?-jq35",
                &text,
            );
            compare(&Max32, r"[0-9]{2,32}-hs33|[0-9]{2,32}-ir34", &text);
            compare(&Priority, r"[0-9]{2,6}-(a|aa)|[0-9]{2,6}-(aa|a)", &text);
            compare(
                &UnicodeTail,
                r"[0-9]{2,6}-\u{e9}|[0-9]{2,6}-\u{1f642}",
                &text,
            );
            compare(&AtomicRun, r"[0-9]{2,6}-hs33|[0-9]{2,6}-ir34", &text);
        }
    }
}

#[test]
fn invalid_utf8_bytes_do_not_hide_later_shared_runs() {
    let reference = regex::bytes::Regex::new(r"[0-9]{2,6}-hs33|[0-9]{2,6}-ir34").expect("oracle");
    for text in [
        b"".as_slice(),
        b"\xff12-hs33\x8034-ir34",
        b"1234567-hs33",
        b"12-\xff!34-ir34",
    ] {
        let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
        let actual: Vec<_> = ByteRun
            .find_iter(text)
            .map(|m| m.start()..m.end())
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(ByteRun.count(text), expected.len());
    }
}

#[test]
fn compact_vm_keeps_false_prefix_recovery_captures_and_assertion_context() {
    for text in [
        "",
        "z",
        "long-prefix-",
        "long-prefix-ax!long-prefix-aaaz",
        "long-prefix-aaazlong-prefix-az",
        "xlong-prefix-az !long-prefix-aaaz",
        "\u{e9}long-prefix-ax \u{e9}long-prefix-aaaz",
        "long-prefix-aaaaaz!long-prefix-az",
    ] {
        compare(&Compact, r"long-prefix-(a|aa)+z", text);
        compare(&CompactLazy, r"long-prefix-(a|aa)+?z", text);
        compare(&Context, r"\blong-prefix-(a|aa)+z", text);
        compare(&UnicodePrefix, r"\u{e9}long-prefix-(a|aa)+z", text);
    }
}

#[test]
fn compact_latin1_prefix_scans_invalid_utf8_without_slicing_context() {
    let reference = regex::bytes::Regex::new(r"(?-u:\x89)PNG(a|aa)+z").expect("byte oracle");
    for text in [
        b"".as_slice(),
        b"\x89PNGax!\x89PNGaaaz",
        b"\xff\x89PNGaz\x89PNGaaaz",
        b"PNGaaaz",
    ] {
        let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
        let actual: Vec<_> = BytePrefix
            .find_iter(text)
            .map(|m| m.start()..m.end())
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(BytePrefix.count(text), expected.len());
        for from in 0..=text.len() {
            assert_eq!(
                BytePrefix.find_at(text, from).map(|m| m.start()..m.end()),
                reference.find_at(text, from).map(|m| m.range())
            );
        }
    }

}

    #[test]
    fn expression_nine_retains_exact_whitespace_and_recovers_after_false_prefix() {
        let pattern = "\n                \\{.*\\}\n                ";
        assert_eq!(pattern.len(), 40);
        let positive = "\n                {first}\n                ";
        for text in [
            String::new(),
            pattern.to_owned(),
            positive.to_owned(),
            format!("{positive}{positive}"),
            "\n                {broken\nnoise}\n                ".to_owned(),
            format!("\n                {{broken\n!{positive}"),
            "\n                no-opening-brace}\n                ".to_owned(),
            "\n                {no-close".to_owned(),
        ] {
            compare(&ExpressionNine, pattern, &text);
        }
        assert_eq!(ExpressionNine.count(pattern), 0);
        assert_eq!(ExpressionNine.count(positive), 1);
    }

    #[test]
    #[should_panic(expected = "boundary")]
    fn compact_text_rejects_continuation_byte_offset() {
        let _ = UnicodePrefix.find_at("\u{e9}long-prefix-az", 1);
    }
#[test]
fn repeated_concurrent_compact_searches_have_no_shared_match_state() {
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..32 {
                    compare(
                        &Compact,
                        r"long-prefix-(a|aa)+z",
                        "long-prefix-ax!long-prefix-aaaz",
                    );
                    assert_eq!(Compact.count("z"), 0);
                }
            });
        }
    });
}
