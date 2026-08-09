//! Runtime checks for matchers compiled against Regexity's `no_std` surface.

use regexity_nostd_tests::{
    balanced, exercise, nullable_subroutine, push_count, subroutine_capture,
};

#[test]
fn every_entry_point_runs_under_no_std() {
    let (is, n, parts, replaced) = exercise("123-4567");
    // `\d{3}-\d{4}` spans the whole input.
    assert!(is);
    // `\w+` matches "123" and "4567" -- the `-` is not a word character.
    assert_eq!(n, 2);
    // Splitting on those two matches leaves the gap between them and an
    // empty piece at each end.
    assert_eq!(parts, ["", "-", ""]);
    // `(\w+)=(\w+)` finds nothing here, so the input comes back untouched.
    assert_eq!(&*replaced, "123-4567");
}

#[test]
fn a_match_split_across_pushed_blocks_is_found_under_no_std() {
    // The single `123-4567` match spans all three blocks, so finding it
    // requires the window to carry bytes across two `push` calls.
    assert_eq!(push_count(&["12", "3-45", "67"]), 1);
    // A match wholly inside one block still works, and one that never
    // completes must not be reported at `finish`.
    assert_eq!(push_count(&["123-4567"]), 1);
    assert_eq!(push_count(&["123-", "456"]), 0);
}

#[test]
fn deep_subroutine_recursion_uses_the_heap_under_no_std() {
    let input = format!("{}x{}", "(".repeat(400), ")".repeat(400));
    assert!(balanced(&input));
}

#[test]
fn subroutine_capture_restore_and_nullable_reentry_are_preserved() {
    assert_eq!(subroutine_capture("abcaXc"), Some("b"));
    assert!(nullable_subroutine(""));
    assert!(nullable_subroutine("a"));
    assert!(nullable_subroutine("aaaa"));
}
