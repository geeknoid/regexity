#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str = r"[.$¢€£]([^0-9])";

regex!(MixedOpeners, r"[.$¢€£]([^0-9])");

#[test]
fn mixed_opener_counts_match_reference() {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let dense_misses = "$1.2¢3€4£5".repeat(16 * 1024);
    for haystack in [
        "",
        "$",
        ".",
        "¢",
        "€",
        "£",
        "$1 .2 ¢3 €4 £5",
        "$a.b¢c€d£e",
        "$界.é¢Ж€中£_",
        "$$",
        ".$x",
        "$a$b.c¢d€e£f",
        "ordinary Unicode prose 世界 café Шерлок",
        dense_misses.as_str(),
    ] {
        assert_eq!(
            MixedOpeners.count(haystack),
            reference.find_iter(haystack).count(),
            "{haystack:?}"
        );
    }
}

#[test]
fn mixed_opener_find_preserves_capture_span() {
    let captures = MixedOpeners
        .captures("before €界 after")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "€界"
    );
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "界"
    );
}
