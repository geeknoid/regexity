#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]
//! Bounded general repeats emitted as a counter rather than by unrolling.
//!
//! A repeat whose body is more than a single character is unrolled while the
//! number of optional copies is small, and compiled to a counter above that.
//! The two shapes have to be indistinguishable in behaviour, so everything here
//! is checked against the `regex` crate rather than against hand-written
//! expectations -- an independent engine is the only thing that can catch the
//! counter and the unrolling agreeing with each other and both being wrong.
//!
//! `find` matters as much as `is_match`: greedy and lazy repeats accept the same
//! inputs and differ only in *which* span they select, so a counter that lost
//! the greedy/lazy ordering would still pass an acceptance-only test.

use regexity::{Regex, regex};

// Past the unroll limit, so these are counters.
regex!(Greedy, r"^(?:abc){1,64}$");
regex!(Lazy, r"^(?:abc){1,64}?$");
regex!(GreedyFind, r"(?:ab){2,40}");
regex!(LazyFind, r"(?:ab){2,40}?");
regex!(Alt, r"^(?:ab|ba){1,30}b$");
regex!(Nullable, r"^(?:a?b?){0,50}b$");
regex!(Nested, r"^(?:(?:ab){1,20}c){1,20}$");

// Below the limit, so this one is still unrolled: the same assertions have to
// hold for both shapes, and this is what keeps them honest.
regex!(Unrolled, r"^(?:abc){1,4}$");
regex!(Counted64, r"^(?:abc){1,64}$", dialect = Rust);
regex!(Counted1000, r"^(?:abc){1,1000}$", dialect = Rust);

fn check_is_match(name: &str, pat: &str, ours: &dyn Fn(&str) -> bool, haystacks: &[String]) {
    let theirs =
        regex::Regex::new(pat).expect("test fixture must compile or produce the expected match");
    for h in haystacks {
        assert_eq!(
            ours(h),
            theirs.is_match(h),
            "{name}: is_match disagreed on a {}-byte haystack",
            h.len()
        );
    }
}

fn abc(n: usize) -> String {
    "abc".repeat(n)
}

#[test]
fn greedy_counted_repeat_agrees_with_the_regex_crate() {
    let mut hs: Vec<String> = (0..10).map(abc).collect();
    hs.extend([abc(63), abc(64), abc(65), abc(200)]);
    // Near-misses: correct right up to the last byte, so every count is tried.
    hs.extend([abc(63) + "abd", abc(63) + "ab", "abd".to_string()]);
    check_is_match("greedy", r"^(?:abc){1,64}$", &|h| Greedy.is_match(h), &hs);
    check_is_match("lazy", r"^(?:abc){1,64}?$", &|h| Lazy.is_match(h), &hs);
    check_is_match(
        "unrolled",
        r"^(?:abc){1,4}$",
        &|h| Unrolled.is_match(h),
        &hs,
    );
}

#[test]
fn anchored_counted_repeats_preserve_count_without_expanded_tables() {
    let small = regex::Regex::new(r"^(?:abc){1,64}$")
        .expect("test fixture must compile or produce the expected match");
    let large = regex::Regex::new(r"^(?:abc){1,1000}$")
        .expect("test fixture must compile or produce the expected match");
    for n in [0, 1, 8, 63, 64, 65, 999, 1000, 1001] {
        for h in [
            abc(n),
            abc(n) + "abd",
            abc(n) + "ab",
            abc(n) + "\n",
            format!("x{}", abc(n)),
        ] {
            assert_eq!(
                Counted64.count(&h),
                small.find_iter(&h).count(),
                "bound 64, {n} repetitions, {} bytes",
                h.len()
            );
            assert_eq!(
                Counted1000.count(&h),
                large.find_iter(&h).count(),
                "bound 1000, {n} repetitions, {} bytes",
                h.len()
            );
        }
    }
}

#[test]
fn a_counted_repeat_over_an_alternation_agrees() {
    // Ambiguous body: `ab` and `ba` overlap, so a given run of alternating
    // letters can be carved up in more than one way and refuting it means
    // exploring counts and splits together.
    let mut hs: Vec<String> = Vec::new();
    for n in 0..12 {
        hs.push(format!("{}b", "ab".repeat(n)));
        hs.push(format!("{}b", "ba".repeat(n)));
        hs.push(format!("{}a", "ab".repeat(n)));
    }
    hs.push("ab".repeat(29) + "b");
    hs.push("ab".repeat(40) + "b");
    check_is_match("alt", r"^(?:ab|ba){1,30}b$", &|h| Alt.is_match(h), &hs);
}

#[test]
fn a_counted_repeat_with_a_nullable_body_agrees() {
    // The body can match empty, so iterations need not consume. The bound is
    // what guarantees termination, and it has to do so for the counter too.
    let mut hs: Vec<String> = Vec::new();
    for n in 0..12 {
        hs.push(format!("{}b", "a".repeat(n)));
        hs.push(format!("{}b", "ab".repeat(n)));
        hs.push(format!("{}c", "ab".repeat(n)));
    }
    hs.extend(["a".repeat(60) + "b", "b".to_string(), "a".repeat(60)]);
    check_is_match(
        "nullable",
        r"^(?:a?b?){0,50}b$",
        &|h| Nullable.is_match(h),
        &hs,
    );
}

#[test]
fn nested_counted_repeats_agree() {
    // A counter inside a counter: the inner count has to restart on every outer
    // iteration, including when the outer one backtracks and retries.
    let mut hs: Vec<String> = Vec::new();
    for outer in 0..5 {
        for inner in 0..5 {
            hs.push(format!("{}c", "ab".repeat(inner)).repeat(outer));
        }
    }
    hs.push(format!("{}c", "ab".repeat(20)).repeat(20));
    check_is_match(
        "nested",
        r"^(?:(?:ab){1,20}c){1,20}$",
        &|h| Nested.is_match(h),
        &hs,
    );
}

#[test]
fn greedy_and_lazy_counted_repeats_select_the_same_spans() {
    // Acceptance is identical for these two; only the chosen span differs. A
    // counter that dropped the greedy/lazy ordering would pass every test above
    // and fail here.
    let greedy = regex::Regex::new(r"(?:ab){2,40}")
        .expect("test fixture must compile or produce the expected match");
    let lazy = regex::Regex::new(r"(?:ab){2,40}?")
        .expect("test fixture must compile or produce the expected match");
    for n in 0..12 {
        let h = format!("x{}y", "ab".repeat(n));
        let ours_g = GreedyFind.find(&h).map(|m| (m.start(), m.end()));
        let ours_l = LazyFind.find(&h).map(|m| (m.start(), m.end()));
        assert_eq!(
            ours_g,
            greedy.find(&h).map(|m| (m.start(), m.end())),
            "greedy span disagreed on {h}"
        );
        assert_eq!(
            ours_l,
            lazy.find(&h).map(|m| (m.start(), m.end())),
            "lazy span disagreed on {h}"
        );
    }
    // And the two really are different, so the assertions above are not both
    // just checking the greedy answer.
    let h = format!("x{}y", "ab".repeat(6));
    assert_ne!(GreedyFind.find(&h), LazyFind.find(&h));
}
