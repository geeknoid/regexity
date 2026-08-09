#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    ChinchillaOptimizer,
    r"-chinchilla-([0-9.]+)-(adamw|muon)-",
    dialect = Rust
);
regex!(VersionNumber, r"v\d+", dialect = Rust);
regex!(
    LocalRedirect,
    r"(?:0\.0\.0\.0|\[::\]|127\.0\.0\.1):(\d+)->",
    dialect = Rust
);
regex!(AdrenoModel, r"adreno[-_](\d+)", dialect = Rust);

fn assert_parity(regex: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regex.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
    assert_eq!(
        regex.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{pattern:?} on {haystack:?}"
    );
}

#[test]
fn ascii_field_and_ordered_suffixes_match_reference() {
    const PATTERN: &str = r"-chinchilla-([0-9.]+)-(adamw|muon)-";
    for haystack in [
        "",
        "-chinchilla-1-adamw-",
        "-chinchilla-1.2.3-muon-",
        "-chinchilla-...-adamw-",
        "-chinchilla-1-AdamW-",
        "-chinchilla-١.٢-adamw-",
        "-chinchilla--adamw-",
        "-chinchilla-1-sgd-",
        "-chinchilla-1-adamw--chinchilla-2-muon-",
        &format!("{}-chinchilla-1-adamw-", "-chinchilla-x-".repeat(4096)),
    ] {
        assert_parity(&ChinchillaOptimizer, PATTERN, haystack);
    }
}

#[test]
fn terminal_unicode_digit_fields_match_reference() {
    const PATTERN: &str = r"v\d+";
    for haystack in [
        "",
        "v1",
        "v１２３",
        "v١٢٣",
        "vv1",
        "v",
        "v1v2",
        "av1 bv２ cv٣",
        &format!("{}v123", "x".repeat(64 * 1024)),
        &format!("{}v123", "vX".repeat(32 * 1024)),
    ] {
        assert_parity(&VersionNumber, PATTERN, haystack);
    }
}

#[test]
fn captures_remain_on_the_generic_matcher() {
    let captures = ChinchillaOptimizer
        .captures("-chinchilla-1.2.3-muon-")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "1.2.3"
    );
    assert_eq!(
        captures
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "muon"
    );
}

#[test]
fn finite_openers_and_separator_fields_match_reference() {
    const ADRENO: &str = r"adreno[-_](\d+)";

    const REDIRECT: &str = r"(?:0\.0\.0\.0|\[::\]|127\.0\.0\.1):(\d+)->";
    for haystack in [
        "0.0.0.0:80->",
        "[::]:１２３->",
        "127.0.0.1:443->",
        "0.0.0.0:->",
        "127.0.0.1:80=>",
        "x[::]:1->0.0.0.0:2->",
        &format!("{}127.0.0.1:443->", "127.0.0.2:443-> ".repeat(4096)),
    ] {
        assert_parity(&LocalRedirect, REDIRECT, haystack);
    }

    for haystack in [
        "adreno-123",
        "adreno_１２３",
        "adreno:123",
        "Adreno-123",
        "adreno-adreno_2",
        &format!("{}adreno-640", "adreno:x ".repeat(4096)),
    ] {
        assert_parity(&AdrenoModel, ADRENO, haystack);
    }
    assert_eq!(
        LocalRedirect
            .captures("[::]:１２３->")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "１２３"
    );
    assert_eq!(
        AdrenoModel
            .captures("adreno_１２３")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "１２３"
    );
}
