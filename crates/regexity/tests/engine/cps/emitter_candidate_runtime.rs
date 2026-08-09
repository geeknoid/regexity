#![allow(missing_docs, reason = "generated emitter runtime regressions")]

use regexity::{Regex, regex};
use regexity_macros_impl::proc_macro2::{Delimiter, TokenStream, TokenTree};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

type Slots = Vec<Option<(usize, usize)>>;

#[derive(Clone, Copy)]
enum Route {
    Leaf,
    General,
    ScalarBytes,
    ScalarRanges,
    ScalarHigh,
    ScalarUnfiltered,
    ScalarLazy,
    BitmapRange,
    BitmapLow,
    BitmapHigh,
    BitmapWhole,
    BitmapSparse,
}

fn function_bodies(tokens: TokenStream) -> Vec<(String, String)> {
    let tokens: Vec<_> = tokens.into_iter().collect();
    let mut bodies = Vec::new();
    for (index, token) in tokens.iter().enumerate() {
        if matches!(token, TokenTree::Ident(name) if name == "fn") {
            if let Some(TokenTree::Ident(name)) = tokens.get(index + 1)
                && let Some(body) = tokens[index + 2..].iter().find_map(|token| match token {
                    TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                        Some(group.stream().to_string().split_whitespace().collect())
                    }
                    _ => None,
                })
            {
                bodies.push((name.to_string(), body));
            }
        } else if let TokenTree::Group(group) = token {
            bodies.extend(function_bodies(group.stream()));
        }
    }
    bodies
}

