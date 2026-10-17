//! Public held-out contracts for indexed resume, folded scanning, and anchored envelopes.

use regexity::{Regex, regex};

macro_rules! operation_oracle {
    ($name:ident, $haystack:ty, $reference:ty) => {
        fn $name<R: Regex<$haystack>>(
            matcher: &R,
            reference: &$reference,
            text: &$haystack,
            offsets: &[usize],
        ) {
            let spans = reference
                .find_iter(text)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>();
            assert_eq!(matcher.count(text), spans.len(), "{}", matcher.as_str());
            assert_eq!(
                matcher.count_span_bytes(text),
                spans.iter().map(|(start, end)| end - start).sum::<usize>(),
                "{}",
                matcher.as_str()
            );
            assert_eq!(
                matcher
                    .find_iter(text)
                    .map(|m| (m.start(), m.end()))
                    .collect::<Vec<_>>(),
                spans,
                "{}",
                matcher.as_str()
            );
            assert_eq!(
                matcher
                    .captures_iter(text)
                    .map(|caps| {
                        (0..caps.len())
                            .map(|id| caps.get(id).map(|m| (m.start(), m.end())))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>(),
                reference
                    .captures_iter(text)
                    .map(|caps| {
                        caps.iter()
                            .map(|m| m.map(|m| (m.start(), m.end())))
                            .collect::<Vec<_>>()
                    })
                    .collect::<Vec<_>>(),
                "{}",
                matcher.as_str()
            );
            let mut locations = matcher.capture_locations();
            // Reverse replay reuses successful capture storage after intervening misses.
            for &from in offsets.iter().chain(offsets.iter().rev()) {
                let expected = reference.find_at(text, from).map(|m| (m.start(), m.end()));
                assert_eq!(matcher.is_match_at(text, from), expected.is_some());
                assert_eq!(
                    matcher.find_at(text, from).map(|m| (m.start(), m.end())),
                    expected,
                    "{}, offset {from}",
                    matcher.as_str()
                );
                let captures = reference.captures_at(text, from).map(|caps| {
                    caps.iter()
                        .map(|m| m.map(|m| (m.start(), m.end())))
                        .collect::<Vec<_>>()
                });
                assert_eq!(
                    matcher.captures_at(text, from).map(|caps| {
                        (0..caps.len())
                            .map(|id| caps.get(id).map(|m| (m.start(), m.end())))
                            .collect::<Vec<_>>()
                    }),
                    captures
                );
                assert_eq!(
                    matcher
                        .captures_read_at(&mut locations, text, from)
                        .map(|m| (m.start(), m.end())),
                    expected
                );
                if let Some(captures) = captures {
                    assert_eq!(
                        (0..locations.len())
                            .map(|id| locations.get(id))
                            .collect::<Vec<_>>(),
                        captures,
                        "{}, reused captures at {from}",
                        matcher.as_str()
                    );
                }
            }
            assert_eq!(matcher.count(text), spans.len(), "reused Count");
        }
    };
}

operation_oracle!(text_operations, str, regex::Regex);
operation_oracle!(byte_operations, [u8], regex::bytes::Regex);

fn check_text<R: Regex>(matcher: &R, text: &str) {
    let offsets = text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len()])
        .collect::<Vec<_>>();
    check_selected_text(matcher, text, &offsets);
}

fn check_selected_text<R: Regex>(matcher: &R, text: &str, offsets: &[usize]) {
    let reference = regex::Regex::new(matcher.as_str()).expect("shared Rust syntax");
    text_operations(matcher, &reference, text, offsets);
}

fn check_bytes<R: Regex<[u8]>>(matcher: &R, text: &[u8]) {
    let reference = regex::bytes::RegexBuilder::new(matcher.as_str())
        .unicode(false)
        .build()
        .expect("ASCII-oriented byte syntax");
    byte_operations(
        matcher,
        &reference,
        text,
        &(0..=text.len()).collect::<Vec<_>>(),
    );
}

macro_rules! marker_matchers {
    ($($name:ident, $pattern:literal $(, $option:ident = $value:ident)?);+ $(;)?) => {
        $(regex!($name, $pattern, dialect = Rust $(, $option = $value)?);)+
    };
}

