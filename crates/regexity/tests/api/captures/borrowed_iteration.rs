//! Public captures contracts.

use regexity::{Regex, regex};

regex!(Word, r"[a-z]{1,16}");

/// `IntoIterator for &Captures`, which is a different entry point from
/// `Captures::iter` even though it delegates to it.
#[test]
fn captures_can_be_iterated_by_reference() {
    let caps = Word.captures("one").expect("the pattern matches");
    let by_trait: Vec<_> = (&caps).into_iter().collect();
    assert_eq!(by_trait.len(), caps.iter().count());
    assert_eq!(
        by_trait[0].map(|m| m.as_str()),
        Some("one"),
        "group 0 is the overall match"
    );
}
