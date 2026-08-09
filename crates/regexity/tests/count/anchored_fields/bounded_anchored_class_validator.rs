#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    LeadingAndTail,
    r"^[A-Za-z0-9][A-Za-z0-9_.@:-]{0,254}$",
    dialect = Python
);
regex!(SingleClass, r"^[A-Za-z0-9]{1,16}$", dialect = Go);

fn assert_parity<R: Regex>(regexity: &R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regexity.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        regexity.find(haystack).map(|matched| matched.range()),
        reference.find(haystack).map(|matched| matched.range()),
        "{haystack:?}"
    );
}

#[test]
fn first_class_and_bounded_tail_preserve_bounds_and_end_z() {
    let pattern = r"^[A-Za-z0-9][A-Za-z0-9_.@:-]{0,254}$";
    for haystack in [
        String::new(),
        "a".to_owned(),
        "a.".to_owned(),
        "Z9_.@:-".to_owned(),
        ".a".to_owned(),
        "a/".to_owned(),
        "a".repeat(254),
        "a".repeat(255),
        "a".repeat(256),
        format!("{}\n", "a".repeat(255)),
        format!("{}\n", "a".repeat(256)),
        "é".to_owned(),
        "aé".to_owned(),
    ] {
        assert_eq!(
            LeadingAndTail.count(&haystack),
            usize::from(LeadingAndTail.find(&haystack).is_some()),
            "{haystack:?}"
        );
        if !haystack.ends_with('\n') {
            assert_parity(&LeadingAndTail, pattern, &haystack);
        }
    }
    assert_eq!(LeadingAndTail.count(format!("{}\n", "a".repeat(255))), 1);
    assert_eq!(LeadingAndTail.count(format!("{}\n", "a".repeat(256))), 0);
}

#[test]
fn single_bounded_class_preserves_exact_go_end() {
    let pattern = r"^[A-Za-z0-9]{1,16}$";
    for haystack in [
        String::new(),
        "a".to_owned(),
        "A0".to_owned(),
        "a".repeat(15),
        "a".repeat(16),
        "a".repeat(17),
        "a_b".to_owned(),
        "abc\n".to_owned(),
        "é".to_owned(),
    ] {
        assert_parity(&SingleClass, pattern, &haystack);
    }
}
