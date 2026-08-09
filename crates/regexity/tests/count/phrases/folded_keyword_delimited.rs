#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(DistKey, r"(?is)\s+DISTKEY\s*\([^)]*\)", dialect = Go);
regex!(
    CapturedDistKey,
    r"(?is)\s+(DISTKEY)\s*\([^)]*\)",
    dialect = Go
);

fn assert_parity(haystack: &str) {
    let pattern = r"(?is)\s+DISTKEY\s*\([^)]*\)";
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        DistKey.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

#[test]
fn folded_keyword_unicode_whitespace_and_bodies_match_reference() {
    for haystack in [
        "",
        " DISTKEY()",
        "\tDiStKeY \n (body)",
        "x\u{2003}\u{3000}distkey\u{2002}(one two)",
        " \u{a0}DI\u{17f}T\u{212a}EY(foo\nbar)",
        " DISTKEY(a(b)c)",
        " DISTKEY(first) \nDISTKEY(second)",
        "x DISTKEY()y DISTKEY(z)",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn malformed_and_dense_candidates_match_reference() {
    for haystack in [
        "DISTKEY()",
        " xDISTKEY()",
        " DISTKEY",
        " DISTKEY ",
        " DISTKEY body)",
        " DISTKEY(body",
        " DISTKEY (unterminated DISTKEY (still open",
        " DISTKEY]body)",
    ] {
        assert_parity(haystack);
    }

    let haystack = format!(
        "{}\u{2003}DISTKEY\u{3000}(final)",
        " DISTKEY nope DISTKEY[bad] xDISTKEY() ".repeat(4_096)
    );
    assert_parity(&haystack);
}

#[test]
fn captures_and_greedy_whitespace_remain_on_the_generic_matcher() {
    let haystack = "x \tDISTKEY()";
    let matched = CapturedDistKey
        .find(haystack)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(matched.as_str(), " \tDISTKEY()");
    let captures = CapturedDistKey
        .captures(haystack)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "DISTKEY"
    );
}
