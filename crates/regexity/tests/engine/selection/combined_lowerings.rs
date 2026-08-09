//! Integrated optimization contracts, checked against the Rust regex engine.

use regexity::_private::helpers::{MergedLiteralSet, Substring};
use regexity::{Regex, regex};
use std::iter;

fn parity<R: Regex>(matcher: &R, text: &str, offsets: &[usize]) {
    let reference = regex::Regex::new(matcher.as_str()).expect("shared Rust regex syntax");
    let expected = reference
        .find_iter(text)
        .map(|m| m.range())
        .collect::<Vec<_>>();
    assert_eq!(matcher.count(text), expected.len(), "{}", matcher.as_str());
    assert_eq!(
        matcher.count_span_bytes(text),
        expected.iter().map(std::ops::Range::len).sum::<usize>()
    );
    assert_eq!(
        matcher
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "{}",
        matcher.as_str()
    );
    for &at in offsets.iter().chain(offsets.iter().rev()) {
        let expected = reference.find_at(text, at).map(|m| m.range());
        assert_eq!(matcher.find_at(text, at).map(|m| m.range()), expected);
        assert_eq!(matcher.is_match_at(text, at), expected.is_some());
        assert_eq!(
            matcher.captures_at(text, at).map(|caps| {
                (0..caps.len())
                    .map(|id| caps.get(id).map(|m| m.range()))
                    .collect::<Vec<_>>()
            }),
            reference.captures_at(text, at).map(|caps| {
                caps.iter()
                    .map(|m| m.map(|m| m.range()))
                    .collect::<Vec<_>>()
            })
        );
    }
    assert_eq!(matcher.count(text), expected.len(), "repeated Count");
}

regex!(
    QuotedZero,
    r#"(?:[a-f]="[^"]*"|[a-f])+"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    QuotedOne,
    r#"(?:[a-f]="[^"]+"|[a-f])+"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    OrderedQuoted,
    r#"(?:[a-f]="[^"]*"!|[a-f]="[^"]*"|[a-f])+"#,
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    ContextTail,
    r"(?:[a-f]~\B[a-f]+|[a-f]~\b[a-f]+|[a-f]~\A[a-f]|[a-f])+",
    dialect = Rust,
    force_backend = Nfa
);
regex!(
    NullableContext,
    r"(\A)|(\b[a-f]+\b)|(\z)|()",
    dialect = Rust,
    force_backend = Nfa
);

#[test]
fn deterministic_stop_tails_keep_minima_unicode_and_failed_fallback_priority() {
    for text in [
        "",
        "!",
        "abc",
        "a=\"\"b",
        "a=\"x\"b=\"y\"",
        "a=\"x\"!b=\"y\"",
        "a=\"unterminated",
        "a=\"x\"b=\"unterminated",
        "a=\"\u{e9}\u{4e2d}\u{1f980}\"b",
        "a=\"x\"\"b=\"\"c=\"q\"!",
        "!abc~ab!def~cd",
        "\u{e9}a~b\u{1f980}c=\"d\"",
    ] {
        let offsets = text
            .char_indices()
            .map(|(at, _)| at)
            .chain([text.len()])
            .collect::<Vec<_>>();
        parity(&QuotedZero, text, &offsets);
        parity(&QuotedOne, text, &offsets);
        parity(&OrderedQuoted, text, &offsets);
        parity(&ContextTail, text, &offsets);
        parity(&NullableContext, text, &offsets);
    }
    for length in [31, 32, 33, 4095, 4096, 4097, 65_535, 65_536] {
        for end in ["\"", "", "\"!b=\"\"c"] {
            let text = format!("!a=\"{}\u{e9}\u{1f980}{end}", "x".repeat(length));
            let offsets = [0, 1, 4, text.len()];
            parity(&QuotedZero, &text, &offsets);
            parity(&QuotedOne, &text, &offsets);
            parity(&OrderedQuoted, &text, &offsets);
        }
    }
}

