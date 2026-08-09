#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

const PATTERN: &str =
    r"\$\{[^}]*\}|\{\{[^}]*\}\}|\{[A-Za-z0-9_.-]+\}|%[sdvq]|__[A-Z0-9_]+__|\$[A-Z][A-Z0-9_]*";

regex!(
    Placeholders,
    r"\$\{[^}]*\}|\{\{[^}]*\}\}|\{[A-Za-z0-9_.-]+\}|%[sdvq]|__[A-Z0-9_]+__|\$[A-Z][A-Z0-9_]*",
    dialect = Rust
);

fn assert_parity(haystack: &str) {
    let reference = regex::Regex::new(PATTERN)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        Placeholders.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        Placeholders.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{haystack:?}"
    );
    assert_eq!(
        Placeholders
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
fn placeholder_count_preserves_priority_greediness_and_non_overlap() {
    for haystack in [
        "",
        "${x}{{y}}{z}%s__NAME__$VALUE",
        "${}$A{{}}{a.b-c_}%d%q",
        "${unterminated {{single} {bad space} %x __lower__ $a",
        "${$VALUE}{{$X}}{A}__A____B__$Z9_",
        "{{x}}}{{y}}${z}}{ok}{also.ok}",
        "$X${y}$Z{{q}}__A____",
        "é${世界}世界$Aé{ascii_only}",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn dense_opener_bytes_and_malformed_placeholders_remain_linear_and_correct() {
    let haystack = format!(
        "{}{}{}{}${{valid}}__VALID__$VALUE",
        "$".repeat(32_768),
        "{".repeat(32_768),
        "%".repeat(32_768),
        "_".repeat(32_768),
    );
    assert_parity(&haystack);
    assert_parity(&format!("{}${{valid}}", "${unterminated ".repeat(16_384)));
    assert_parity(&format!(
        "{}{{{{valid}}}}",
        "{{unterminated ".repeat(16_384)
    ));
    assert_parity(&"${unterminated ".repeat(16_384));
    assert_parity(&"{{unterminated ".repeat(16_384));
}

#[test]
fn long_no_candidate_haystack_remains_correct() {
    assert_parity(&"a".repeat(65_536));
}
