//! Captures made inside a look-around must be rolled back once the assertion
//! has been decided, since the look-around consumes nothing and its groups must
//! not leak into the enclosing match.

use regexity::{Regex, regex};

// The reduced fuzz case: the lookahead's group 2 matched, but `(?:_)` then
// failed, so the whole left branch is abandoned for `|b`. Group 2 must not
// survive into the successful branch.
regex!(
    Leak,
    r"(?i)((?=_?(bb?))(?:_)(?:(_b|c{1,2})[a-c]))|b",
    dialect = Pcre
);
// A successful positive lookaround *does* publish its captures.
regex!(KeepAhead, r"(?=(b))b", dialect = Pcre);
regex!(KeepBehind, r"(?<=(a))b", dialect = Pcre);
// A negative lookaround never publishes them.
regex!(NegDrop, r"(?!(a))b", dialect = Pcre);

fn groups(c: &regexity::Captures, n: usize) -> Vec<Option<(usize, usize)>> {
    (1..=n)
        .map(|i| c.get(i).map(|m| (m.start(), m.end())))
        .collect()
}

#[test]
fn failed_branch_does_not_leak_lookahead_captures() {
    let c = Leak
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(c.get(0).map(|m| (m.start(), m.end())), Some((1, 2)));
    assert_eq!(groups(&c, 3), vec![None, None, None]);
}

#[test]
fn successful_lookaround_publishes_captures() {
    let c = KeepAhead
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(groups(&c, 1), vec![Some((1, 2))]);
    let c = KeepBehind
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(groups(&c, 1), vec![Some((0, 1))]);
}

#[test]
fn negative_lookaround_drops_captures() {
    let c = NegDrop
        .captures("ab")
        .expect("test fixture must compile or produce the expected match");
    assert_eq!(groups(&c, 1), vec![None]);
}
