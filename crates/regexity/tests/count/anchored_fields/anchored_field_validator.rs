#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(
    LoopExpression,
    r"^(?P<loopexpr>[a-zA-Z_]\w*(\s*,\s*[a-zA-Z_]\w*)*)\s+in\s+(?P<iter>.+)$",
    dialect = Python
);
regex!(
    Assignment,
    r#"^(\s*)(?:define\s*\(\s*)?['"]?([A-Za-z_][A-Za-z0-9_]*)['"]?\s*(?:,|=>|=|:)\s*(.*)$"#,
    dialect = Go
);

#[expect(
    clippy::needless_pass_by_value,
    reason = "the fixture helper accepts owned inputs to keep matcher and builder call sites uniform"
)]
fn assert_parity<R: Regex<str>>(regex: R, haystack: &str) {
    assert_eq!(
        regex.count(haystack),
        regex.find_iter(haystack).count(),
        "{haystack:?}"
    );
}

#[test]
fn identifier_lists_preserve_unicode_and_end_z_semantics() {
    for (haystack, expected) in [
        ("x in value", 1),
        ("a,b in c", 1),
        ("a \u{2003},\t b in value", 1),
        ("aβ_9 in value", 1),
        ("β in value", 0),
        ("a, in value", 0),
        ("a b in value", 0),
        ("a in ", 0),
        ("a in value\n", 1),
        ("a\nin value", 1),
        ("a in value\nnext", 0),
    ] {
        assert_eq!(LoopExpression.count(haystack), expected, "{haystack:?}");
        assert_parity(LoopExpression, haystack);
    }

    let long = format!("name{} in {}", "β9".repeat(16_384), "x".repeat(65_536));
    assert_parity(LoopExpression, &long);
    assert_eq!(LoopExpression.count(&long), 1);
}

#[test]
fn assignment_preserves_optional_prefix_quotes_and_separators() {
    for (haystack, expected) in [
        ("x=", 1),
        ("x,tail", 1),
        ("x=>tail", 1),
        ("x:tail", 1),
        ("\u{2003}\tx = value", 1),
        ("define(x=value", 1),
        ("define \u{2003}( \t'x' => value", 1),
        ("'x=tail", 1),
        ("x'=tail", 1),
        ("\"x'=>tail", 1),
        ("define = value", 1),
        ("9x=value", 0),
        ("define(x", 0),
        ("x", 0),
        ("x=\n", 1),
        ("x=value\nnext", 0),
        ("\n x=value", 1),
    ] {
        assert_eq!(Assignment.count(haystack), expected, "{haystack:?}");
        assert_parity(Assignment, haystack);
    }

    let long = format!("define({}={}", "a".repeat(65_536), "z".repeat(65_536));
    assert_parity(Assignment, &long);
    assert_eq!(Assignment.count(&long), 1);
}

#[test]
fn captures_and_greedy_choices_remain_on_the_generic_matcher() {
    let loop_caps = LoopExpression
        .captures("a, b in source")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        loop_caps
            .name("loopexpr")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a, b"
    );
    assert_eq!(
        loop_caps
            .name("iter")
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "source"
    );

    let assignment_caps = Assignment
        .captures("  define ('name'=>value")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        assignment_caps
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "  "
    );
    assert_eq!(
        assignment_caps
            .get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "name"
    );
    assert_eq!(
        assignment_caps
            .get(3)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "value"
    );
}

#[test]
fn randomized_inputs_match_find_iteration() {
    let alphabet = [
        "a", "Z", "_", "9", "β", " ", "\t", "\u{2003}", "\n", ",", "=", ":", ">", "(", "'", "\"",
        "i", "n", "d", "e", "f",
    ];
    let mut state = 0x243f_6a88_u32;
    for _ in 0..384 {
        let mut haystack = String::new();
        for _ in 0..128 {
            state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            haystack.push_str(alphabet[(state as usize) % alphabet.len()]);
        }
        assert_parity(LoopExpression, &haystack);
        assert_parity(Assignment, &haystack);
    }
}
