#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    ExactRoute,
    r"^/sys/internal/counters/activity/export$",
    dialect = Go
);
regex!(RustExact, r"^literal$", dialect = Rust);
regex!(StartPrefix, r"^START ", dialect = Rust);
regex!(ListMarker, r"^(\s*[-+*]|\s*\d+\.)\s+", dialect = Rust);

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
            compiled.count(haystack),
            compiled.find_iter(haystack).count(),
            "count/find parity for {pattern:?} on {haystack:?}"
        );
    }
}

#[test]
fn exact_and_prefix_routes_preserve_anchor_semantics() {
    assert_parity(
        ExactRoute,
        r"^/sys/internal/counters/activity/export$",
        &[
            "",
            "/sys/internal/counters/activity/export",
            "/sys/internal/counters/activity/export\n",
            "/sys/internal/counters/activity/export/extra",
            "x/sys/internal/counters/activity/export",
        ],
    );
    assert_parity(
        RustExact,
        r"^literal$",
        &[
            "literal",
            "literal\n",
            "literal\r\n",
            "literalx",
            "xliteral",
        ],
    );
    assert_parity(
        StartPrefix,
        r"^START ",
        &[
            "",
            "START ",
            "START value",
            "START \nnext",
            "xSTART ",
            "START",
            "\nSTART ",
        ],
    );
}

#[test]
fn bullet_and_number_markers_preserve_unicode_classes() {
    assert_parity(
        ListMarker,
        r"^(\s*[-+*]|\s*\d+\.)\s+",
        &[
            "- item",
            "  +\titem",
            "\u{2003}*\u{2002}item",
            "1. item",
            "١٢.\u{2003}item",
            "\u{2003}４２.\titem",
            "-item",
            "1.item",
            ". item",
            "x- item",
            "\n- item",
            "\u{2003}١٢x item",
        ],
    );

    let captures = ListMarker
        .captures("\u{2003}١٢. item")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "\u{2003}١٢."
    );
}

#[test]
fn long_prefixes_and_whitespace_runs_remain_count_find_equivalent() {
    for haystack in [
        format!("{}- item", "\u{2003}".repeat(16_384)),
        format!("{}١٢٣. item", "\t".repeat(32_768)),
        "0".repeat(65_536),
        " ".repeat(65_536),
    ] {
        assert_eq!(
            ListMarker.count(&haystack),
            ListMarker.find_iter(&haystack).count()
        );
    }
}