fn assert_route(pattern: &str, dialect: Dialect, route: Route) {
    let (tokens, facts) = RegexBuilder::new("EmitterRuntimeRoute", pattern)
        .dialect(dialect)
        .force_backend(PlanBackend::Cps)
        .build_reporting()
        .expect("runtime witness compiles through the same forced backend");
    assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
    let bodies = function_bodies(tokens);
    let found = bodies.iter().any(|(name, body)| match route {
        Route::Leaf => {
            name.contains("capopen")
                && body.contains("(bytes,caps,pos)?;")
                && body.contains("Some((pos,end))")
                && body.contains("]=prev;")
        }
        Route::General => name.contains("capopen") && body.contains("Some((pos,pos))"),
        Route::ScalarLazy => {
            body.contains("decode_char(bytes,p)")
                && body.contains("whilecount<")
                && body.contains("p+=clen;")
        }
        Route::BitmapRange => body.contains("asu32") && body.contains("97u32..=122u32"),
        Route::BitmapLow => body.contains("asu32") && body.contains("0u32..=1u32"),
        Route::BitmapHigh => body.contains("asu32") && body.contains("126u32..=127u32"),
        Route::BitmapWhole => body.contains("asu32") && body.contains("0u32..=127u32"),
        Route::BitmapSparse => body.contains("u128>>"),
        route => {
            body.contains("decode_char(bytes,end)")
                && body.contains("letmutp=end;")
                && body.contains("letmutc=count;")
                && (body.contains("prev_char_boundary(bytes,p)")
                    || body.contains("prev_char_boundary(bytes,p-1)"))
                && match route {
                    Route::ScalarBytes => {
                        body.contains("p==end||bytes.get(p).is_some_and")
                            && body.contains(".contains(byte)")
                    }
                    Route::ScalarRanges => {
                        body.contains("p==end||bytes.get(p).is_some_and")
                            && body.contains("(0u8..=127u8).contains(&byte)")
                            && body.contains("false&&byte>=0x80")
                    }
                    Route::ScalarHigh => {
                        body.contains("p==end||bytes.get(p).is_some_and")
                            && body.contains("true&&byte>=0x80")
                    }
                    Route::ScalarUnfiltered => body.contains("p==end||true"),
                    _ => false,
                }
        }
    });
    assert!(
        found,
        "fixture no longer reaches its emitter route: {pattern}"
    );
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn actual_slots(captures: regexity::Captures<'_, str>) -> Slots {
    captures
        .iter()
        .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
        .collect()
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn reference_slots(captures: regex::Captures<'_>) -> Slots {
    captures
        .iter()
        .map(|matched| matched.map(|matched| (matched.start(), matched.end())))
        .collect()
}

#[expect(
    clippy::too_many_lines,
    reason = "the test keeps its table fixture and all dependent assertions together"
)]
#[track_caller]
fn compare(ours: &impl Regex<str>, reference: &regex::Regex, text: &str) {
    let context = format!("{}/{text:?}", ours.as_str());
    assert_eq!(ours.captures_len(), reference.captures_len(), "{context}");
    assert_eq!(
        ours.static_captures_len(),
        reference.static_captures_len(),
        "{context}"
    );
    assert_eq!(
        ours.capture_names().collect::<Vec<_>>(),
        reference.capture_names().collect::<Vec<_>>(),
        "{context}"
    );
    let expected: Vec<_> = reference
        .find_iter(text)
        .map(|matched| (matched.start(), matched.end()))
        .collect();
    assert_eq!(
        ours.find_iter(text)
            .map(|matched| (matched.start(), matched.end()))
            .collect::<Vec<_>>(),
        expected,
        "{context}"
    );
    assert_eq!(ours.count(text), expected.len(), "{context}");
    assert_eq!(
        ours.count_span_bytes(text),
        expected
            .iter()
            .map(|(start, end)| end - start)
            .sum::<usize>(),
        "{context}"
    );
    assert_eq!(ours.is_match(text), reference.is_match(text), "{context}");
    assert_eq!(
        ours.find(text)
            .map(|matched| (matched.start(), matched.end())),
        expected.first().copied(),
        "{context}"
    );
    assert_eq!(
        ours.captures(text).map(actual_slots),
        reference.captures(text).map(reference_slots),
        "{context}"
    );
    assert_eq!(
        ours.captures_iter(text)
            .map(actual_slots)
            .collect::<Vec<_>>(),
        reference
            .captures_iter(text)
            .map(reference_slots)
            .collect::<Vec<_>>(),
        "{context}"
    );
    let mut locations = ours.capture_locations();
    let mut reference_locations = reference.capture_locations();
    assert_eq!(
        ours.captures_read(&mut locations, text)
            .map(|matched| (matched.start(), matched.end())),
        reference
            .captures_read(&mut reference_locations, text)
            .map(|matched| (matched.start(), matched.end())),
        "{context}"
    );
    // Reuse buffers across successful and failed retries; only successful reads
    // specify buffer contents in both public APIs.
    for at in text
        .char_indices()
        .map(|(at, _)| at)
        .chain([text.len(), text.len() + 1])
        .rev()
    {
        if at > text.len() {
            assert!(ours.find_at(text, at).is_none(), "{context}/start={at}");
            assert!(ours.captures_at(text, at).is_none(), "{context}/start={at}");
            assert!(
                ours.captures_read_at(&mut locations, text, at).is_none(),
                "{context}/start={at}"
            );
            assert!(!ours.is_match_at(text, at), "{context}/start={at}");
            continue;
        }
        let expected = reference.find_at(text, at).map(|m| (m.start(), m.end()));
        assert_eq!(
            ours.find_at(text, at).map(|m| (m.start(), m.end())),
            expected,
            "{context}/start={at}"
        );
        assert_eq!(
            ours.is_match_at(text, at),
            reference.is_match_at(text, at),
            "{context}/start={at}"
        );
        assert_eq!(
            ours.captures_at(text, at).map(actual_slots),
            reference.captures_at(text, at).map(reference_slots),
            "{context}/start={at}"
        );
        let actual = ours
            .captures_read_at(&mut locations, text, at)
            .map(|m| (m.start(), m.end()));
        let expected = reference
            .captures_read_at(&mut reference_locations, text, at)
            .map(|m| (m.start(), m.end()));
        assert_eq!(actual, expected, "{context}/start={at}");
        if actual.is_some() {
            assert_eq!(locations.len(), ours.captures_len(), "{context}");
            for slot in 0..ours.captures_len() {
                assert_eq!(
                    locations.get(slot),
                    reference_locations.get(slot),
                    "{context}/start={at}/slot={slot}"
                );
            }
        }
    }
    let template = "<$0|${1}|${2}|${3}>";
    assert_eq!(
        ours.replace(text, template),
        reference.replace(text, template),
        "{context}"
    );
    assert_eq!(
        ours.replace_all(text, template),
        reference.replace_all(text, template),
        "{context}"
    );
    assert_eq!(
        ours.split(text).collect::<Vec<_>>(),
        reference.split(text).collect::<Vec<_>>(),
        "{context}"
    );
    for limit in [0, 1, 2, 4] {
        // Regexity documents an upper bound; regex reserves zero for unlimited.
        if limit == 0 {
            assert_eq!(ours.replacen(text, limit, template), text, "{context}");
        } else {
            assert_eq!(
                ours.replacen(text, limit, template),
                reference.replacen(text, limit, template),
                "{context}/limit={limit}"
            );
        }
        assert_eq!(
            ours.splitn(text, limit).collect::<Vec<_>>(),
            reference.splitn(text, limit).collect::<Vec<_>>(),
            "{context}/limit={limit}"
        );
    }
}