regex!(Banded, r#"(\w+)=(?:"([^"]+)"|(\S+))END"#, dialect = Rust);
regex!(BandedNullable, r"((a?)*)|\n(b+)", dialect = Rust);
regex!(
    AsciiWitness,
    r"\A(?:[a-z]+[0-9]{2}|[A-Z]+[!-/]{2})\z",
    dialect = Rust
);
regex!(
    Width32Witness,
    r"\A(?:[ -?]{2,}|[@-_]{3,})\z",
    dialect = Rust
);
regex!(
    UnicodeWitness,
    r"\A(?:[\u{100}-\u{102}]{2,}|[A-Z]{3,})\z",
    dialect = Rust
);

#[test]
fn banded_count_boundaries_dense_matches_and_long_workspace_reuse() {
    for length in [4095, 4096, 4097, 65_534, 65_535, 65_536, 65_537] {
        let sparse = "a=\"\u{e9}\"END b=xEND";
        let failed = "a=\"unterminated";
        let unicode = "\u{e9}\n\u{1f980}";
        for text in [
            format!("{}{sparse}", "!".repeat(length - sparse.len())),
            format!("{}{}", "a=xEND ".repeat(length / 7), "!".repeat(length % 7)),
            format!("{}{failed}", "!".repeat(length - failed.len())),
            format!("{}{unicode}", "!".repeat(length - unicode.len())),
        ] {
            assert_eq!(text.len(), length);
            let offsets = [0, text.len() / 2, text.len()]
                .into_iter()
                .filter(|&at| text.is_char_boundary(at))
                .collect::<Vec<_>>();
            parity(&Banded, &text, &offsets);
            parity(&BandedNullable, &text, &offsets);
        }
    }
}

#[test]
fn anchored_ascii_class_witnesses_do_not_accept_unicode_bytes_or_missing_branches() {
    for text in [
        "",
        "abc12",
        "ABC!?",
        "ABC!!",
        "abc1",
        "abc12!",
        "!!af",
        "@@gl",
        "!!",
        "@@@",
        "\u{100}\u{102}",
        "\u{103}\u{103}",
        "\u{100}12",
        "\u{101}12",
        "\u{102}12",
        "\u{103}12",
        "\u{e9}12",
        "\u{1f980}12",
        "abc\u{661}\u{662}",
    ] {
        let offsets = [0, text.len()];
        parity(&AsciiWitness, text, &offsets);
        parity(&Width32Witness, text, &offsets);
        parity(&UnicodeWitness, text, &offsets);
    }
    for length in [31, 32, 33, 4095, 4096, 4097] {
        for suffix in ["12", "1", "\u{e9}12", "\u{1f980}"] {
            let text = format!("{}{suffix}", "a".repeat(length));
            parity(&AsciiWitness, &text, &[0, text.len()]);
        }
    }
}

#[expect(
    clippy::trivial_regex,
    reason = "the reference regex engine is deliberately compared on this literal fixture"
)]
#[test]
fn dense_literal_fallback_keeps_verified_prefix_and_unverified_candidate() {
    let searcher = Substring::new(b"ab~c");
    let reference = regex::bytes::Regex::new("ab~c").expect("literal regex");
    for successes in [0, 1, 3] {
        for failures in [14, 15, 16, 17, 32] {
            let text = format!(
                "{}{}{}ab~cab~c!",
                "ab~c!".repeat(successes),
                "!".repeat(1024),
                "xx~x".repeat(failures)
            );
            let bytes = text.as_bytes();
            let expected = reference.find_iter(bytes).count();
            assert_eq!(searcher.count_with_byte_probe(bytes, 4, b'~', 2), expected);
            for from in [0, successes * 5, successes * 5 + 513, text.len()] {
                assert_eq!(
                    searcher.find_with_byte_probe(bytes, from, b'~', 2),
                    reference.find_at(bytes, from).map(|m| m.start()),
                    "successes={successes}, failures={failures}, from={from}"
                );
            }
        }
    }
}

#[test]
fn merged_literal_density_and_minimum_length_keep_priority() {
    for patterns in [
        vec!["ab~c", "ab~cab", "xy~z"],
        vec!["ab~cab", "ab~c", "xy~z"],
        vec!["xy~z", "ab~c"],
    ] {
        let merged = MergedLiteralSet::new(&patterns);
        let reference =
            regex::bytes::Regex::new(&patterns.join("|")).expect("literal alternatives");
        for failures in [14, 15, 16, 17, 32] {
            for text in [
                String::new(),
                "ab~".to_owned(),
                "ab~c".to_owned(),
                format!(
                    "ab~c!{}{}ab~cabxy~zab~c",
                    "!".repeat(1024),
                    "xx~x".repeat(failures)
                ),
            ] {
                assert_eq!(
                    merged.count(text.as_bytes()),
                    reference.find_iter(text.as_bytes()).count(),
                    "{patterns:?}, failures={failures}"
                );
            }
        }
    }
    let empty = MergedLiteralSet::new(&[]);
    for bytes in [b"".as_slice(), b"a", b"ab~c"] {
        assert_eq!(empty.count(bytes), 0);
    }
}

