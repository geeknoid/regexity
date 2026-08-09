#![allow(
    missing_docs,
    clippy::unwrap_used,
    reason = "generated-backend regressions"
)]

use regexity::{Regex, regex};
use std::iter;

regex!(Negative, r"([^/]{1,4})X", force_backend = Cps);
regex!(Stops, r"([^,/]{0,4})X", force_backend = Cps);
regex!(Positive, r"([a-z]{0,4})X", force_backend = Cps);
regex!(Ending, r"([^/]{1,4})\z", force_backend = Cps);
regex!(
    Boundary,
    r"([^/]{1,4})\b",
    dialect = Rust,
    force_backend = Cps
);
regex!(ByteNegative, r"([^/]{1,4})X", bytes, force_backend = Cps);
regex!(SingleAscii, r"([a-z]?)X", force_backend = Cps);
regex!(PositiveGreedy, r"([a-z]{0,4})a", force_backend = Cps);
regex!(SingleByte, r"([^/]?)X", bytes, force_backend = Cps);
regex!(ByteEnding, r"([^/]{1,4})\z", bytes, force_backend = Cps);
regex!(
    ReverseBounded,
    r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)"
);
regex!(
    ReverseBoundedBytes,
    r"; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    bytes
);
regex!(LinePrefix, r"(?m)^([a-z ]*)record");
regex!(
    HybridShort,
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)"
);
regex!(
    HybridShortBytes,
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    bytes
);
regex!(
    HybridShortCountCps,
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    HybridShortBytesCountCps,
    r"; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    bytes,
    force_operation = CountCps
);
regex!(
    PipePrefixCount,
    r"\| {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    FoldedPrefixCount,
    r"(?i)! {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    force_operation = CountCps
);
regex!(
    FoldedPrefixBytesCount,
    r"(?i)! {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit)",
    bytes,
    force_operation = CountCps
);

fn check(ours: &impl Regex<str>, text: &str) {
    let reference = regex::Regex::new(ours.as_str())
        .expect("test fixture must compile or produce the expected match");
    let expected = reference
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    let actual = ours
        .find_iter(text)
        .map(|m| (m.start(), m.end()))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected, "{}/{text:?}", ours.as_str());
    assert_eq!(ours.count(text), expected.len());
    for at in text
        .char_indices()
        .map(|(at, _)| at)
        .chain(iter::once(text.len()))
    {
        let expected = reference.captures_at(text, at).map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        let actual = ours.captures_at(text, at).map(|captures| {
            captures
                .iter()
                .map(|m| m.map(|m| (m.start(), m.end())))
                .collect::<Vec<_>>()
        });
        assert_eq!(actual, expected, "{}/{text:?}/{at}", ours.as_str());
    }
}

#[test]
fn finite_scanner_prefixes_preserve_unicode_and_continuation_context() {
    let long = format!("{}X", "a".repeat(37));
    let end_window = format!("{}~", "\u{1f603}".repeat(64));
    for text in [
        "",
        "X",
        "abcdX",
        "abcdeX",
        "abc/X",
        "abc,X",
        "\u{1f603}\u{1f603}\u{1f603}\u{1f603}X",
        "a\u{1f603}\u{1f603}\u{1f603}\u{1f603}X",
        "\u{e9}a\u{1f603}bX",
        "\u{20ac}\u{20ac}\u{20ac}\u{20ac}X",
        "abcdefgh abcdefgh",
        &long,
        &end_window,
        "\u{1f603}\u{1f603}\u{1f603}\u{1f603}~",
        "\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}~",
    ] {
        check(&Negative, text);
        check(&Stops, text);
        check(&Positive, text);
        check(&Ending, text);
        check(&Boundary, text);
        check(&SingleAscii, text);
        check(&PositiveGreedy, text);
    }
}