fn corpus() -> Vec<String> {
    let mut texts = [
        "",
        "a",
        "ab",
        "abc",
        "aa",
        "aaa",
        "aaaa",
        "aabc",
        "zac",
        "zabc",
        "zabac",
        "zababc",
        "x",
        "yz",
        "abxZ",
        "abyzZ",
        "abxyzz",
        "abxy",
        "abx",
        "abcdefx",
        "abcdefgx",
        "ab1c",
        "ab\nx",
        "ab\u{0}Z",
        "\u{e9}",
        "\u{1f980}",
        "a\u{e9}\u{1f980}xZ",
        "\u{e9}\u{20ac}yzZ",
        "\u{1f980}\u{1f980}x",
        "\u{e9}a\u{1f980}b\u{20ac}cx",
        "\u{e9}abx \u{1f980}abyz",
        "ab\u{e9}Z",
        "ab\u{100}Z",
        "ab\u{7f}Z",
        "ab\u{80}Z",
        "!a a! abc\nabc",
        "a\nb",
        "abcabc",
        "abxyzabxyz",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect::<Vec<_>>();
    // Include both ASCII bitmap endpoints and holes, and every UTF-8 width.
    for ch in (0..=127).filter_map(char::from_u32).chain([
        '\u{80}',
        '\u{e9}',
        '\u{100}',
        '\u{20ac}',
        '\u{1f980}',
        '\u{10ffff}',
    ]) {
        texts.push(format!("z{ch}abc{ch}x"));
        texts.push(format!("ab{ch}Z"));
    }
    for width in [0, 1, 2, 5, 6, 7, 12] {
        texts.push(format!("{}xZ", "\u{e9}".repeat(width)));
        texts.push(format!("{}yzZ", "\u{1f980}".repeat(width)));
        texts.push(format!("{}xZ", "a".repeat(width)));
    }
    texts
}

macro_rules! runtime_fixture {
    ($test:ident, $matcher:ident, $pattern:literal, $route:ident) => {
        regex!($matcher, $pattern, dialect = Rust, force_backend = Cps);

        #[test]
        fn $test() {
            assert_route($pattern, Dialect::Rust, Route::$route);
            let reference = regex::Regex::new($pattern).expect("valid Rust oracle pattern");
            for text in corpus() {
                compare(&$matcher, &reference, &text);
            }
        }
    };
}

runtime_fixture!(leaf_literal_retry, Literal, r"(?:(a)b|a)c", Leaf);
runtime_fixture!(leaf_dot_retry, Dot, r"(?:(.)b|a)c", Leaf);
runtime_fixture!(leaf_class_retry, Class, r"(?:(?<letter>[a-z])b|a)c", Leaf);
runtime_fixture!(leaf_multi_retry, Multi, r"(?:(abc)d|abc)", Leaf);
runtime_fixture!(leaf_empty, Empty, r"()a", Leaf);
runtime_fixture!(leaf_anchor, Anchor, r"(^)a", Leaf);
runtime_fixture!(leaf_boundary, Boundary, r"(\b)a", Leaf);
runtime_fixture!(leaf_unicode, Unicode, r"(\x{1f980})x|a", Leaf);
runtime_fixture!(
    completed_capture_survives_branch_failure,
    Completed,
    r"(z)(?:(a)b|a)c",
    Leaf
);
runtime_fixture!(
    repeated_literal_capture_restored,
    RepeatedLiteral,
    r"(a)+a",
    Leaf
);
runtime_fixture!(repeated_dot_capture_restored, RepeatedDot, r"(.)+.", Leaf);
runtime_fixture!(
    repeated_class_capture_restored,
    RepeatedClass,
    r"([a-z])+[a-z]",
    Leaf
);
runtime_fixture!(
    failed_iteration_preserves_completed_capture,
    Iteration,
    r"(?:(a)b|c){1,3}a",
    Leaf
);
runtime_fixture!(nested_capture_general_control, Nested, r"((a))a", General);
runtime_fixture!(
    multianswer_capture_general_control,
    General,
    r"(a+)a",
    General
);

runtime_fixture!(
    scalar_exact_candidates,
    Exact,
    r"\A([\s\S]{2,6})(?:x|yz)",
    ScalarBytes
);
runtime_fixture!(
    scalar_class_candidates,
    SmallClass,
    r"\A([\s\S]{2,6})[a-z]",
    ScalarBytes
);
runtime_fixture!(
    scalar_ascii_ranges,
    AsciiRanges,
    r"\A([\s\S]{2,6})[\x00-\x7f]",
    ScalarRanges
);
runtime_fixture!(
    scalar_high_byte_superset,
    HighRanges,
    r"\A([\s\S]{2,6})[^\x00-\x60\x7b-\x7f]",
    ScalarHigh
);
runtime_fixture!(
    scalar_nullable_suffix_initial_endpoint,
    Nullable,
    r"\A([\s\S]{2,6})(x?)",
    ScalarUnfiltered
);
runtime_fixture!(
    scalar_boundary_uses_original_input,
    WordBoundary,
    r"\A([\s\S]{2,6})\b",
    ScalarUnfiltered
);
runtime_fixture!(
    scalar_unknown_unicode_suffix,
    Unknown,
    r"\A([\s\S]{2,6})(?:\x{e9}|x)",
    ScalarUnfiltered
);
runtime_fixture!(
    scalar_partial_unicode_class,
    PartialClass,
    r"\A([\s\S]{2,6})[a-z\x{100}-\x{17f}]",
    ScalarUnfiltered
);
runtime_fixture!(
    scalar_unbounded_giveback,
    Unbounded,
    r"\A([\s\S]{2,})(?:x|yz)",
    ScalarBytes
);
runtime_fixture!(
    scalar_unanchored_absolute_positions,
    Unanchored,
    r"([\s\S]{2,6})(?:x|yz)",
    ScalarBytes
);
runtime_fixture!(
    scalar_boundary_prefix_absolute_context,
    BoundaryPrefix,
    r"\b([\s\S]{2,6})(?:x|yz)",
    ScalarBytes
);
runtime_fixture!(
    scalar_trailing_end_of_input,
    EndOfInput,
    r"\A([\s\S]{2,6})(?:x|yz)\z",
    ScalarBytes
);
runtime_fixture!(
    scalar_lazy_bounded,
    Lazy,
    r"\A([\s\S]{2,6}?)(?:x|yz)",
    ScalarLazy
);
runtime_fixture!(
    scalar_lazy_unbounded,
    LazyUnbounded,
    r"\A([\s\S]{2,}?)(?:x|yz)",
    ScalarLazy
);
runtime_fixture!(
    bitmap_contiguous_endpoints,
    Contiguous,
    r"([a-z])x|Z",
    BitmapRange
);
runtime_fixture!(
    bitmap_negated_endpoints,
    Negated,
    r"([^a-z])x|Z",
    BitmapRange
);
runtime_fixture!(
    bitmap_discontiguous_holes,
    Sparse,
    r"([a-cx-z])x|Z",
    BitmapSparse
);
runtime_fixture!(
    bitmap_lowest_valid_interval,
    Lowest,
    r"([\x00-\x01])x|Z",
    BitmapLow
);
runtime_fixture!(
    bitmap_highest_valid_interval,
    Highest,
    r"([\x7e-\x7f])x|Z",
    BitmapHigh
);
runtime_fixture!(
    bitmap_full_ascii_interval,
    Whole,
    r"([\x00-\x7f])x|Z",
    BitmapWhole
);
runtime_fixture!(
    bitmap_negated_full_ascii_interval,
    NegatedWhole,
    r"([^\x00-\x7f])x|Z",
    BitmapWhole
);

regex!(
    CaptureReadingChild,
    r"(a)(\1)",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    LookaroundChild,
    r"((?=a))a",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    AtomicRollback,
    r"(z)(?:(?>(a))b|a)c",
    dialect = Pcre,
    force_backend = Cps
);

#[test]
fn capture_reading_and_lookaround_children_retain_general_capture_semantics() {
    assert_route(CaptureReadingChild.as_str(), Dialect::Pcre, Route::General);
    assert_route(LookaroundChild.as_str(), Dialect::Pcre, Route::General);
    // These equivalences are exact: the backreference always refers to "a",
    // the lookahead captures empty only before the required "a", and the
    // atomic body has only one possible endpoint.
    let backreference = regex::Regex::new(r"(a)(a)").expect("exact backreference oracle");
    let lookaround = regex::Regex::new(r"()a").expect("exact lookaround oracle");
    let atomic = regex::Regex::new(r"(z)(?:(a)b|a)c").expect("single-answer atomic oracle");
    for text in corpus() {
        compare(&CaptureReadingChild, &backreference, &text);
        compare(&LookaroundChild, &lookaround, &text);
        compare(&AtomicRollback, &atomic, &text);
    }
}

regex!(
    BackwardLeaf,
    r"(?<=(\x{e9}))x",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    BackreferenceRollback,
    r"(?:(a)+a\1)|aa",
    dialect = Pcre,
    force_backend = Cps
);

#[test]
fn backward_leaf_capture_preserves_absolute_multibyte_positions() {
    assert_route(BackwardLeaf.as_str(), Dialect::Pcre, Route::Leaf);
    let text = "!\u{e9}x \u{e9}x";
    for at in [0, 1, 3, 4, 5, 7, 8, 9] {
        let expected = if at <= 3 {
            Some(vec![Some((3, 4)), Some((1, 3))])
        } else if at <= 7 {
            Some(vec![Some((7, 8)), Some((5, 7))])
        } else {
            None
        };
        assert_eq!(
            BackwardLeaf.captures_at(text, at).map(actual_slots),
            expected
        );
        assert_eq!(
            BackwardLeaf.find_at(text, at).map(|m| (m.start(), m.end())),
            expected.as_ref().and_then(|slots| slots[0])
        );
    }
    assert_eq!(BackwardLeaf.count(text), 2);
    assert_eq!(
        BackwardLeaf
            .captures_iter(text)
            .map(actual_slots)
            .collect::<Vec<_>>(),
        vec![
            vec![Some((3, 4)), Some((1, 3))],
            vec![Some((7, 8)), Some((5, 7))],
        ]
    );
    assert!(BackwardLeaf.captures("ex").is_none());
}

#[test]
fn failed_leaf_continuation_restores_capture_before_backreference_and_alternate() {
    assert_route(BackreferenceRollback.as_str(), Dialect::Pcre, Route::Leaf);
    for (text, expected) in [
        ("aaa", Some(vec![Some((0, 3)), Some((0, 1))])),
        ("aaaa", Some(vec![Some((0, 4)), Some((1, 2))])),
        ("aa", Some(vec![Some((0, 2)), None])),
        ("a", None),
        ("", None),
        ("\u{e9}aaa", Some(vec![Some((2, 5)), Some((2, 3))])),
    ] {
        assert_eq!(
            BackreferenceRollback.captures(text).map(actual_slots),
            expected,
            "{text:?}"
        );
    }
}