marker_matchers! {
    BareFirst, r"(?:\w|\w~(?:ab|a)|\w~'[^']*')+";
    BareFirstNfa, r"(?:\w|\w~(?:ab|a)|\w~'[^']*')+", force_backend = Nfa;
    BareMiddle, r"(?:\w~(?:ab|a)|\w|\w~'[^']*')+", force_backend = Nfa;
    BareLast, r"(?:\w~(?:ab|a)|\w~'[^']*'|\w)+", force_backend = Nfa;
    AssertTail, r"(?:\w~\b[ab]+|\w)+", force_backend = Nfa;
    Rerouted, r"(?:\w~(?:ab|a)|\w~'[^']*'|\w)+", force_operation = CountSpan;
}

const fn marker_samples() -> &'static [&'static str] {
    &[
        "",
        "~",
        "a~",
        "abc~ab",
        "a~aba~a",
        "a~''b",
        "a~'unclosed",
        "ab~'x'c~'y'd",
        "a~~b~ab~~c",
        "a~'x~y'b",
        "!ab~ab!cd~a",
        "\u{e9}~ab",
        "\u{4e2d}~a",
        "\u{1f980}~ab",
        "\u{661}~a",
        "a\u{301}~ab",
        "a\u{200d}~ab",
        "\u{1f980}ab~'x'\u{e9}c~ab",
        "a~ab\nb~a\n",
        "a~'unterminated\n",
        "a~'a'b~''c~",
    ]
}

#[test]
fn shared_marker_nondeterministic_tails_preserve_branch_priority_and_context() {
    for &text in marker_samples() {
        check_text(&BareFirst, text);
        check_text(&BareFirstNfa, text);
        check_text(&BareMiddle, text);
        check_text(&BareLast, text);
        check_text(&AssertTail, text);
        check_text(&Rerouted, text);
    }
}

#[test]
fn marker_resume_crosses_dispatch_and_index_width_boundaries() {
    for size in [4095, 4096, 4097, 65_534, 65_535, 65_536, 65_537] {
        for tail in ["~ab", "~'unterminated", "~''b~'x'c~"] {
            let text = format!("!{}{tail}", "a".repeat(size - tail.len() - 1));
            assert_eq!(text.len(), size);
            let offsets = [0, 1, size / 2, size - tail.len(), size];
            check_selected_text(&BareLast, &text, &offsets);
            check_selected_text(&BareFirstNfa, &text, &offsets);
            check_selected_text(&AssertTail, &text, &offsets);
            check_selected_text(&Rerouted, &text, &offsets);
        }
    }
}

#[test]
fn marker_resume_rewinds_one_complete_unicode_scalar() {
    for scalar in ["a", "\u{e9}", "\u{4e2d}", "\u{10400}"] {
        for size in [4095, 4096, 4097] {
            let text = format!("!{}{scalar}~'x'ab~", "b".repeat(size));
            let at = 1 + size;
            let offsets = [0, 1, at, at + scalar.len(), text.len()];
            let reference = regex::Regex::new(BareLast.as_str()).expect("Rust marker syntax");
            text_operations(&BareLast, &reference, &text, &offsets);
        }
    }
}

#[test]
fn captures_lazy_and_bounded_marker_controls_keep_their_contracts() {
    regex!(
        Captured,
        r"(?:(?<key>\w)~(?<value>ab|a)|(?<bare>\w))+",
        dialect = Rust
    );
    regex!(Lazy, r"(?:\w~(?:ab|a)|\w)+?", dialect = Rust);
    regex!(Bounded, r"(?:\w~(?:ab|a)|\w){1,3}", dialect = Rust);
    regex!(DuplicateBare, r"(?:\w|\w~(?:ab|a)|\w)+", dialect = Rust);
    for &text in marker_samples() {
        check_text(&Captured, text);
        check_text(&Lazy, text);
        check_text(&Bounded, text);
        check_text(&DuplicateBare, text);
    }
}

