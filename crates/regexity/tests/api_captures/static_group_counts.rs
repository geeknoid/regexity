//! `static_captures_len` must agree with the `regex` crate, whose documented
//! examples are reproduced here verbatim, plus the constructs `regex` cannot
//! express (lookaround, atomic groups, conditionals).

use regexity::{Regex, regex};

regex!(P0, r"a");
regex!(P1, r"(a)");
regex!(P2, r"(a)|(b)");
regex!(P3, r"(a)(b)|(c)(d)");
regex!(P4, r"(a)|b");
regex!(P5, r"(b)*");
regex!(P6, r"(b)+");
regex!(P7, r"(a)(b)(c)");
regex!(P8, r"(?:a)(b)");
regex!(P9, r"((a)(b))");
regex!(P10, r"(a){2,3}");
regex!(P11, r"(a){0,3}");
regex!(P12, r"(a)?");
// Literal-set fast path (pure alternation of literals, no groups).
regex!(P13, r"foo|bar|baz");
// Nested: an alternation inside a guaranteed group.
regex!(P14, r"((a)|(b))");

// Constructs with no `regex` equivalent.
regex!(L1, r"(?=(a))a", dialect = Pcre);
regex!(L2, r"(?!(a))b", dialect = Pcre);
regex!(L3, r"(?<=(a))b", dialect = Pcre);
regex!(L4, r"(?>(a))", dialect = Pcre);

#[test]
fn matches_the_regex_crate() {
    for (name, pattern, got) in [
        ("P0", r"a", P0.static_captures_len()),
        ("P1", r"(a)", P1.static_captures_len()),
        ("P2", r"(a)|(b)", P2.static_captures_len()),
        ("P3", r"(a)(b)|(c)(d)", P3.static_captures_len()),
        ("P4", r"(a)|b", P4.static_captures_len()),
        ("P5", r"(b)*", P5.static_captures_len()),
        ("P6", r"(b)+", P6.static_captures_len()),
        ("P7", r"(a)(b)(c)", P7.static_captures_len()),
        ("P8", r"(?:a)(b)", P8.static_captures_len()),
        ("P9", r"((a)(b))", P9.static_captures_len()),
        ("P10", r"(a){2,3}", P10.static_captures_len()),
        ("P11", r"(a){0,3}", P11.static_captures_len()),
        ("P12", r"(a)?", P12.static_captures_len()),
        ("P13", r"foo|bar|baz", P13.static_captures_len()),
        ("P14", r"((a)|(b))", P14.static_captures_len()),
    ] {
        let want = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match")
            .static_captures_len();
        assert_eq!(got, want, "{name}: /{pattern}/");
    }
}

#[test]
fn constructs_regex_cannot_express() {
    // A positive assertion must match, so its group always participates.
    assert_eq!(L1.static_captures_len(), Some(2));
    // A negative one succeeds only when its body failed, so its group never does.
    assert_eq!(L2.static_captures_len(), Some(1));
    assert_eq!(L3.static_captures_len(), Some(2));
    // An atomic group is transparent to which groups participate.
    assert_eq!(L4.static_captures_len(), Some(2));
}

/// The count must actually describe the captures a match reports.
#[test]
fn agrees_with_observed_captures() {
    fn check(n: Option<usize>, c: &regexity::Captures) {
        if let Some(n) = n {
            let set = (0..c.len()).filter(|i| c.get(*i).is_some()).count();
            assert_eq!(set, n, "static count disagrees with the captures reported");
        }
    }
    check(
        P1.static_captures_len(),
        &P1.captures("a")
            .expect("test fixture must compile or produce the expected match"),
    );
    check(
        P2.static_captures_len(),
        &P2.captures("b")
            .expect("test fixture must compile or produce the expected match"),
    );
    check(
        P3.static_captures_len(),
        &P3.captures("cd")
            .expect("test fixture must compile or produce the expected match"),
    );
    check(
        P6.static_captures_len(),
        &P6.captures("bbb")
            .expect("test fixture must compile or produce the expected match"),
    );
    check(
        P9.static_captures_len(),
        &P9.captures("ab")
            .expect("test fixture must compile or produce the expected match"),
    );
    check(
        L1.static_captures_len(),
        &L1.captures("a")
            .expect("test fixture must compile or produce the expected match"),
    );
    check(
        L2.static_captures_len(),
        &L2.captures("b")
            .expect("test fixture must compile or produce the expected match"),
    );
}
