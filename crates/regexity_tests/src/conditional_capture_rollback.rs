//! Captures made inside an *expression conditional's condition* must be rolled
//! back when the enclosing branch later fails, exactly as `capture_rollback`
//! requires of an atomic group.
//!
//! The condition is the fourth and last construct that runs a subexpression
//! against `accept`, and it was the one left unguarded. Conditionals need a
//! dialect that has them, so unlike the atomic-loop case this cannot be reached
//! from the default dialect.
//!
//! Only the *succeeded condition, abandoned construct* direction is testable. A
//! condition that fails has already rolled its own captures back through
//! `emit_capture`, so there is no second case to assert here — a test for it
//! passes with the fix reverted, which is why none is written.

use regexity::regex;

// On "a" the lookahead condition succeeds and commits group 1 = (0,1). The
// `yes` branch then matches `a`, but the following `x` fails, so the whole left
// alternative is abandoned after the capture was written. The right branch `a`
// matches instead, so group 1 must be unset.
regex!(CondAlt, r"(?:(?(?=(a))a)x)|a", dialect = Pcre);

#[test]
fn a_failed_branch_does_not_leak_captures_out_of_a_conditional_condition() {
    use regexity::Regex as _;

    let caps = CondAlt.captures("a").expect("right branch matches");
    assert_eq!(caps.get(0).map(|m| (m.start(), m.end())), Some((0, 1)));
    assert_eq!(
        caps.get(1),
        None,
        "group 1 is inside the abandoned condition"
    );
}
