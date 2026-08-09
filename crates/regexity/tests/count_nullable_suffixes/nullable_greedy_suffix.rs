#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(Erased, r".*Z|a*?");
regex!(Tagged, r"(.*Z|a*?)");
regex!(DotAll, r"(?s:.*)Z|a*?");
regex!(Excluded, r"[^X]*Z|b*?");
regex!(Empty, r".*Z|");
regex!(BytesControl, r".*Z|a*?", bytes);

#[test]
fn nullable_suffix_count_preserves_line_unicode_and_empty_suppression() {
    for (pattern, count) in [
        (
            r".*Z|a*?",
            (|text: &str| Erased.count(text)) as fn(&str) -> usize,
        ),
        (r"(.*Z|a*?)", |text: &str| Tagged.count(text)),
        (r"(?s:.*)Z|a*?", |text: &str| DotAll.count(text)),
        (r"[^X]*Z|b*?", |text: &str| Excluded.count(text)),
        (r".*Z|", |text: &str| Empty.count(text)),
    ] {
        let reference = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        for text in [
            "",
            "a",
            "Z",
            "ZZ",
            "aaaZ",
            "Zaaa",
            "aaa",
            "\n",
            "\n\n",
            "Z\nZ",
            "aZ\nbZ",
            "Za\nbZc\n",
            "Z\n",
            "\nZ",
            "aXZXZ",
            "\u{e9}\u{1f603}",
            "\u{e9}Z\u{1f603}",
            "\u{e9}Z\n\u{1f603}Z",
            "a\r\nZ\r\nb",
        ] {
            assert_eq!(
                count(text),
                reference.find_iter(text).count(),
                "{pattern} on {text:?}"
            );
        }
        let mut text = "a".repeat(1024);
        assert_eq!(count(&text), reference.find_iter(&text).count());
        text.push('Z');
        assert_eq!(count(&text), reference.find_iter(&text).count());
    }
}

#[test]
fn nullable_suffix_byte_counter_retains_its_existing_semantics() {
    let reference = regex::bytes::RegexBuilder::new(r".*Z|a*?")
        .unicode(false)
        .build()
        .expect("test fixture must compile or produce the expected match");
    for bytes in [
        b"".as_slice(),
        b"a",
        b"Z",
        b"ZZ",
        b"aZ\nbZ",
        b"aaa",
        b"aXZXZ",
        b"\xffZ\x80",
        b"Z\n\xff",
    ] {
        assert_eq!(
            BytesControl.count(bytes),
            reference.find_iter(bytes).count(),
            "{bytes:?}"
        );
    }
}
