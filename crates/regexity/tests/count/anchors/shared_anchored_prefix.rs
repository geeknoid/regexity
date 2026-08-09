#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(SharedPrefix, r"^\S+: +U |^$|^\S+:$", dialect = Python);

#[test]
fn shared_anchored_prefix_count_matches_python_semantics() {
    for (haystack, expected) in [
        ("", 1),
        ("\n", 1),
        ("name:", 1),
        ("name:\n", 1),
        ("name: U ", 1),
        ("name:    U trailing", 1),
        ("é:", 1),
        ("名字: U ", 1),
        ("name : U ", 0),
        ("name:U ", 0),
        ("name: U", 0),
        ("name: X ", 0),
        ("prefix\nname:", 0),
        ("name:\nextra", 0),
    ] {
        assert_eq!(SharedPrefix.count(haystack), expected, "{haystack:?}");
    }
}

#[test]
fn shared_anchored_prefix_count_handles_long_runs_and_find_apis() {
    let colon_only = format!("{}:", "a".repeat(256 * 1024));
    let u_form = format!("{}:   U trailing", "界".repeat(64 * 1024));
    assert_eq!(SharedPrefix.count(&colon_only), 1);
    assert_eq!(SharedPrefix.count(&u_form), 1);

    let haystack = "name: U trailing";
    assert_eq!(
        SharedPrefix.find(haystack).map(|matched| matched.as_str()),
        Some("name: U ")
    );
    assert_eq!(
        SharedPrefix
            .captures(haystack)
            .and_then(|captures| captures.get(0))
            .map(|matched| matched.as_str()),
        Some("name: U ")
    );
}
