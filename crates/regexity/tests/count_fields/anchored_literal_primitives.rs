#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    NumericProduct,
    r"^\d+[.,]?\d* ?(\* ?\d*[.,]?\d*)?$",
    dialect = Rust
);
regex!(Assignment, r"^([A-Za-z_]\w*)\s*=", dialect = Rust);
regex!(
    Requirement,
    r"^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\[[^\]]+\])?\s*(==|>=|<=|~=|!=|>|<)\s*([^\s,;]+)",
    dialect = Rust
);
regex!(
    WrappedName,
    r"\{(napi_build_version|node_napi_label)\}",
    dialect = Rust
);
regex!(HeterogeneousPair, r"ln -s|<\(", dialect = Go);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(compiled: R, pattern: &str, haystacks: &[&str]) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for haystack in haystacks {
        assert_eq!(
            compiled.count(haystack),
            reference.find_iter(haystack).count(),
            "{pattern:?} on {haystack:?}"
        );
        assert_eq!(
            compiled.find(haystack).map(|matched| matched.as_str()),
            reference.find(haystack).map(|matched| matched.as_str()),
            "find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn numeric_product_preserves_optional_and_unicode_fields() {
    assert_parity(
        NumericProduct,
        r"^\d+[.,]?\d* ?(\* ?\d*[.,]?\d*)?$",
        &[
            "",
            "1",
            "1.",
            "1,25",
            "1 ",
            "1*",
            "1 * .",
            "١٢,٣ * ٤.٥",
            ".1",
            "1  *2",
            "1*2 trailing",
            &"9".repeat(65_536),
        ],
    );
    assert_eq!(
        NumericProduct
            .captures("12.5 * 3,0")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("* 3,0")
    );
}

#[test]
fn anchored_assignment_preserves_identifier_and_whitespace_rules() {
    assert_parity(
        Assignment,
        r"^([A-Za-z_]\w*)\s*=",
        &[
            "",
            "name=",
            "_name\u{2003}=value",
            "a变量 =",
            "9name=",
            " name=",
            "name-with-dash=",
            &format!("{}=", "a".repeat(65_536)),
        ],
    );
    assert_eq!(
        Assignment
            .captures("a变量 = value")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("a变量")
    );
}

#[test]
fn package_requirement_preserves_partial_match_and_clause_rules() {
    assert_parity(
        Requirement,
        r"^([a-zA-Z0-9][-a-zA-Z0-9._]*)(\[[^\]]+\])?\s*(==|>=|<=|~=|!=|>|<)\s*([^\s,;]+)",
        &[
            "",
            "package==1.2 trailing",
            "package[extra] >= 2",
            "package[]==1",
            "package[extra >= 2",
            " package==1",
            "package==",
            &format!("{}>=1", "a".repeat(65_536)),
        ],
    );
}

#[test]
fn finite_literal_pairs_preserve_wrappers_priority_and_density() {
    assert_parity(
        WrappedName,
        r"\{(napi_build_version|node_napi_label)\}",
        &[
            "",
            "{napi_build_version}",
            "{node_napi_label}",
            "{napi_build_version}{node_napi_label}",
            "{napi_build_version",
            &"{napi_build_versioX}".repeat(8_192),
        ],
    );
    assert_parity(
        HeterogeneousPair,
        r"ln -s|<\(",
        &[
            "",
            "ln -s",
            "<(",
            "ln -s<(",
            "ln -x <x",
            &"ln -s <( ".repeat(8_192),
        ],
    );
    assert_eq!(
        WrappedName
            .captures("{node_napi_label}")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("node_napi_label")
    );
}
