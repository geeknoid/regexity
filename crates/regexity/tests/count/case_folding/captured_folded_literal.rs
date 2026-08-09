#![allow(missing_docs, reason = "test code")]

use std::sync::OnceLock;

use regexity::{Regex, regex};

const PATTERN: &str = r"(?i)@(msn\.com|passport\.(com|net))";

regex!(
    CapturedDomains,
    r"(?i)@(msn\.com|passport\.(com|net))",
    dialect = Go
);

fn assert_parity(haystack: &str) {
    static REFERENCE: OnceLock<regex::Regex> = OnceLock::new();
    let reference = REFERENCE.get_or_init(|| {
        regex::Regex::new(PATTERN).expect("test fixture must compile or produce the expected match")
    });
    assert_eq!(
        CapturedDomains.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        CapturedDomains
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn domains_case_and_unicode_folds_match_reference() {
    for haystack in [
        "",
        "@msn.com",
        "@MSN.COM",
        "@passport.com",
        "@PassPort.Net",
        "@mſn.com",
        "@paſſport.com",
        "@passport.org",
        "msn.com",
        "@msnXcom",
        "@passportxnet",
        "@msn.co",
        "@@MSN.COM",
        "@msn.com@passport.net",
        "prefix @MSN.COM middle @passport.com suffix @PASSPORT.NET",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_candidates_and_near_misses_match_reference() {
    assert_parity(&"ordinary prose without domain candidates ".repeat(32 * 1024));
    assert_parity(&format!("{}@passport.net", "@near.miss ".repeat(32 * 1024)));
    assert_parity(&format!("{}@msn.com", "@passport.org".repeat(32 * 1024)));
    assert_parity(&format!(
        "{}@paſſport.net",
        "@mſn.invalid ".repeat(16 * 1024)
    ));
}

#[test]
fn captures_remain_on_generic_matcher() {
    let haystack = "prefix @PassPort.Net suffix";
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    let ours = CapturedDomains
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    let theirs = reference
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    for group in 0..CapturedDomains.captures_len() {
        assert_eq!(
            ours.get(group).map(|matched| matched.as_str()),
            theirs.get(group).map(|matched| matched.as_str()),
            "group {group}"
        );
    }
}
