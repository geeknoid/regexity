//! Byte literals denote raw UTF-8 encodings, while hex escapes denote single bytes.

use std::thread;

use regexity::{Regex, regex};

regex!(Accents, "(\u{e9}q|\u{f6}|q\u{e9}|\u{1f680}!)", bytes);
regex!(
    AccentsSpan,
    "(\u{e9}q|\u{f6}|q\u{e9}|\u{1f680}!)",
    bytes,
    force_operation = CountSpan
);
regex!(Greek, "(\u{3bb}x|\u{3a9}|\u{1f680}x|x\u{3bb})", bytes);
regex!(Raw, r"(\x80\xff|\xff|\x80q|q\x80)", bytes);
regex!(
    RawSpan,
    r"(\x80\xff|\xff|\x80q|q\x80)",
    bytes,
    force_operation = CountSpan
);
regex!(ShortFirst, "(\u{e9}|\u{e9}q|\u{e9}|q\u{e9})", bytes);
regex!(LongFirst, "(\u{e9}q|\u{e9}|\u{e9}q|q\u{e9})", bytes);
regex!(Ascii, r"(ab|abc|ab|cd)", bytes);
regex!(LazyEncodedPrefix, r"Ж*?\x96", bytes);
regex!(Text, "(\u{e9}q|\u{f6}|q\u{e9}|\u{1f680}!)");
regex!(FoldedText, "(?i)(\u{e9}q|\u{f6}|q\u{e9}|\u{3c3}!)");

type CaptureSpans = Vec<Vec<Option<(usize, usize)>>>;

