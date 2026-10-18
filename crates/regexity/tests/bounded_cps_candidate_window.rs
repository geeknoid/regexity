#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "independent bounded CPS public contract assertions"
)]

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder, dialect::Dialect};

macro_rules! matcher {
    ($name:ident, $pattern:literal) => {
        regex!($name, $pattern, dialect = Rust, force_backend = Cps);
    };
}

matcher!(ZeroOne, r"!([^/]{0,1})X");
matcher!(OneOne, r"!([^/]{1,1})X");
matcher!(ZeroFour, r"!([^/]{0,4})X");
matcher!(OneFour, r"!([^/]{1,4})X");
matcher!(ZeroFifty, r"!([^/]{0,50})X");
matcher!(OneFifty, r"!([^/]{1,50})X");
matcher!(Ranges, r"!([\u{e9}\u{20ac}\u{1f603}a]{1,4})X");
matcher!(RangesFifty, r"!([\u{e9}\u{20ac}\u{1f603}a]{0,50})X");
matcher!(Ascii, r"!([a-z]{1,50})X");
matcher!(OptionalAscii, r"!([a-z]{0,1})X");
matcher!(Lazy, r"!([^/]{0,4}?)X");
matcher!(Nested, r"!((?:([^/]{1,4})X){1,4})Y");
matcher!(Rollback, r"!([^/]{1,4})(XQ|X)");
matcher!(Overlap, r"([^/]{1,4})XX");
matcher!(Ending, r"!([^/]{0,4})\z");
matcher!(Boundary, r"!([^/]{1,4})\bX");
matcher!(Nullable, r"([^/]{0,4})");
matcher!(SuffixRange, r"!([^/]{0,4})[A-Z]");
matcher!(SuffixSet, r"!([^/]{0,4})[XY]");
matcher!(AsciiUnbounded, r"([a-z]+)X");
regex!(
    OptionalAtomic,
    r"!([a-z]{0,4}+)X",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    Look,
    r"!([^/]{0,4})X(?=Q)",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    SearchStart,
    r"\G([^/]{0,4})X",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    PriorCapture,
    r"^(?:(a)|b){1,4}(?(1)X|Y)$",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    ByteFour,
    r"!([^/]{0,4})X",
    bytes,
    dialect = Rust,
    force_backend = Cps
);
regex!(
    ByteOne,
    r"!([^/]{1,1})X",
    bytes,
    dialect = Rust,
    force_backend = Cps
);
regex!(
    ByteFifty,
    r"!([^/]{1,50})X",
    bytes,
    dialect = Rust,
    force_backend = Cps
);

type Span = (usize, usize);

fn spans(caps: regexity::Captures<'_>) -> Vec<Option<Span>> {
    caps.iter()
        .map(|m| m.map(|m| (m.start(), m.end())))
        .collect()
}

