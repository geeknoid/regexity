#![allow(missing_docs, reason = "integration test")]

use regexity::{Regex, regex};

regex!(LiteralClass, r"[a-z]*[Q]\z");
regex!(RangeClass, r"[a-z]*[Q-Z]\z");
regex!(FoldedClass, r"[a-z]*(?i:[q])\z");
regex!(NegatedByteClass, r"[a-z]*[^a-z]\z", bytes);
regex!(EndZClass, r"[a-z]*[Q]\Z", dialect = Pcre);
regex!(EndZAnyClass, r"[a-z]*[Q]\Z", dialect = Java);

#[test]
fn exact_end_class_probes_preserve_hits_and_misses() {
    for haystack in ["", "a", "aaaa", "aaaaQ", "Q", "aaaaR", "aaaaq"] {
        assert_eq!(
            LiteralClass.is_match(haystack),
            haystack.ends_with('Q')
                && haystack[..haystack.len() - 1]
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase()),
            "{haystack:?}"
        );
        assert_eq!(
            RangeClass.is_match(haystack),
            haystack
                .as_bytes()
                .last()
                .is_some_and(|byte| (b'Q'..=b'Z').contains(byte))
                && haystack[..haystack.len().saturating_sub(1)]
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase()),
            "{haystack:?}"
        );
        assert_eq!(
            FoldedClass.is_match(haystack),
            haystack
                .as_bytes()
                .last()
                .is_some_and(|byte| matches!(byte, b'q' | b'Q'))
                && haystack[..haystack.len().saturating_sub(1)]
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase()),
            "{haystack:?}"
        );
    }

    for haystack in [&b""[..], b"aaaa", b"aaaa!", b"aaaaQ", b"\xff"] {
        assert_eq!(
            NegatedByteClass.is_match(haystack),
            haystack
                .split_last()
                .is_some_and(|(last, prefix)| !last.is_ascii_lowercase()
                    && prefix.iter().all(u8::is_ascii_lowercase)),
            "{haystack:?}"
        );
    }
}

#[test]
fn endz_probes_honor_final_terminator_dialects() {
    for haystack in ["aaaa", "aaaaQ", "aaaa\n", "aaaaQ\n", "Q\n", "aaaaQ\n\n"] {
        assert_eq!(
            EndZClass.is_match(haystack),
            matches!(haystack, "aaaaQ" | "aaaaQ\n" | "Q\n"),
            "{haystack:?}"
        );
    }
    for haystack in [
        "aaaa",
        "aaaaQ",
        "aaaaQ\n",
        "aaaaQ\r\n",
        "aaaaQ\u{2028}",
        "aaaaQ\u{2029}",
        "aaaa\u{2028}",
        "aaaaQ\n\n",
    ] {
        assert_eq!(
            EndZAnyClass.is_match(haystack),
            matches!(
                haystack,
                "aaaaQ" | "aaaaQ\n" | "aaaaQ\r\n" | "aaaaQ\u{2028}" | "aaaaQ\u{2029}"
            ),
            "{haystack:?}"
        );
    }
}