#[test]
fn disjoint_literal_pair_counts_through_a_shared_byte_and_its_dense_fallback() {
    const PREPARED: regexity::_private::DisjointSuffixLiterals<'static, 3, 5> =
        regexity::_private::DisjointSuffixLiterals::new(b"-ci", b"-devx");

    let shared_lead = (b"-ci", b"-devx");

    let reference = regex::bytes::Regex::new("-ci|-devx").expect("literal pair");
    for density in [1, 7, 64, 200] {
        for len in [0, 9, 1023, 1024, 1025, 3000] {
            let mut text = vec![b'a'; len];
            for at in (0..len).step_by(density) {
                text[at] = b'-';
            }
            for (at, literal) in [
                (len / 3, &b"-ci"[..]),
                (len / 2, b"-devx"),
                (len.saturating_sub(5), b"-devx"),
            ] {
                if at + literal.len() <= len {
                    text[at..at + literal.len()].copy_from_slice(literal);
                }
            }
            assert_eq!(
                regexity::_private::helpers::count_disjoint_suffix_literals(
                    &text,
                    shared_lead.0,
                    shared_lead.1
                ),
                reference.find_iter(&text).count(),
                "density={density} len={len}"
            );
            assert_eq!(
                PREPARED.count(&text),
                reference.find_iter(&text).count(),
                "prepared density={density} len={len}"
            );
        }
    }
}
#[test]
fn prepared_disjoint_literals_preserve_probe_offsets_and_dense_fallbacks() {
    const EMPTY: regexity::_private::DisjointSuffixLiterals<'static, 0, 1> =
        regexity::_private::DisjointSuffixLiterals::new(b"", b"x");

    fn check<const N: usize, const M: usize>(first: &[u8; N], second: &[u8; M], probe: u8) {
        let prepared = regexity::_private::DisjointSuffixLiterals::new(first, second);
        let pattern = format!(
            "{}|{}",
            regex::escape(
                std::str::from_utf8(first)
                    .expect("test fixture must compile or produce the expected match")
            ),
            regex::escape(
                std::str::from_utf8(second)
                    .expect("test fixture must compile or produce the expected match")
            )
        );
        let reference = regex::bytes::Regex::new(&pattern)
            .expect("test fixture must compile or produce the expected match");
        for len in [0, 7, 1023, 1024, 1025, 4096] {
            let mut text = vec![probe; len];
            for literal in [first.as_slice(), second.as_slice(), first, second] {
                text.extend_from_slice(literal);
                text.extend(iter::repeat_n(probe, 1024));
            }
            assert_eq!(
                prepared.count(&text),
                reference.find_iter(&text).count(),
                "{pattern}: len={len}"
            );
        }
    }
    check(b"-ci", b"+devx", b'c');
    check(b"r@x", b"@yy", b'@');
    check(b"ab~", b"xy~", b'~');

    assert_eq!(EMPTY.count(b"xxx"), 3);
}

regex!(
    RequiredPairRejection,
    r"\b[a-zA-Z0-9]([a-zA-Z0-9._%-]*[a-zA-Z0-9])?@[a-zA-Z0-9]([a-zA-Z0-9.-]*[a-zA-Z0-9])?\.[a-zA-Z]{2,}\b",
    dialect = Rust
);

#[test]
fn disjoint_literal_preparation_accepts_long_literals_in_a_constant() {
    const FIRST: [u8; 4096] = {
        let mut bytes = [b'a'; 4096];
        bytes[0] = b'X';
        bytes
    };
    const SECOND: [u8; 4096] = {
        let mut bytes = [b'b'; 4096];
        bytes[0] = b'Y';
        bytes
    };
    const PREPARED: regexity::_private::DisjointSuffixLiterals<'static, 4096, 4096> =
        regexity::_private::DisjointSuffixLiterals::new(&FIRST, &SECOND);
    let mut text = FIRST.to_vec();
    text.extend_from_slice(&SECOND);
    assert_eq!(PREPARED.count(&text), 2);
    text[FIRST.len() - 1] = b'q';
    assert_eq!(PREPARED.count(&text), 1);
}

#[test]
fn required_pair_retries_preserve_later_required_bytes_and_valid_matches() {
    for len in [0, 32, 256, 4096] {
        let prefix = format!("{} ", ". ".repeat(len));
        for suffix in [
            "",
            "a.bc",
            "x@y",
            "a@b.cd",
            "aa...@b.cd",
            "\u{e9} a@b.cd \u{3bb} xx@yy.zz",
        ] {
            let text = format!("{prefix}{suffix}");
            parity(&RequiredPairRejection, &text, &[0, text.len()]);
        }
    }
}