#[track_caller]
fn parity(ours: &impl Regex<str>, text: &str) {
    let reference = regex::Regex::new(ours.as_str()).unwrap();
    let expected: Vec<_> = reference.find_iter(text).map(|m| m.range()).collect();
    let actual: Vec<_> = ours.find_iter(text).map(|m| m.range()).collect();
    assert_eq!(actual, expected, "{}/{text:?}", ours.as_str());
    assert_eq!(ours.count(text), expected.len());
    assert_eq!(
        ours.count_span_bytes(text),
        expected.iter().map(|m| m.len()).sum()
    );
    assert_eq!(ours.is_match(text), reference.is_match(text));
    assert_eq!(
        ours.find(text).map(|m| m.range()),
        reference.find(text).map(|m| m.range())
    );
    assert_eq!(
        ours.captures(text).map(spans),
        reference
            .captures(text)
            .map(|c| c.iter().map(|m| m.map(|m| (m.start(), m.end()))).collect())
    );
    assert_eq!(
        ours.captures_iter(text).map(spans).collect::<Vec<_>>(),
        reference
            .captures_iter(text)
            .map(|c| c
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>())
            .collect::<Vec<_>>()
    );
    let mut locs = ours.capture_locations();
    for at in text
        .char_indices()
        .map(|(i, _)| i)
        .chain([text.len(), text.len() + 1])
    {
        let expected = reference.captures_at(text, at);
        let expected_spans: Option<Vec<_>> = expected
            .as_ref()
            .map(|c| c.iter().map(|m| m.map(|m| (m.start(), m.end()))).collect());
        assert_eq!(
            ours.captures_at(text, at).map(spans),
            expected_spans,
            "{}/{text:?}/at={at}",
            ours.as_str()
        );
        assert_eq!(
            ours.find_at(text, at).map(|m| m.range()),
            reference.find_at(text, at).map(|m| m.range())
        );
        assert_eq!(ours.is_match_at(text, at), reference.is_match_at(text, at));
        let found = ours.captures_read_at(&mut locs, text, at);
        assert_eq!(
            found.map(|m| m.range()),
            expected.as_ref().map(|c| c.get(0).unwrap().range())
        );
        // Contents after a failed search are deliberately unspecified.
        if let Some(expected) = expected_spans {
            assert_eq!(
                (0..ours.captures_len())
                    .map(|i| locs.get(i))
                    .collect::<Vec<_>>(),
                expected
            );
        }
    }
    assert_eq!(
        ours.captures_read(&mut locs, text).map(|m| m.range()),
        reference.find(text).map(|m| m.range())
    );
    assert_eq!(ours.replace(text, "<$1>"), reference.replace(text, "<$1>"));
    assert_eq!(
        ours.replace_all(text, "<$1>"),
        reference.replace_all(text, "<$1>")
    );
    assert_eq!(ours.replacen(text, 0, "<$1>"), text);
    for limit in [1, 2, 4, usize::MAX] {
        assert_eq!(
            ours.replacen(text, limit, "<$1>"),
            reference.replacen(text, limit, "<$1>")
        );
    }
    assert_eq!(
        ours.split(text).collect::<Vec<_>>(),
        reference.split(text).collect::<Vec<_>>()
    );
    for limit in [0, 1, 2, 4] {
        assert_eq!(
            ours.splitn(text, limit).collect::<Vec<_>>(),
            reference.splitn(text, limit).collect::<Vec<_>>()
        );
    }
}

#[track_caller]
fn hard(ours: &impl Regex<str>, text: &str, expected: &[Option<Span>]) {
    assert_eq!(
        spans(ours.captures(text).unwrap()),
        expected,
        "{}/{text:?}",
        ours.as_str()
    );
    parity(ours, text);
}

#[test]
fn inclusive_candidate_floor_and_ceiling_have_explicit_byte_spans() {
    hard(&ZeroOne, "!X", &[Some((0, 2)), Some((1, 1))]);
    assert!(OneOne.find("!X").is_none());
    hard(&OneOne, "!\u{1f603}X", &[Some((0, 6)), Some((1, 5))]);
    hard(
        &OneFour,
        "!a\u{e9}\u{20ac}\u{1f603}X",
        &[Some((0, 12)), Some((1, 11))],
    );
    assert!(OneFour.find("!aaaaaX").is_none());
    assert!(
        OneFour
            .find("!\u{1f603}\u{1f603}\u{1f603}\u{1f603}\u{1f603}X")
            .is_none()
    );
    hard(&ZeroFour, "!/!X", &[Some((2, 4)), Some((3, 3))]);
    let at_ceiling = format!("!{}X", "\u{1f603}".repeat(50));
    hard(&OneFifty, &at_ceiling, &[Some((0, 202)), Some((1, 201))]);
    assert!(
        OneFifty
            .find(&format!("!{}X", "\u{1f603}".repeat(51)))
            .is_none()
    );
}

