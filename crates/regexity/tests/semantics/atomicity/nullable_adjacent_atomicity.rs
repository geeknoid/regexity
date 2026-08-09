//! Nullable prefixes must not hide a required token from loop give-back analysis.
#![allow(missing_docs, clippy::unwrap_used, reason = "test code")]

use regexity::{Regex, regex};

regex!(Forward, r"\Aa*(b?a)c\z", dialect = Rust);
regex!(Backward, r"\Ac(ab?)a*\z", right_to_left, dialect = DotNet);

#[test]
fn nullable_adjacent_forward_selected_semantics() {
    let reference = regex::Regex::new(r"\Aa*(b?a)c\z")
        .expect("test fixture must compile or produce the expected match");
    for haystack in [
        "", "ac", "aac", "aaac", "bac", "abac", "aabac", "c", "bc", "abc", "aca",
    ] {
        let expected = reference.captures(haystack);
        assert_eq!(
            Forward.is_match(haystack),
            expected.is_some(),
            "{haystack:?}"
        );
        assert_eq!(
            Forward.find(haystack).map(|m| (m.start(), m.end())),
            expected
                .as_ref()
                .and_then(|c| c.get(0))
                .map(|m| (m.start(), m.end())),
            "{haystack:?}",
        );
        let captures = Forward.captures(haystack);
        assert_eq!(
            captures
                .as_ref()
                .and_then(|c| c.get(1))
                .map(|m| (m.start(), m.end())),
            expected
                .as_ref()
                .and_then(|c| c.get(1))
                .map(|m| (m.start(), m.end())),
            "{haystack:?}",
        );
    }
    assert_eq!(
        Forward
            .captures("ac")
            .expect("test fixture must compile or produce the expected match")
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a"
    );
}

#[test]
fn nullable_adjacent_backward_selected_semantics() {
    // Explicit expectations avoid treating the implementation's mirror as an oracle.
    for (haystack, group) in [
        ("", None),
        ("ca", Some((1, 2))),
        ("caa", Some((1, 2))),
        ("caaa", Some((1, 2))),
        ("cab", Some((1, 3))),
        ("caba", Some((1, 3))),
        ("cabaa", Some((1, 3))),
        ("c", None),
        ("cb", None),
        ("cba", None),
        ("aca", None),
    ] {
        assert_eq!(Backward.is_match(haystack), group.is_some(), "{haystack:?}");
        assert_eq!(
            Backward.find(haystack).map(|m| (m.start(), m.end())),
            group.map(|_| (0, haystack.len())),
            "{haystack:?}",
        );
        let captures = Backward.captures(haystack);
        assert_eq!(
            captures
                .as_ref()
                .and_then(|c| c.get(1))
                .map(|m| (m.start(), m.end())),
            group,
            "{haystack:?}",
        );
    }
}