#[test]
fn reverse_bounded_confirmation_preserves_ascii_and_unicode_spans() {
    let sparse = format!("{}; HP DeskJet Build", "~".repeat(256));
    let hybrid_sparse = format!("{}; HP \u{e9}\u{1f603} Build", "\u{1f603}".repeat(70));
    let hybrid_decoy = format!(";{}; HP abc Build", "~".repeat(256));
    for text in [
        "; HP DeskJet Build",
        ";  HP Model) AppleWebKit",
        "; HP \u{1f603}\u{1f603}\u{1f603} Build",
        "; HP \u{e9}\u{e9}\u{e9}) AppleWebKit",
        "; HP \u{20ac}\u{20ac}\u{20ac} Build",
        "; HP DeskJet Build; HP \u{1f603}) AppleWebKit",
        &sparse,
    ] {
        check(&ReverseBounded, text);
    }
    for text in [
        "aaa record",
        "ignored\nabc record\nrecord",
        "\u{e9}abc record\nabc record",
        "\u{1f603}abc record\nrecord",
    ] {
        check(&LinePrefix, text);
    }
    for text in [
        "",
        "; HP abc Build",
        "; HP \u{e9}\u{1f603} Build",
        "; HP abcde Build",
        "; HP a/b Build",
        "; HP abc Build; HP \u{20ac}) AppleWebKit",
        &hybrid_sparse,
        &hybrid_decoy,
    ] {
        check(&HybridShort, text);
        check(&HybridShortCountCps, text);
    }
}

#[test]
fn forward_prefix_count_preserves_decoys_greediness_and_folded_unicode_matches() {
    for text in [
        "",
        "|",
        "|| HP model Build",
        "| HP a Build| HP b Build",
        "| HP a Build| HP b) AppleWebKit",
        "\u{1f603}| HP \u{e9}\u{1f603} Build",
        "| HP a/b Build| HP \u{20ac}) AppleWebKit",
        "||| unrelated Build|  HP model) AppleWebKit",
    ] {
        check(&PipePrefixCount, text);
    }
    let decoys = format!("{}! hp \u{e9}\u{1f603} build", "!".repeat(257));
    for text in [
        "",
        "!",
        "!! HP abc Build",
        "! hp ABC build! HP \u{20ac}) APPLEWEBKIT",
        "! HP abcde Build",
        "! HP a/b Build! hp b build",
        "\u{1f603}! hp \u{e9}\u{1f603} build",
        &decoys,
    ] {
        check(&FoldedPrefixCount, text);
    }
}

#[test]
fn finite_byte_scanners_preserve_invalid_utf8_and_absolute_offsets() {
    check_bytes(&ByteNegative, r"(?-u:([^/]{1,4})X)");
    check_bytes(&SingleByte, r"(?-u:([^/]?)X)");
    check_bytes(&ByteEnding, r"(?-u:([^/]{1,4})\z)");
    check_bytes(
        &ReverseBoundedBytes,
        r"(?-u:; {0,2}HP ([^/]{1,50})(?: Build|\) AppleWebKit))",
    );
    check_bytes(
        &HybridShortBytes,
        r"(?-u:; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit))",
    );
    check_bytes(
        &HybridShortBytesCountCps,
        r"(?-u:; {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit))",
    );
    check_bytes(
        &FoldedPrefixBytesCount,
        r"(?i-u:! {0,2}HP ([^/]{1,4})(?: Build|\) AppleWebKit))",
    );
}

fn check_bytes(ours: &impl Regex<[u8]>, pattern: &str) {
    let reference = regex::bytes::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for text in [
        b"abcdefX".as_slice(),
        &[0xff, 0xf0, 0x80, 0x80, 0x80, b'X', b'/', 0xfe, b'X'],
        b"; HP \xff\x80\xfe Build; HP \x80) AppleWebKit".as_slice(),
        b"!! hp \xff\x80\xfe build! HP \x80) APPLEWEBKIT".as_slice(),
        b"\xff\x80! hp \xfe build".as_slice(),
    ] {
        let expected = reference
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>();
        let actual = ours
            .find_iter(text)
            .map(|m| (m.start(), m.end()))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
        assert_eq!(ours.count(text), expected.len());
        for at in 0..=text.len() {
            let expected = reference.captures_at(text, at).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            let actual = ours.captures_at(text, at).map(|captures| {
                captures
                    .iter()
                    .map(|m| m.map(|m| (m.start(), m.end())))
                    .collect::<Vec<_>>()
            });
            assert_eq!(actual, expected, "{text:?}/{at}");
        }
    }
}