#[test]
fn every_bound_and_utf8_width_matches_the_reference_across_all_operations() {
    macro_rules! check {
        ($text:expr) => {
            parity(&ZeroOne, $text);
            parity(&OneOne, $text);
            parity(&ZeroFour, $text);
            parity(&OneFour, $text);
            parity(&ZeroFifty, $text);
            parity(&OneFifty, $text);
            parity(&Ranges, $text);
            parity(&RangesFifty, $text);
            parity(&Ascii, $text);
            parity(&OptionalAscii, $text);
            parity(&Lazy, $text);
            parity(&SuffixRange, $text);
            parity(&SuffixSet, $text);
            parity(&AsciiUnbounded, $text);
        };
    }
    for unit in ["a", "\u{e9}", "\u{20ac}", "\u{1f603}"] {
        for count in [0, 1, 2, 3, 4, 5, 49, 50, 51] {
            for text in [
                format!("!{}X", unit.repeat(count)),
                format!("!{}Z/!{unit}X", unit.repeat(count)),
                format!("!{}XQ!{unit}X", unit.repeat(count)),
            ] {
                check!(&text);
            }
        }
    }
    for text in [
        "",
        "X",
        "!",
        "!/X",
        "!!X",
        "!abcXabcX",
        "!aXaX",
        "!aXX",
        "no match",
    ] {
        check!(text);
    }
}

#[test]
fn failed_candidates_backtrack_without_leaking_capture_state() {
    hard(
        &Rollback,
        "!abXcX",
        &[Some((0, 6)), Some((1, 5)), Some((5, 6))],
    );
    hard(&Lazy, "!aXbX", &[Some((0, 3)), Some((1, 2))]);
    hard(&Overlap, "aaaXXX", &[Some((0, 6)), Some((0, 4))]);
    for text in ["!aXbXY", "!aXXY", "!abcdeXY/!aXY", "!aXbXcXdXY", "!aXY!bXY"] {
        parity(&Nested, text);
        parity(&Rollback, text);
        parity(&Overlap, text);
    }
    hard(&OneFour, "!aaaaaX/!bX", &[Some((8, 11)), Some((9, 10))]);
}

#[test]
fn assertions_see_the_full_haystack_not_the_candidate_window() {
    for text in [
        "",
        "!",
        "!abcd",
        "!abcde",
        "!aX",
        "! X",
        "!aXQ",
        "!aXR/!bXQ",
        "\u{e9}! X",
    ] {
        parity(&Ending, text);
        parity(&Boundary, text);
        parity(&Nullable, text);
    }
    assert_eq!(
        spans(Look.captures("!aXR/!bXQ").unwrap()),
        vec![Some((5, 8)), Some((6, 7))]
    );
    let text = format!("!{}XQ", "\u{1f603}".repeat(4));
    assert_eq!(
        spans(Look.captures(&text).unwrap()),
        vec![Some((0, 18)), Some((1, 17))]
    );
    assert!(
        Look.find(&format!("!{}XR", "\u{1f603}".repeat(4)))
            .is_none()
    );
    for at in [0, 1, 5, 6, 7, 8, 9, 10] {
        let expected = if at <= 5 { Some(5..8) } else { None };
        assert_eq!(Look.find_at("!aXR/!bXQ", at).map(|m| m.range()), expected);
    }
}

#[test]
fn completed_capture_participation_survives_later_bounded_iterations() {
    let mut locs = PriorCapture.capture_locations();
    for (text, expected) in [
        ("abX", Some(vec![Some((0, 3)), Some((0, 1))])),
        ("bbY", Some(vec![Some((0, 3)), None])),
        ("abY", None),
        ("baX", Some(vec![Some((0, 3)), Some((1, 2))])),
        ("bbbbX", None),
        ("a", None),
        ("bbY", Some(vec![Some((0, 3)), None])),
    ] {
        assert_eq!(PriorCapture.captures(text).map(spans), expected, "{text}");
        let found = PriorCapture.captures_read(&mut locs, text);
        assert_eq!(found.is_some(), expected.is_some());
        if let Some(expected) = expected {
            assert_eq!((0..2).map(|i| locs.get(i)).collect::<Vec<_>>(), expected);
        }
    }
}

