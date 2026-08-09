//! Captures made inside an *atomic general loop* must be rolled back when the
//! enclosing branch later fails, exactly as `capture_rollback` requires of an
//! atomic group.
//!
//! This is the same invariant, reached by a different spelling. Auto-atomicity
//! rewrites `(a)+b` to `Node::Loop { kind: Atomic }` because the body is
//! disjoint from the following `b`, and that routes to a different emitter than
//! the `Node::Atomic(Node::Loop { .. })` an explicit `(?>...)` produces. The two
//! must agree, so no PCRE feature is needed here — the default `Rust` dialect
//! reaches it through the reduce pass.

use regexity::regex;

// On "aa" the loop consumes both `a`s, committing group 1 = (1,2). `b` then
// fails, and because the loop is atomic there is no give-back, so the left
// branch is abandoned with the capture already written. The right branch `a`
// matches instead, so group 1 must be unset.
regex!(AtomicLoopAlt, r"(?:(a)+b)|a");

#[test]
fn a_failed_branch_does_not_leak_captures_out_of_an_atomic_general_loop() {
    use regexity::Regex as _;

    let caps = AtomicLoopAlt.captures("aa").expect("right branch matches");
    assert_eq!(caps.get(0).map(|m| (m.start(), m.end())), Some((0, 1)));
    assert_eq!(
        caps.get(1),
        None,
        "group 1 is inside the abandoned atomic loop"
    );
}
