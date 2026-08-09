#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const SINGLE_PATTERN: &str =
    r"^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\[[^\]]+\])?\s*(==|>=|<=|~=|!=|>|<)\s*([^\s,;]+)";
const REPEATED_PATTERN: &str = r"^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\[[^\]]+\])?\s*((?:==|>=|<=|~=|!=|>|<)\s*[^\s;,]+(?:\s*,\s*(?:==|>=|<=|~=|!=|>|<)\s*[^\s;,]+)*)";

regex!(
    SingleRequirement,
    r"^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\[[^\]]+\])?\s*(==|>=|<=|~=|!=|>|<)\s*([^\s,;]+)",
    dialect = Rust
);
regex!(
    RepeatedRequirement,
    r"^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\[[^\]]+\])?\s*((?:==|>=|<=|~=|!=|>|<)\s*[^\s;,]+(?:\s*,\s*(?:==|>=|<=|~=|!=|>|<)\s*[^\s;,]+)*)",
    dialect = Rust
);
regex!(
    BoundedName,
    r"^[^<>*%&:\\/?]{0,127}[^.<>*%&:\\/?]$",
    dialect = Go
);

fn assert_parity(regexity: &impl Regex, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regexity.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        regexity.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
}

#[test]
fn anchored_requirement_count_preserves_partial_matches_and_captures() {
    for haystack in [
        "",
        "package==1.2 trailing text",
        "package[extra] >= 2",
        "package",
        " package==1",
        "package==",
        "пакет==1",
    ] {
        assert_parity(&SingleRequirement, SINGLE_PATTERN, haystack);
    }
    assert_eq!(
        SingleRequirement
            .captures("package[extra] >= 2")
            .and_then(|captures| captures.get(2))
            .map(|matched| matched.as_str()),
        Some("[extra]")
    );
}

#[test]
fn repeated_requirement_count_handles_long_adversarial_near_misses() {
    let long_name = "a".repeat(65_536);
    let long_digits = "0".repeat(65_536);
    for haystack in [
        long_name.as_str(),
        long_digits.as_str(),
        "package>=1, !=2, ~=3 trailing",
        "package>=1,",
        "package[extra]>=1, <=2",
    ] {
        assert_parity(&RepeatedRequirement, REPEATED_PATTERN, haystack);
    }
}

#[test]
fn bounded_anchored_validator_preserves_length_and_terminal_rules() {
    let pattern = r"^[^<>*%&:\\/?]{0,127}[^.<>*%&:\\/?]$";
    for haystack in [
        String::new(),
        "a".repeat(126),
        "a".repeat(127),
        "a".repeat(128),
        "a".repeat(129),
        format!("{}<", "a".repeat(126)),
        format!("{}<a", "a".repeat(126)),
        format!("{}.", "a".repeat(127)),
        format!("{}:", "a".repeat(127)),
        "é".repeat(64),
        "é".repeat(127),
        "é".repeat(128),
        "é".repeat(129),
        format!("{}.", "é".repeat(127)),
        format!("{}<a", "é".repeat(63)),
    ] {
        assert_parity(&BoundedName, pattern, &haystack);
    }
}