#[test]
fn search_start_anchor_preserves_requested_offset_and_reused_locations() {
    let text = "\u{e9}/aX/bX";
    let mut locs = SearchStart.capture_locations();
    for (at, expected) in [
        (0, None),
        (2, None),
        (3, Some(vec![Some((3, 5)), Some((3, 4))])),
        (4, Some(vec![Some((4, 5)), Some((4, 4))])),
        (5, None),
        (6, Some(vec![Some((6, 8)), Some((6, 7))])),
        (7, Some(vec![Some((7, 8)), Some((7, 7))])),
        (8, None),
        (9, None),
        (3, Some(vec![Some((3, 5)), Some((3, 4))])),
    ] {
        assert_eq!(SearchStart.captures_at(text, at).map(spans), expected);
        assert_eq!(
            SearchStart
                .captures_read_at(&mut locs, text, at)
                .map(|m| (m.start(), m.end())),
            expected.as_ref().map(|c| c[0].unwrap())
        );
        if let Some(expected) = expected {
            assert_eq!((0..2).map(|i| locs.get(i)).collect::<Vec<_>>(), expected);
        }
    }
}

#[test]
fn atomic_optional_and_unbounded_ascii_controls_preserve_zero_and_required_units() {
    for (text, expected) in [
        ("!X", Some(vec![Some((0, 2)), Some((1, 1))])),
        ("!abcdX", Some(vec![Some((0, 6)), Some((1, 5))])),
        ("!abcdeX", None),
        ("!/X", None),
        ("", None),
    ] {
        assert_eq!(OptionalAtomic.captures(text).map(spans), expected);
        assert_eq!(OptionalAtomic.count(text), usize::from(expected.is_some()));
        for at in 1..=text.len() + 1 {
            assert!(OptionalAtomic.find_at(text, at).is_none());
        }
    }
    hard(&AsciiUnbounded, "~~abcX", &[Some((2, 6)), Some((2, 5))]);
    for text in ["", "X", "~~~X", "aX", "abcXabcX", "\u{e9}abcX", "abc/X"] {
        parity(&AsciiUnbounded, text);
    }
}

fn byte_parity(ours: &impl Regex<[u8]>, text: &[u8]) {
    let reference = regex::bytes::Regex::new(&format!("(?-u:{})", ours.as_str())).unwrap();
    assert_eq!(ours.count(text), reference.find_iter(text).count());
    assert_eq!(
        ours.find_iter(text).map(|m| m.range()).collect::<Vec<_>>(),
        reference
            .find_iter(text)
            .map(|m| m.range())
            .collect::<Vec<_>>()
    );
    assert_eq!(ours.is_match(text), reference.is_match(text));
    let mut locs = ours.capture_locations();
    for at in 0..=text.len() + 1 {
        let expected = reference.captures_at(text, at);
        let actual = ours.captures_at(text, at);
        assert_eq!(
            actual.map(|c| c
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()),
            expected.as_ref().map(|c| c
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>())
        );
        assert_eq!(
            ours.find_at(text, at).map(|m| m.range()),
            reference.find_at(text, at).map(|m| m.range())
        );
        assert_eq!(ours.is_match_at(text, at), reference.is_match_at(text, at));
        assert_eq!(
            ours.captures_read_at(&mut locs, text, at)
                .map(|m| m.range()),
            expected.as_ref().map(|c| c.get(0).unwrap().range())
        );
        if let Some(c) = expected {
            assert_eq!(
                (0..ours.captures_len())
                    .map(|i| locs.get(i))
                    .collect::<Vec<_>>(),
                c.iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            );
        }
    }
    assert_eq!(
        ours.replace_all(text, b"<$1>".as_slice()),
        reference.replace_all(text, b"<$1>".as_slice())
    );
    assert_eq!(
        ours.replace(text, b"<$1>".as_slice()),
        reference.replace(text, b"<$1>".as_slice())
    );
    assert_eq!(ours.replacen(text, 0, b"R".as_slice()).as_ref(), text);
    assert_eq!(
        ours.replacen(text, 2, b"R".as_slice()),
        reference.replacen(text, 2, b"R".as_slice())
    );
    assert_eq!(
        ours.split(text).collect::<Vec<_>>(),
        reference.split(text).collect::<Vec<_>>()
    );
    assert_eq!(
        ours.splitn(text, 2).collect::<Vec<_>>(),
        reference.splitn(text, 2).collect::<Vec<_>>()
    );
}

