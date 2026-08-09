#![allow(missing_docs, reason = "test code")]

use core::iter;

use regexity::{Regex, regex};

regex!(OpenerOrLineStart, r#"(?m)(?:[ @("`]|^)"#, dialect = Rust);
regex!(TerminatorOrLineStart, r"(?m)(?:[\n@]|^)", dialect = Rust);
regex!(LiteralOrLineStart, r"(?m)(?:ab|^)", dialect = Rust);
regex!(
    TerminatedLiteralOrLineStart,
    r"(?m)(?:\nb|^)",
    dialect = Rust
);

fn assert_parity<R: Regex>(compiled: &R, pattern: &str, haystack: &str) {
    let reference = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(
        compiled.count(haystack),
        reference.find_iter(haystack).count(),
        "{pattern:?} on {haystack:?}"
    );
    assert_eq!(
        compiled
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        reference
            .find_iter(haystack)
            .map(|matched| matched.range())
            .collect::<Vec<_>>(),
        "{pattern:?} on {haystack:?}"
    );
    for from in haystack
        .char_indices()
        .map(|(index, _)| index)
        .chain(iter::once(haystack.len()))
    {
        assert_eq!(
            compiled.is_match_at(haystack, from),
            reference.is_match_at(haystack, from),
            "{pattern:?} on {haystack:?} from={from}"
        );
    }
}

const HAYSTACKS: &[&str] = &[
    "",
    "\n",
    "\n\n",
    "a",
    "a\n",
    "a\nb",
    "x\nx",
    "\nx\nx\n",
    "ab\n\nba aa\n",
    "ab\nab\n\nb\nb",
    "say @me (or \"you\") `now`\nnext line\n",
    "é\n é@\nx",
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\nx",
];

#[test]
fn line_start_branches_match_reference() {
    let long = format!("{}\nx{}\n", "a".repeat(5_000), " b".repeat(700));
    for haystack in HAYSTACKS.iter().copied().chain(iter::once(long.as_str())) {
        assert_parity(&OpenerOrLineStart, r#"(?m)(?:[ @("`]|^)"#, haystack);
        assert_parity(&TerminatorOrLineStart, r"(?m)(?:[\n@]|^)", haystack);
        assert_parity(&LiteralOrLineStart, r"(?m)(?:ab|^)", haystack);
        assert_parity(&TerminatedLiteralOrLineStart, r"(?m)(?:\nb|^)", haystack);
    }
}
