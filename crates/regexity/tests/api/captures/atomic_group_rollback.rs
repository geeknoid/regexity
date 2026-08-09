//! Captures made inside an atomic group must be rolled back when the enclosing
//! branch later fails, exactly as `lookaround_capture_rollback` requires of a
//! lookaround. Found by the `fancy-regex` corpus sweep at 1200 patterns.

use regexity::regex;

// On "aaa" the atomic group *succeeds*, capturing the empty string into
// group 1 via `(0*)\1`, and only the following `[0-9]` fails. The left
// branch is therefore abandoned after the capture was written, and the
// right branch matches instead, so group 1 must be unset. Perl and CPython
// agree. The failure has to land after the atomic group: if the atomic
// group itself fails, its own inner alternation already rolls the capture
// back and the bug is invisible.
regex!(
    AtomicAlt,
    r"(?:(?>(0*)\1|(b|b)\1)[0-9])|[a-z]{3}?",
    dialect = Pcre
);

#[test]
fn a_failed_branch_does_not_leak_captures_out_of_an_atomic_group() {
    use regexity::Regex as _;

    let caps = AtomicAlt.captures("aaa").expect("right branch matches");
    assert_eq!(caps.get(0).map(|m| (m.start(), m.end())), Some((0, 3)));
    assert_eq!(caps.get(1), None, "group 1 is inside the failed branch");
    assert_eq!(caps.get(2), None);
}