#[test]
fn byte_mode_preserves_invalid_utf8_and_all_byte_offsets() {
    let text = b"!\xffX/!\x80\xfe\xff\x00X/!aaaaaX/!\xfeX";
    assert_eq!(ByteOne.find(text).unwrap().range(), 0..3);
    assert_eq!(
        ByteFour.captures(text).unwrap().get(1).unwrap().range(),
        1..2
    );
    for text in [b"".as_slice(), b"!X", b"!/X", text] {
        byte_parity(&ByteOne, text);
        byte_parity(&ByteFour, text);
        byte_parity(&ByteFifty, text);
    }
    for count in [49, 50, 51] {
        let mut text = vec![b'!'];
        text.extend(std::iter::repeat_n(0xff, count));
        text.push(b'X');
        byte_parity(&ByteFifty, &text);
        assert_eq!(ByteFifty.is_match(&text), count <= 50);
    }
}

#[test]
fn forced_cps_routes_are_not_replaced_by_dfa_or_banded_dispatch() {
    for pattern in [
        ZeroOne.as_str(),
        OneOne.as_str(),
        ZeroFour.as_str(),
        OneFour.as_str(),
        ZeroFifty.as_str(),
        OneFifty.as_str(),
        Ranges.as_str(),
        RangesFifty.as_str(),
        Ascii.as_str(),
        OptionalAscii.as_str(),
        Lazy.as_str(),
        Nested.as_str(),
        Rollback.as_str(),
        Overlap.as_str(),
        Ending.as_str(),
        Boundary.as_str(),
    ] {
        let (tokens, facts) = RegexBuilder::new("CandidateWindowProbe", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Cps)
            .build_reporting()
            .unwrap();
        assert_eq!(facts.backends.chosen, PlanBackend::Cps, "{pattern}");
        assert!(!facts.operations.find().dispatch.banded, "{pattern}");
        assert!(!tokens.is_empty());
    }
    // Pin both emitters, complementing rather than replacing native API checks.
    for (pattern, route) in [
        (OneFour.as_str(), "vloop"),
        (OneFifty.as_str(), "vloop"),
        (ZeroFour.as_str(), "vloop"),
        (Ranges.as_str(), "sloop"),
        (RangesFifty.as_str(), "sloop"),
        (Lazy.as_str(), "sloop"),
    ] {
        let (tokens, _) = RegexBuilder::new("CandidateEmitterProbe", pattern)
            .dialect(Dialect::Rust)
            .force_backend(PlanBackend::Cps)
            .build_reporting()
            .unwrap();
        assert!(
            tokens.to_string().contains(route),
            "{pattern}: expected {route}"
        );
    }
}

#[test]
fn concurrent_native_searches_keep_capture_buffers_independent() {
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                for _ in 0..8 {
                    parity(&OneFour, "!\u{e9}\u{20ac}\u{1f603}X/!abcdeX/!aX");
                    parity(&Rollback, "!abXcX/!X");
                }
            });
        }
    });
}

