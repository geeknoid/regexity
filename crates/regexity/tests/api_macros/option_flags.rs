//! Public macros contracts.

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

regex!(FlagCi, r"abc", case_insensitive);

regex!(FlagMl, r"^a", multi_line);

regex!(FlagDot, r"a.b", dot_matches_new_line);

regex!(FlagX, r"a b c", ignore_whitespace);

regex!(FlagSwap, r"a+", swap_greed);

regex!(FlagCrlf, r"^a", crlf);

regex!(FlagEcma, r"\w+", ecma_script);

regex!(FlagOctal, r"\101", octal);

regex!(FlagMulti, r"\w+", case_insensitive, multi_line);

#[test]
fn all_flags_compile_and_run() {
    assert!(FlagCi.is_match("ABC"));
    assert!(FlagMl.find_iter("x\nay").count() >= 1);
    assert!(FlagDot.is_match("a\nb"));
    assert!(FlagX.is_match("abc"));
    assert_eq!(FlagSwap.find("aaa").map(|m| m.as_str()), Some("a")); // swap_greed: + is lazy
    assert!(FlagCrlf.is_match("a"));
    assert!(FlagEcma.is_match("word"));
    assert!(FlagOctal.is_match("A")); // \101 == 'A'
    assert!(FlagMulti.is_match("WORD"));
}
