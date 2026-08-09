//! A general loop whose body branches must give the same answers when an
//! explicit frame stack drives it as when recursion did.
//!
//! The driver in `emit::emitter::loops::emit_frame_stack_general_loop` replaces
//! the native stack with a `(position, next answer)` stack, and names an answer
//! by re-running the body with a counter that refuses the first `k` it is
//! offered. Two things can go wrong that a depth test cannot see: the answers
//! can come back in the wrong order, and the walk back can resume an iteration
//! at the wrong one.
//!
//! Both are order defects, and order defects hide from hand-written
//! expectations — the cases that discriminate are not the ones that look
//! interesting. So the assertions here are differential against the `regex`
//! crate over every string in a small alphabet up to a length that covers
//! several iterations, which is what actually catches them.

#![allow(clippy::unwrap_used, reason = "the oracle patterns here are literals")]

use regexity::{Regex, regex};

regex!(Amb, r"^(?:ab|abc)+$");
regex!(AmbLazy, r"^(?:ab|abc)+?$");
regex!(AmbTail, r"(?:ab|abc)+c");
regex!(AmbLazyTail, r"(?:ab|abc)+?c");
regex!(AmbLazyMin, r"(?:ab|abc){2,}?c");
regex!(AmbLazyOpen, r"x(?:ab|abc)+?c?");
regex!(AmbMin, r"^(?:ab|abc){2,}$");
regex!(AmbBounded, r"^(?:ab|abc){2,4}$");
regex!(Three, r"^(?:a|ab|abc)+$");
regex!(Optional, r"^(?:ab?c?)+$");
regex!(Fib, r"^(?:a|aa)+$");

/// Every string over `{a, b, c}` up to `n` characters, shortest first.
fn haystacks(n: u32) -> impl Iterator<Item = String> {
    (0..=n).flat_map(|len| {
        (0..3u32.pow(len)).map(move |mut bits| {
            (0..len)
                .map(|_| {
                    let c = b"abc"[(bits % 3) as usize] as char;
                    bits /= 3;
                    c
                })
                .collect()
        })
    })
}

fn check(pattern: &str, ours: &dyn Fn(&str) -> Option<(usize, usize)>, n: u32) {
    check_with(pattern, ours, n, &|h| h.to_string());
}

/// As [`check`], but with the haystack the oracle is given built from the
/// enumerated string rather than being it, for patterns that need a prefix.
fn check_with(
    pattern: &str,
    ours: &dyn Fn(&str) -> Option<(usize, usize)>,
    n: u32,
    hay: &dyn Fn(&str) -> String,
) {
    let theirs = regex::Regex::new(pattern).unwrap();
    for h in haystacks(n) {
        let subject = hay(&h);
        let want = theirs.find(&subject).map(|m| (m.start(), m.end()));
        assert_eq!(ours(&h), want, "`{pattern}` on {subject:?}");
    }
}

#[test]
fn a_branching_body_gives_the_same_extents_as_the_oracle() {
    // `(?:ab|abc)` reduces to `abc?`, so the body is one concatenation with two
    // answers rather than an alternation with two branches -- which is exactly
    // why the driver enumerates answers instead of indexing branches.
    check(
        r"^(?:ab|abc)+$",
        &|h| Amb.find(h).map(|m| (m.start(), m.end())),
        8,
    );
    check(
        r"^(?:ab|abc)+?$",
        &|h| AmbLazy.find(h).map(|m| (m.start(), m.end())),
        8,
    );
    check(
        r"(?:ab|abc)+c",
        &|h| AmbTail.find(h).map(|m| (m.start(), m.end())),
        8,
    );
    // Unanchored *and* lazy: an anchored lazy loop has to consume the whole
    // haystack either way, so it cannot tell greedy order from lazy order, and a
    // driver that offered the continuation in the wrong place would pass.
    check(
        r"(?:ab|abc)+?c",
        &|h| AmbLazyTail.find(h).map(|m| (m.start(), m.end())),
        8,
    );
    check(
        r"(?:ab|abc){2,}?c",
        &|h| AmbLazyMin.find(h).map(|m| (m.start(), m.end())),
        8,
    );
    // And a continuation that can succeed at more than one place, which is the
    // only way the extent moves when the body carries no capture: with a
    // continuation that pins the end, lazy and greedy reach the same answer by
    // different routes and `find` cannot tell them apart.
    check_with(
        r"x(?:ab|abc)+?c?",
        &|h| {
            AmbLazyOpen
                .find(&format!("x{h}"))
                .map(|m| (m.start(), m.end()))
        },
        8,
        &|h| format!("x{h}"),
    );
}

#[test]
fn a_branching_body_respects_its_bounds() {
    check(
        r"^(?:ab|abc){2,}$",
        &|h| AmbMin.find(h).map(|m| (m.start(), m.end())),
        8,
    );
    check(
        r"^(?:ab|abc){2,4}$",
        &|h| AmbBounded.find(h).map(|m| (m.start(), m.end())),
        9,
    );
}

#[test]
fn a_body_with_more_than_two_answers_orders_them_correctly() {
    // Three answers at a position is the smallest case where "resume at the
    // next one" and "resume at the last one" are different mistakes.
    check(
        r"^(?:a|ab|abc)+$",
        &|h| Three.find(h).map(|m| (m.start(), m.end())),
        8,
    );
    check(
        r"^(?:ab?c?)+$",
        &|h| Optional.find(h).map(|m| (m.start(), m.end())),
        8,
    );
}

/// The driver re-explores exactly as eagerly as the recursion it replaced, so it
/// needs the same memoized re-entry — and without it this is `O(fib(n))`.
///
/// `(?:a|aa)` matches one or two characters, so the ways of dividing a run of
/// `a` are the Fibonacci numbers; a run that cannot match forces every one of
/// them to be tried. Memoizing arrival at a position collapses that to one unit
/// of work per position. 64 characters is around 10^13 divisions and under a
/// millisecond of memoized work, so the two outcomes are not close enough to
/// be confused for machine noise.
#[test]
fn a_branching_body_still_refutes_in_linear_time() {
    let mut h = "a".repeat(64);
    h.push('b');
    assert!(!Fib.is_match(&h));
    assert!(Fib.is_match("a".repeat(64).as_str()));
}