#[test]
fn byte_marker_count_checks_invalid_utf8_and_all_byte_offsets() {
    regex!(
        Bytes,
        r"(?:[a-h]|[a-h]~(?:ab|a)|[a-h]~'[^']*')+",
        bytes,
        dialect = Rust,
        force_backend = Nfa
    );
    for text in [
        b"".as_slice(),
        b"abc~ab",
        b"\xffab~'x'\x80cd~ab",
        b"a~''b~'unclosed",
        b"a~~b~ab",
    ] {
        check_bytes(&Bytes, text);
    }
    for size in [4095, 4096, 4097, 65_534, 65_535, 65_536, 65_537] {
        let mut text = vec![b'a'; size - 4];
        text.extend_from_slice(b"~ab\xff");
        let reference = regex::bytes::Regex::new(Bytes.as_str()).expect("ASCII byte marker");
        byte_operations(&Bytes, &reference, &text, &[0, size / 2, size - 4, size]);
    }
}

regex!(
    FoldS,
    r"(?i:seam)[0-9]{2}\b",
    dialect = Rust,
    force_backend = OnePass
);
regex!(
    FoldK,
    r"(?i:kite)[0-9]{2}\b",
    dialect = Rust,
    force_backend = Cps
);
regex!(FoldAuto, r"(?i:seam)[0-9]{2}\b", dialect = Rust);
regex!(
    FoldInner,
    r"[ab]{2}(?i:skiff)[0-9]\b",
    dialect = Rust,
    force_backend = Cps
);

#[test]
fn folded_scan_guards_keep_exceptional_folds_before_and_after_start() {
    for text in [
        "",
        "seam12 kite34",
        "SEAM12 KITE34",
        "seam1 seam123 seam12!",
        "\u{17f}eam12 \u{212a}ite34",
        "\u{17f}!seam12 \u{212a}!kite34",
        "seam12!\u{17f} kite34!\u{212a}",
        "\u{e9}seam12\u{1f980}kite34",
        "no matching literal",
        "seam12_\u{301}kite34\u{200d}",
    ] {
        check_text(&FoldS, text);
        check_text(&FoldK, text);
        check_text(&FoldAuto, text);
    }
}

#[test]
fn reverse_inner_folded_candidates_reject_prefixes_without_losing_later_matches() {
    for text in [
        "",
        "xxskiff1 aaskiff2",
        "abSKIFF3 ba\u{17f}\u{212a}iff4",
        "\u{212a}xxskiff1!bbskiff9",
        "aaskiff12!bbskiff8_!aaskiff7!",
        "\u{1f980}aaskiff6\u{e9}bbskiff5",
    ] {
        check_text(&FoldInner, text);
    }
}

#[test]
fn folded_guards_handle_many_rejected_candidates_and_late_unicode() {
    for padding in [4095, 4096, 4097, 65_534, 65_535, 65_536, 65_537] {
        let text = format!(
            "{}{}aaskiff7!\u{17f}",
            "!".repeat(padding),
            "xxskiff1!".repeat(64)
        );
        let reference = regex::Regex::new(FoldInner.as_str()).expect("folded inner syntax");
        text_operations(
            &FoldInner,
            &reference,
            &text,
            &[0, padding, text.len() - 11, text.len()],
        );
    }
}

#[test]
fn byte_folded_count_uses_ascii_folding_and_original_byte_offsets() {
    regex!(
        Forward,
        r"(?i:seam)[0-9]{2}\b",
        bytes,
        dialect = Rust,
        force_backend = OnePass
    );
    regex!(
        Inner,
        r"[ab]{2}(?i:skiff)[0-9]\b",
        bytes,
        dialect = Rust,
        force_backend = Cps
    );
    for text in [
        b"".as_slice(),
        b"\xffSEAM12\x80aaskiff7!",
        b"seam1!seam123!seam12",
        "\u{17f}eam12 aaskiff7\u{212a}".as_bytes(),
        b"xxskiff1!bbSKIFF8!\xff",
    ] {
        check_bytes(&Forward, text);
        check_bytes(&Inner, text);
    }
}