#[test]
fn lazy_encoded_prefixes_do_not_skip_earlier_raw_byte_starts() {
    for bytes in [
        &b""[..],
        &b"\xd0\x96\x96"[..],
        &b"\xd0\x96\x96\xd0\x96\x96"[..],
    ] {
        check_bytes(LazyEncodedPrefix, bytes);
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
#[track_caller]
fn check_bytes<R: Regex<[u8]>>(matcher: R, bytes: &[u8]) {
    let oracle = regex::bytes::RegexBuilder::new(matcher.as_str())
        .unicode(false)
        .build()
        .expect("documented byte syntax");
    let expected: Vec<_> = oracle.find_iter(bytes).map(|m| m.range()).collect();
    assert_eq!(matcher.count(bytes), expected.len(), "{bytes:?}");
    assert_eq!(matcher.count(bytes), expected.len(), "reused Count");
    assert_eq!(
        matcher
            .find_iter(bytes)
            .map(|m| m.range())
            .collect::<Vec<_>>(),
        expected,
        "{bytes:?}"
    );
    let expected_captures: CaptureSpans = oracle
        .captures_iter(bytes)
        .map(|caps| {
            (0..oracle.captures_len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    let actual: CaptureSpans = matcher
        .captures_iter(bytes)
        .map(|caps| {
            (0..matcher.captures_len())
                .map(|i| caps.get(i).map(|m| (m.start(), m.end())))
                .collect()
        })
        .collect();
    assert_eq!(actual, expected_captures, "{bytes:?}");
    for from in (0..=bytes.len() + 1).chain([usize::MAX]) {
        let expected = if from <= bytes.len() {
            oracle.find_at(bytes, from).map(|m| m.range())
        } else {
            None
        };
        assert_eq!(matcher.find_at(bytes, from).map(|m| m.range()), expected);
        assert_eq!(
            matcher
                .captures_at(bytes, from)
                .map(|c| c.get(0).expect("whole match").range()),
            expected
        );
        assert_eq!(matcher.is_match_at(bytes, from), expected.is_some());
    }
}

#[test]
fn accented_and_emoji_literals_count_original_encoded_bytes() {
    for bytes in [
        &b""[..],
        "\u{f6}\u{e9}qq\u{e9}\u{1f680}!".as_bytes(),
        b"\xff\xc3\xa9q\x80\xc3\xb6q\xc3\xa9\xf0\x9f\x9a\x80!",
        b"\xc3\x83\xc2\xa9q",
        b"\xc3\xa9",
    ] {
        check_bytes(Accents, bytes);
        check_bytes(AccentsSpan, bytes);
    }
    assert_eq!(
        Accents.count("\u{f6}\u{e9}qq\u{e9}\u{1f680}!".as_bytes()),
        4
    );
}

#[test]
fn greek_and_four_byte_literals_preserve_invalid_surroundings() {
    for bytes in [
        "\u{3bb}x\u{3a9}\u{1f680}xx\u{3bb}".as_bytes(),
        &b"\x80\xce\xbbx\xff\xce\xa9\xf0\x9f\x9a\x80x\x80"[..],
        b"\xce\xbb\xce\xf0\x9f\x9a",
    ] {
        check_bytes(Greek, bytes);
    }
}

#[test]
fn raw_high_byte_escapes_and_overlap_are_not_utf8_reencoded() {
    for bytes in [
        &b""[..],
        b"\x80\xff\xff\x80qq\x80",
        b"\xc2\x80\xc3\xbf\x80\xff",
        b"\xff\x80\xff\x80\xff",
    ] {
        check_bytes(Raw, bytes);
        check_bytes(RawSpan, bytes);
    }
}

#[test]
fn duplicate_and_prefix_alternatives_keep_leftmost_first_priority() {
    for bytes in [
        "\u{e9}q\u{e9}q\u{e9}".as_bytes(),
        &b"\xff\xc3\xa9q\xc3\xa9q\x80"[..],
    ] {
        check_bytes(ShortFirst, bytes);
        check_bytes(LongFirst, bytes);
    }
    let bytes = "\u{e9}q\u{e9}q\u{e9}".as_bytes();
    assert_eq!(ShortFirst.count(bytes), 3);
    assert_eq!(LongFirst.count(bytes), 3);
    assert_eq!(ShortFirst.find(bytes).expect("short branch").end(), 2);
    assert_eq!(LongFirst.find(bytes).expect("long branch").end(), 3);
}

#[test]
fn byte_literals_exhaustively_cover_short_malformed_inputs() {
    let alphabet = [0x80, 0xff, 0xc3, 0xa9, b'q'];
    for length in 0..=4 {
        for mut ordinal in 0..alphabet.len().pow(length) {
            let mut bytes = Vec::new();
            for _ in 0..length {
                bytes.push(alphabet[ordinal % alphabet.len()]);
                ordinal /= alphabet.len();
            }
            check_bytes(Raw, &bytes);
            check_bytes(AccentsSpan, &bytes);
        }
    }
}

#[test]
fn ascii_literal_priority_is_unchanged() {
    for bytes in [&b""[..], b"abcdabcd", b"\xffabcd\x80ab", b"abc"] {
        check_bytes(Ascii, bytes);
    }
    assert_eq!(Ascii.count(b"abcdabcd".as_slice()), 4);
}

#[test]
fn text_literals_and_unicode_simple_folding_keep_text_semantics() {
    for text in [
        "",
        "\u{f6}\u{e9}qq\u{e9}\u{1f680}!",
        "\u{d6}\u{c9}Qq\u{c9}\u{3a3}!\u{3c2}!",
        "\u{e9}\u{301}\u{1f680}",
    ] {
        for (pattern, count, spans) in [
            (
                Text.as_str(),
                Text.count(text),
                Text.find_iter(text).map(|m| m.range()).collect::<Vec<_>>(),
            ),
            (
                FoldedText.as_str(),
                FoldedText.count(text),
                FoldedText
                    .find_iter(text)
                    .map(|m| m.range())
                    .collect::<Vec<_>>(),
            ),
        ] {
            let oracle = regex::Regex::new(pattern).expect("text pattern");
            let expected: Vec<_> = oracle.find_iter(text).map(|m| m.range()).collect();
            assert_eq!(count, expected.len(), "{pattern}: {text:?}");
            assert_eq!(spans, expected, "{pattern}: {text:?}");
        }
    }
}

#[test]
fn shared_byte_count_initializers_are_thread_safe() {
    thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..32 {
                    check_bytes(AccentsSpan, b"\xff\xc3\xa9qq\xc3\xa9\xf0\x9f\x9a\x80!");
                    check_bytes(Raw, b"\x80\xff\xffq\x80");
                }
            });
        }
    });
}