matcher!(AdmitZero, r"([a-z]{0,4})X");
matcher!(AdmitOne, r"([a-z]{1,4})X");
matcher!(AdmitSingle, r"([a-z]{0,1})X");
matcher!(AdmitFifty, r"([a-z]{0,50})XYZ");
matcher!(AdmitRequiredFifty, r"([a-z]{1,50})XYZ");
matcher!(AdmitLazy, r"([a-z]{0,4}?)X");
matcher!(AdmitLong, r"(?<prefix>[a-z]{0,4})XYX");
matcher!(AdmitLiteral, r"(a{0,4})XYZ");
matcher!(AdmitReducedZero, r"([a-z]{0,0})X");
matcher!(AdmitOverlapControl, r"([a-zX]{0,4})X");
matcher!(AdmitUnicodeControl, r"([a\u{e9}]{0,4})X");
matcher!(AdmitFoldedControl, r"(?i:([a-z]{0,4})X)");
matcher!(AdmitBoundaryControl, r"([a-z]{0,4})X\b");
matcher!(AdmitAnchoredControl, r"^([a-z]{0,4})X");
regex!(
    AdmitAtomic,
    r"([a-z]{0,4}+)X",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    AdmitLookControl,
    r"([a-z]{0,4})X(?=Q)",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    AdmitGControl,
    r"\G([a-z]{0,4})X",
    dialect = Pcre,
    force_backend = Cps
);
regex!(
    AdmitBytes,
    r"([a-z]{0,4})XYZ",
    bytes,
    dialect = Rust,
    force_backend = Cps
);

#[test]
fn bounded_start_admission_keeps_earliest_prefix_and_incoming_floor() {
    hard(&AdmitZero, "aaaaaX", &[Some((1, 6)), Some((1, 5))]);
    hard(&AdmitOne, "X/aaaaaX", &[Some((3, 8)), Some((3, 7))]);
    hard(&AdmitZero, "X", &[Some((0, 1)), Some((0, 0))]);
    hard(&AdmitLazy, "aaaaaX", &[Some((1, 6)), Some((1, 5))]);
    hard(&AdmitLong, "XYXYX", &[Some((0, 3)), Some((0, 0))]);
    hard(&AdmitLong, "aaaaaXYX", &[Some((1, 8)), Some((1, 5))]);
    hard(&AdmitLiteral, "baaaaXYZ", &[Some((1, 8)), Some((1, 5))]);
    let text = "aaaaX/aaX";
    for (at, expected) in [
        (0, Some(vec![Some((0, 5)), Some((0, 4))])),
        (1, Some(vec![Some((1, 5)), Some((1, 4))])),
        (3, Some(vec![Some((3, 5)), Some((3, 4))])),
        (4, Some(vec![Some((4, 5)), Some((4, 4))])),
        (5, Some(vec![Some((6, 9)), Some((6, 8))])),
        (7, Some(vec![Some((7, 9)), Some((7, 8))])),
        (8, Some(vec![Some((8, 9)), Some((8, 8))])),
        (9, None),
        (usize::MAX, None),
    ] {
        assert_eq!(AdmitZero.captures_at(text, at).map(spans), expected);
    }
    assert!(AdmitOne.find("X/XYZ").is_none());
    assert_eq!(AdmitLong.find_at("XYXYX", 1).unwrap().range(), 2..5);
}

