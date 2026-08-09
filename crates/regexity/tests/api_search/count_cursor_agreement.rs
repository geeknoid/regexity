//! Public search contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::needless_collect,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]

use regexity::{Regex, regex};

regex!(CountEmpty, r"x{0,2}");

regex!(CountEmptyAlt, r"a*");

regex!(CountAnchored, r"(?m)^\w+");

regex!(CountEndAnchored, r"(?m)\w+$");

regex!(CountUtf8, r"\p{L}*");

regex!(CountPlain, r"[^a]+");

regex!(CountWord, r"\b\w+\b");

#[test]
fn count_agrees_with_the_shared_cursor() {
    // `find_iter` runs `cursor::step`; `count` runs its own loop. Any drift
    // between the two rules shows up here as a differing number of matches.
    macro_rules! agree {
        ($re:expr, $hay:expr) => {{
            let hay: &str = $hay;
            assert_eq!(
                $re.count(hay),
                $re.find_iter(hay).count(),
                "`{}` over {hay:?}: count and find_iter disagree",
                $re.as_str(),
            );
        }};
    }

    for hay in [
        "",
        "x",
        "xx",
        "xxx",
        "axa",
        "a",
        "aaa",
        "abc",
        "a\nbb\nccc",
        "\n",
        "\n\n",
        "one two three",
        "héllo wörld",
        "日本語 テスト",
        "é",
        "ééé",
        "a é b",
        "  spaced  out  ",
    ] {
        agree!(CountEmpty, hay);
        agree!(CountEmptyAlt, hay);
        agree!(CountAnchored, hay);
        agree!(CountEndAnchored, hay);
        agree!(CountUtf8, hay);
        agree!(CountPlain, hay);
        agree!(CountWord, hay);
    }
}

#[test]
fn the_count_agreement_test_is_not_vacuous() {
    // If every case counted zero, the test above would pass no matter what the
    // two loops did. These are the answers it is actually comparing.
    assert_eq!(CountEmpty.count("xxx"), 2);
    assert_eq!(CountEmptyAlt.count("axa"), 2);
    assert_eq!(CountUtf8.count("ééé"), 1);
    assert_eq!(CountWord.count("one two three"), 3);
}