regex!(Envelope, r"^\{[B-H][B-H0-8:._+-]*\}", dialect = Rust);
regex!(
    EnvelopeCaptured,
    r"^\{(?<head>[B-H])(?<tail>[B-H0-8:._+-]*)\}",
    dialect = Rust
);
regex!(UnicodeEnvelope, r"^<[^0-9<>][^<>]*>", dialect = Rust);
regex!(StrictEnvelope, r"^\{[B-H][B-H0-8:._+-]*\}$", dialect = Rust);

#[test]
#[expect(
    clippy::literal_string_with_formatting_args,
    reason = "braced envelope fixtures are literal haystacks, not formatting templates"
)]
fn anchored_envelope_ignores_unicode_only_outside_consumed_prefix() {
    for text in [
        "",
        "{B}",
        "{BC:7}",
        "{BC}\u{e9}",
        "{B}\u{1f980}",
        "{B!\u{e9}",
        "{\u{e9}}",
        "{\u{1f980}}",
        "{A}",
        "{I}",
        "{B9}",
        "{B:}",
        "<\u{e9}abc>",
        "<a\u{e9}>",
        "<a\u{1f980}>",
        "<abc>\u{1f980}",
        "<0\u{e9}>",
        "<\u{661}>",
        "<a\u{301}\u{200d}>",
        "<>",
    ] {
        check_text(&Envelope, text);
        check_text(&EnvelopeCaptured, text);
        check_text(&UnicodeEnvelope, text);
    }
}

#[test]
fn anchored_envelope_short_and_vector_scans_preserve_first_rejection() {
    for size in [
        0, 1, 30, 31, 32, 33, 4095, 4096, 4097, 65_534, 65_535, 65_536, 65_537,
    ] {
        for text in [
            format!("{{B{}}}\u{e9}", "C".repeat(size)),
            format!("{{!{}\u{e9}}}", "C".repeat(size)),
            format!("{{B{}!\u{e9}}}", "C".repeat(size)),
            format!("<a{}\u{1f980}>", "c".repeat(size)),
        ] {
            let offsets = [0, 1, text.len()];
            let reference = regex::Regex::new(Envelope.as_str()).expect("envelope syntax");
            text_operations(&Envelope, &reference, &text, &offsets);
            let reference = regex::Regex::new(UnicodeEnvelope.as_str()).expect("Unicode envelope");
            text_operations(&UnicodeEnvelope, &reference, &text, &offsets);
        }
    }
}

#[test]
fn rust_dollar_is_strict_and_pcre_end_z_keeps_one_final_newline() {
    regex!(SoftEnd, r"^\{[B-H][B-H0-8:._+-]*\}\Z", dialect = Pcre);
    for (text, strict, soft) in [
        ("", 0, 0),
        ("{B}", 1, 1),
        ("{BC}\n", 0, 1),
        ("{BC}\r\n", 0, 0),
        ("{BC}\n\n", 0, 0),
        ("{BC}\u{e9}", 0, 0),
    ] {
        assert_eq!(StrictEnvelope.count(text), strict, "Rust: {text:?}");
        assert_eq!(SoftEnd.count(text), soft, "PCRE: {text:?}");
        assert_eq!(SoftEnd.find_iter(text).count(), soft);
        check_text(&StrictEnvelope, text);
    }
}

#[test]
fn byte_anchored_envelope_count_retains_fallback_behavior() {
    regex!(Bytes, r"^\{[B-H][B-H0-8:._+-]*\}", bytes, dialect = Rust);
    for text in [
        b"".as_slice(),
        b"{B}\xff",
        b"{\xff}",
        b"\xff{BC}",
        b"{BC!}\x80",
        b"{BC}",
    ] {
        check_bytes(&Bytes, text);
    }
}