#[test]
fn bounded_start_admission_public_operations_match_real_regex_at_every_offset() {
    for count in [0, 1, 2, 3, 4, 5, 49, 50, 51] {
        for text in [
            format!("{}XYZ", "a".repeat(count)),
            format!("\u{e9}{}XYX/abcXYZ", "a".repeat(count)),
            format!("\u{1f603}{}X/XYZ/aaXYZ", "a".repeat(count)),
            format!("{}Q/aaaaaX/XYXYX", "a".repeat(count)),
        ] {
            parity(&AdmitZero, &text);
            parity(&AdmitOne, &text);
            parity(&AdmitSingle, &text);
            parity(&AdmitFifty, &text);
            parity(&AdmitRequiredFifty, &text);
            parity(&AdmitLazy, &text);
            parity(&AdmitLong, &text);
            parity(&AdmitLiteral, &text);
            parity(&AdmitReducedZero, &text);
        }
    }
    for text in [
        "",
        "X",
        "XYZ",
        "XYXYX",
        "abc",
        "XXX",
        "aXaX",
        "aaaXYZaaaXYZ",
    ] {
        parity(&AdmitZero, text);
        parity(&AdmitOne, text);
        parity(&AdmitLong, text);
    }
    let missing = "~".repeat(4096);
    parity(&AdmitZero, &missing);
    parity(&AdmitOne, &missing);
}

#[test]
fn bounded_start_admission_atomic_and_context_controls_have_hard_capture_spans() {
    let mut locs = AdmitAtomic.capture_locations();
    for (text, expected) in [
        ("aaaaaX", Some(vec![Some((1, 6)), Some((1, 5))])),
        ("X", Some(vec![Some((0, 1)), Some((0, 0))])),
        ("\u{e9}aaaX", Some(vec![Some((2, 6)), Some((2, 5))])),
        ("aaaaZ", None),
        ("aaaX", Some(vec![Some((0, 4)), Some((0, 3))])),
    ] {
        assert_eq!(AdmitAtomic.captures(text).map(spans), expected);
        assert_eq!(AdmitAtomic.count(text), usize::from(expected.is_some()));
        let found = AdmitAtomic.captures_read(&mut locs, text);
        assert_eq!(found.is_some(), expected.is_some());
        if let Some(expected) = expected {
            assert_eq!((0..2).map(|i| locs.get(i)).collect::<Vec<_>>(), expected);
        }
    }
    assert_eq!(AdmitAtomic.replace_all("aaaaaX/aX", "<$1>"), "a<aaaa>/<a>");
    assert_eq!(
        AdmitLookControl.captures("aaaaXR/aaXQ").map(spans),
        Some(vec![Some((7, 10)), Some((7, 9))])
    );
    let text = "\u{e9}/aaaaaX/aaX";
    assert!(AdmitGControl.find_at(text, 3).is_none());
    assert_eq!(
        AdmitGControl.captures_at(text, 4).map(spans),
        Some(vec![Some((4, 9)), Some((4, 8))])
    );
    assert_eq!(
        AdmitGControl.captures_at(text, 8).map(spans),
        Some(vec![Some((8, 9)), Some((8, 8))])
    );
}

#[test]
fn bounded_start_admission_byte_mode_never_recovers_across_invalid_utf8() {
    for text in [
        b"".as_slice(),
        b"\xffaaaaaXYZ/\x80aaXYZ",
        b"aaaaa\xffXYZ",
        b"\xc3\xa9aaaXYZ/XYZ",
        b"aaaaXYZaaaaXYZ",
        b"XYXYZ",
    ] {
        byte_parity(&AdmitBytes, text);
    }
    assert_eq!(AdmitBytes.find(b"aaaaa\xffXYZ").unwrap().range(), 6..9);
    assert!(AdmitBytes.find_at(b"XYZ", usize::MAX).is_none());
}

#[test]
fn bounded_start_admission_decline_controls_preserve_full_verification() {
    for text in [
        "",
        "X",
        "XX",
        "aaaaaX",
        "aaaaXQ",
        "aaaaXa",
        "AAAAx",
        "\u{e9}aaX",
        "aa\u{e9}X",
        "aXaXaX",
        "\u{1f603}X",
    ] {
        parity(&AdmitOverlapControl, text);
        parity(&AdmitUnicodeControl, text);
        parity(&AdmitFoldedControl, text);
        parity(&AdmitBoundaryControl, text);
        parity(&AdmitAnchoredControl, text);
    }
}
