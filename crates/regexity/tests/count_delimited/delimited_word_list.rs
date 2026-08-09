#![allow(missing_docs, reason = "test code")]

use regexity::{Regex, regex};

regex!(WordList, r"[(](\w+[|])+\w+[)]");

fn assert_parity(haystack: &str) {
    let pattern = r"[(](\w+[|])+\w+[)]";
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        WordList.count(haystack),
        reference.find_iter(haystack).count(),
        "{haystack:?}"
    );
    assert_eq!(
        WordList
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        "{haystack:?}"
    );
}

#[test]
fn list_lengths_unicode_and_non_overlap_match_reference() {
    for haystack in [
        "",
        "(a|b)",
        "(one|two|three)",
        "(α|β)",
        "(魚_1|δ2|три)",
        "x(a|b)y(c|d|e)",
        "((a|b))",
        "(a|b)(c|d)",
    ] {
        assert_parity(haystack);
    }
}

#[test]
fn malformed_and_dense_candidates_match_reference() {
    for haystack in [
        "()", "(a)", "(|a)", "(a|)", "(a||b)", "(a-b|c)", "(a b|c)", "(a|b", "a|b)", "((|))",
    ] {
        assert_parity(haystack);
    }
    let dense = format!(
        "{}(final|value)",
        "(a) (|b) (a|) (a||b) (( broken ".repeat(8_192)
    );
    assert_parity(&dense);
}

#[test]
fn repeated_capture_stays_on_generic_matcher() {
    let captures = WordList
        .captures("(one|two|three)")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        captures
            .get(0)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "(one|two|three)"
    );
    assert_eq!(
        captures
            .get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "two|"
    );
}

#[test]
fn randomized_lists_match_reference() {
    let fields = ["a", "word_2", "αβ", "魚7", "три"];
    let mut state = 0x85eb_ca6b_u32;
    for case in 0..512 {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let count = (state as usize % 6) + 1;
        let mut value = String::from("(");
        for field in 0..count {
            if field != 0 {
                value.push('|');
            }
            value.push_str(fields[(state as usize + field) % fields.len()]);
        }
        value.push(')');
        if case % 7 == 0 {
            value.insert(value.len() - 1, '|');
        } else if case % 11 == 0 {
            value.insert(1, ' ');
        }
        assert_parity(&value);
    }
}