#[test]
fn indexed_resume_assertion_tails_keep_rust_anchor_context() {
    regex!(
        Dollar,
        r"(?:\w~\w$|\w)+",
        dialect = Rust,
        force_backend = Nfa
    );
    regex!(End, r"(?:\w~\w\z|\w)+", dialect = Rust, force_backend = Nfa);
    regex!(
        Start,
        r"(?:\w~\A\w|\w)+",
        dialect = Rust,
        force_backend = Nfa
    );
    regex!(
        Line,
        r"(?m:(?:\w~\w$|\w)+)",
        dialect = Rust,
        force_backend = Nfa
    );
    for text in [
        "a~b",
        "a~b\n",
        "a~b\r\n",
        "!ab~c",
        "a~b\nc~d\n",
        "\u{e9}a~b\n",
    ] {
        check_text(&Dollar, text);
        check_text(&End, text);
        check_text(&Start, text);
        check_text(&Line, text);
    }
    assert_eq!(
        Dollar
            .find_iter("a~b\n")
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        vec![0..1, 2..3]
    );
}

#[test]
fn alternating_haystacks_do_not_reuse_cached_fold_or_frontier_state() {
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for text in ["seam12", "\u{17f}eam12", "", "seam123", "SEAM34"] {
                    check_text(&FoldS, text);
                    check_text(&FoldAuto, text);
                }
                for &text in marker_samples() {
                    check_text(&BareFirstNfa, text);
                    check_text(&BareLast, text);
                }
            });
        }

        include!("support/nullable_expression8.rs");

        macro_rules! corpus_nullable_matcher {
            ($pattern:literal) => {
                regex!(CorpusNullable, $pattern, dialect = Rust);
                regex!(CorpusNullableBytes, $pattern, bytes, dialect = Rust);
            };
        }

        nullable_expression8!(corpus_nullable_matcher);

        regex!(
            NullableLines,
            r"\n(?P<left>ab|a)|(?P<right>cd)||(?P<tail>z)\n",
            dialect = Rust
        );
        regex!(
            NullableCycles,
            r"(?P<outer>(?P<inner>a?)*)|\n(?P<tail>b+)",
            dialect = Rust
        );
        regex!(
            NullableContext,
            r"(?P<start>\A)|(?P<word>\ba\b)|(?P<line>(?m:^b$))|(?P<end>\z)",
            dialect = Rust
        );

        #[test]
        fn natural_nullable_corpus_count_preserves_all_observable_match_results() {
            for text in [
                "",
                "a",
                "\n",
                "\n\n",
                "n 17 && ()",
                "\u{e9}\n\u{4e2d}\u{1f980}\n",
                "\n                abc",
                " # only n is allowed\n                n                              ",
                CorpusNullable.as_str(),
            ] {
                check_text(&CorpusNullable, text);
            }
            assert!(!CorpusNullable.as_str().contains("(?x"));
            assert_eq!(CorpusNullable.as_str().len(), 802);
            assert_eq!(CorpusNullable.count(""), 1);
            assert_eq!(CorpusNullable.count("\u{e9}\u{1f980}"), 3);
            assert_eq!(CorpusNullable.count_span_bytes("\u{e9}\u{1f980}"), 0);
        }

        #[test]
        fn nullable_captured_families_preserve_priority_and_original_start_context() {
            for text in [
                "",
                "a",
                "aa",
                "ab",
                "cd",
                "\nab\ncdz\n",
                "xa b\nb\n",
                "\u{e9}a \u{4e2d}\nb\n\u{1f980}",
                "\n\n",
            ] {
                check_text(&NullableLines, text);
                check_text(&NullableCycles, text);
                check_text(&NullableContext, text);
            }
            assert!(
                NullableContext
                    .find_at("xa", 1)
                    .is_some_and(|m| m.range() == (2..2))
            );
            assert_eq!(
                NullableContext
                    .find_iter("a\nb\n")
                    .map(|m| m.range())
                    .collect::<Vec<_>>(),
                vec![0..0, 2..3, 4..4]
            );
        }

        #[test]
        fn nullable_count_reuses_state_across_lf_and_no_lf_length_boundaries() {
            for size in [31, 32, 33, 4095, 4096, 4097, 65_535, 65_536, 65_537] {
                for text in [
                    "a".repeat(size),
                    format!("{}\nab\ncdz\n", "x".repeat(size)),
                    format!("{}\u{e9}\n\u{4e2d}\u{1f980}", "x".repeat(size)),
                ] {
                    let offsets = [0, size / 2, size, text.len()];
                    check_selected_text(&CorpusNullable, &text, &offsets);
                    check_selected_text(&NullableLines, &text, &offsets);
                }
            }
        }

        #[test]
        fn nullable_greedy_lazy_and_capture_priority_have_explicit_contracts() {
            regex!(GreedyEmpty, r"(a*)", dialect = Rust);
            regex!(LazyEmpty, r"(a*?)", dialect = Rust);
            regex!(StartOrA, r"(^|a)", dialect = Rust);
            regex!(ScalarEmpty, r"(a?)", dialect = Rust);
            for (text, greedy, lazy, start) in [
                ("a", vec![0..1], vec![0..0, 1..1], vec![0..0]),
                ("aa", vec![0..2], vec![0..0, 1..1, 2..2], vec![0..0, 1..2]),
            ] {
                assert_eq!(
                    GreedyEmpty
                        .find_iter(text)
                        .map(|m| m.range())
                        .collect::<Vec<_>>(),
                    greedy
                );
                assert_eq!(
                    LazyEmpty
                        .find_iter(text)
                        .map(|m| m.range())
                        .collect::<Vec<_>>(),
                    lazy
                );
                assert_eq!(
                    StartOrA
                        .find_iter(text)
                        .map(|m| m.range())
                        .collect::<Vec<_>>(),
                    start
                );
                check_text(&GreedyEmpty, text);
                check_text(&LazyEmpty, text);
                check_text(&StartOrA, text);
            }
            assert_eq!(
                ScalarEmpty
                    .find_iter("\u{e9}\u{1f980}")
                    .map(|m| m.range())
                    .collect::<Vec<_>>(),
                vec![0..0, 2..2, 6..6]
            );
            let caps = NullableLines
                .captures("\nab")
                .expect("first alternative matches");
            assert_eq!(caps.name("left").map(|m| m.range()), Some(1..3));
            assert!(caps.name("right").is_none());
            assert!(caps.name("tail").is_none());
        }

        #[test]
        fn nullable_byte_count_uses_byte_empty_advancement_even_for_invalid_utf8() {
            regex!(ByteEmpty, r"(a?)", bytes, dialect = Rust);
            regex!(
                ByteLines,
                r"\n(?P<left>ab|a)|(?P<right>cd)||(?P<tail>z)\n",
                bytes,
                dialect = Rust
            );
            for text in [
                b"".as_slice(),
                b"a",
                b"\xc3\xa9",
                b"\xff\nab\x80cdz\n",
                b"\xf0\x9f\n\x80",
                b"\n\n",
            ] {
                check_bytes(&ByteEmpty, text);
                check_bytes(&ByteLines, text);
                check_bytes(&CorpusNullableBytes, text);
            }
            assert_eq!(ByteEmpty.count(b"\xc3\xa9"), 3);
            assert_eq!(ByteEmpty.count_span_bytes(b"\xc3\xa9"), 0);
            assert_eq!(CorpusNullableBytes.count(b"\xc3\xa9"), 3);
            assert_eq!(CorpusNullableBytes.count_span_bytes(b"\xc3\xa9"), 0);
            assert_eq!(
                ByteEmpty
                    .find_iter(b"\xc3\xa9")
                    .map(|m| m.range())
                    .collect::<Vec<_>>(),
                vec![0..0, 1..1, 2..2]
            );
            let reference = regex::bytes::RegexBuilder::new(CorpusNullableBytes.as_str())
                .unicode(false)
                .build()
                .expect("default byte corpus syntax");
            for size in [4095, 4096, 4097] {
                for suffix in [b"\xff".as_slice(), b"\xff\nab\x80cdz\n"] {
                    let mut text = vec![b'x'; size];
                    text.extend_from_slice(suffix);
                    byte_operations(
                        &CorpusNullableBytes,
                        &reference,
                        &text,
                        &[0, size / 2, size, text.len()],
                    );
                }
            }
        }

        #[test]
        fn nullable_dollar_final_lf_difference_is_an_explicit_dialect_contract() {
            regex!(RustDollar, r"($)", dialect = Rust);
            regex!(DotNetDollar, r"($)", dialect = DotNet);
            regex!(PcreDollar, r"($)", dialect = Pcre);
            for (text, strict, soft) in [
                ("", vec![0..0], vec![0..0]),
                ("x", vec![1..1], vec![1..1]),
                ("x\n", vec![2..2], vec![1..1, 2..2]),
                ("x\n\n", vec![3..3], vec![2..2, 3..3]),
                ("\u{e9}\n", vec![3..3], vec![2..2, 3..3]),
            ] {
                check_text(&RustDollar, text);
                assert_eq!(
                    RustDollar
                        .find_iter(text)
                        .map(|m| m.range())
                        .collect::<Vec<_>>(),
                    strict
                );
                check_soft_dollar(&DotNetDollar, text, &soft);
                check_soft_dollar(&PcreDollar, text, &soft);
            }
        }

        fn check_soft_dollar<R: Regex>(matcher: &R, text: &str, spans: &[std::ops::Range<usize>]) {
            assert_eq!(matcher.count(text), spans.len());
            assert_eq!(matcher.count_span_bytes(text), 0);
            assert_eq!(
                matcher
                    .find_iter(text)
                    .map(|m| m.range())
                    .collect::<Vec<_>>(),
                spans
            );
            assert_eq!(
                matcher
                    .captures_iter(text)
                    .map(|caps| {
                        (
                            caps.get(0).expect("whole match").range(),
                            caps.get(1).expect("end capture").range(),
                        )
                    })
                    .collect::<Vec<_>>(),
                spans
                    .iter()
                    .cloned()
                    .map(|range| (range.clone(), range))
                    .collect::<Vec<_>>()
            );
            for from in text.char_indices().map(|(at, _)| at).chain([text.len()]) {
                let expected = spans.iter().find(|range| range.start >= from).cloned();
                assert_eq!(matcher.find_at(text, from).map(|m| m.range()), expected);
                assert_eq!(matcher.is_match_at(text, from), expected.is_some());
            }
        }

        #[test]
        fn nullable_delegation_does_not_change_other_backend_or_nonnullable_controls() {
            regex!(DfaControl, r"(a+?)b", dialect = Rust, force_backend = Dfa);
            regex!(
                LazyDfaControl,
                r"(a+?)b",
                dialect = Rust,
                force_backend = LazyDfa
            );
            regex!(
                NonnullableControl,
                r"\n(?P<left>ab|a)|(?P<right>cd)",
                dialect = Rust
            );
            for text in ["", "aaab", "\na\ncd", "x\u{e9}\nab\n", "b\n", "\n\n"] {
                check_text(&DfaControl, text);
                check_text(&LazyDfaControl, text);
                check_text(&NonnullableControl, text);
            }
        }

        #[test]
        #[should_panic(expected = "character boundary")]
        fn natural_nullable_find_still_rejects_interior_utf8_start() {
            let _ = CorpusNullable.find_at("\u{e9}\n", 1);
        }

        #[test]
        #[should_panic(expected = "character boundary")]
        fn natural_nullable_captures_still_reject_interior_utf8_start() {
            let _ = CorpusNullable.captures_at("\u{e9}\n", 1);
        }

        #[test]
        #[should_panic(expected = "character boundary")]
        fn natural_nullable_is_match_still_rejects_interior_utf8_start() {
            let _ = CorpusNullable.is_match_at("\u{e9}\n", 1);
        }

        #[test]
        #[should_panic(expected = "character boundary")]
        fn natural_nullable_capture_storage_still_rejects_interior_utf8_start() {
            let mut locations = CorpusNullable.capture_locations();
            let _ = CorpusNullable.captures_read_at(&mut locations, "\u{e9}\n", 1);
        }

        #[test]
        fn nullable_count_calls_do_not_share_mutable_frontiers_between_threads() {
            std::thread::scope(|scope| {
                for _ in 0..4 {
                    scope.spawn(|| {
                        for text in ["", "\nab", "a", "\u{e9}\n\u{1f980}", "cd", "\n\n"] {
                            check_text(&CorpusNullable, text);
                            check_text(&NullableLines, text);
                            check_text(&NullableCycles, text);
                        }
                    });
                }
            });
        }
    });
}
