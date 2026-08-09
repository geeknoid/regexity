#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(TypeStruct, r"(?m)^\s*type\s+(\w+)\s+struct\s*\{");
regex!(Q6Record, r"(\w+)\s+Q6_\w+\(([^)]*)\)");

fn assert_parity<R: Regex>(regexity: &R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        regexity.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} {haystack:?}"
    );
    assert_eq!(
        regexity.find(haystack).map(|matched| matched.as_str()),
        reference.find(haystack).map(|matched| matched.as_str()),
        "{pattern:?} {haystack:?}"
    );
}

#[test]
fn line_identifier_fields_preserve_multiline_unicode_and_greediness() {
    let pattern = r"(?m)^\s*type\s+(\w+)\s+struct\s*\{";
    for haystack in [
        "",
        "type Name struct {",
        "  type\u{2003}Δοκιμή\u{3000}struct\t{",
        "prefix type Name struct {",
        "x\n\ttype 名称 struct {",
        "\n\n type One struct {\ntype Two struct{",
        "type struct {",
        "type Name structure {",
        "type Name struct",
        "type Name\nstruct {",
        "x\n \n type Across struct {",
    ] {
        assert_parity(&TypeStruct, pattern, haystack);
    }
    assert_eq!(
        TypeStruct
            .captures("type Δοκιμή struct {")
            .and_then(|captures| captures.get(1))
            .map(|matched| matched.as_str()),
        Some("Δοκιμή")
    );
}

#[test]
fn parenthesized_identifier_fields_preserve_unicode_and_first_closer() {
    let pattern = r"(\w+)\s+Q6_\w+\(([^)]*)\)";
    for haystack in [
        "",
        "name Q6_field()",
        "δοκιμή\u{2003}Q6_字段(value)",
        "name Q6_field(a(b)c)",
        "name Q6_(value)",
        "nameQ6_field(value)",
        "name Q6_field(value",
        "name Q6_field)value(",
        "one Q6_a(x)two Q6_b(y)",
        "é Q6_名(\nbody\n)",
    ] {
        assert_parity(&Q6Record, pattern, haystack);
    }
    let captures = Q6Record
        .captures("name Q6_field(a(b)c)")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures.get(1).map(|matched| matched.as_str()),
        Some("name")
    );
    assert_eq!(captures.get(2).map(|matched| matched.as_str()), Some("a(b"));
}

#[test]
fn dense_malformed_markers_match_reference() {
    let type_records = format!(
        "{}\ntype Final struct {{",
        "typeNope type x structure { prefix type Bad struct { Q6_ ".repeat(2_048)
    );
    assert_parity(
        &TypeStruct,
        r"(?m)^\s*type\s+(\w+)\s+struct\s*\{",
        &type_records,
    );

    let q6_records = format!(
        "{} final Q6_name(body)",
        "Q6_ name Q6_(body name Q6_field body) ".repeat(2_048)
    );
    assert_parity(&Q6Record, r"(\w+)\s+Q6_\w+\(([^)]*)\)", &q6_records);
}
