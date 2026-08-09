#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(MixedAnchors, r"^true$|false$", dialect = Rust);
regex!(MixedAnchorsEndZ, r"^true$|false$", dialect = Python);
regex!(NestedAnchors, r"^(yes|y)$|no$", dialect = Python);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex>(ours: R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        ours.find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.as_str())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
    assert_eq!(
        ours.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

#[test]
fn independently_anchored_branches_match_reference() {
    for haystack in [
        "",
        "true",
        "false",
        "xtrue",
        "truex",
        "xfalse",
        "falsex",
        "truefalse",
        "falsetrue",
        "prefix false",
        "true\n",
        "false\n",
        "prefix false\n",
        "falsefalse",
    ] {
        assert_parity(MixedAnchors, r"^true$|false$", haystack);
    }
}

#[test]
fn end_z_and_nested_alternatives_match_reference() {
    for (haystack, expected) in [
        ("", 0),
        ("true", 1),
        ("false", 1),
        ("true\n", 1),
        ("false\n", 1),
        ("prefix false\n", 1),
        ("xtrue\n", 0),
        ("falsex\n", 0),
    ] {
        assert_eq!(MixedAnchorsEndZ.count(haystack), expected, "{haystack:?}");
    }
    for (haystack, expected) in [
        ("yes", 1),
        ("y", 1),
        ("no", 1),
        ("prefix no", 1),
        ("yes\n", 1),
        ("no\n", 1),
        ("yesno", 1),
        ("nox", 0),
    ] {
        assert_eq!(NestedAnchors.count(haystack), expected, "{haystack:?}");
    }
}

#[test]
fn long_nonmatching_inputs_remain_zero_or_one() {
    let dense = format!("{}false", "true falsx ".repeat(32 * 1024));
    assert_eq!(MixedAnchors.count(&dense), 1);
    assert_eq!(MixedAnchors.count("true falsx ".repeat(32 * 1024)), 0);
}
