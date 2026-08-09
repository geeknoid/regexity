#![allow(
    dead_code,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test/bench/example code"
)]
//! Pins the catastrophic-backtracking counterexample from COR1, and the
//! memoization that fixed it.
//!
//! `(?:a|aa)` repeated, against a run of `a` that cannot reach the trailing
//! `x`, used to cost exponential time: ~2.5x per two input characters, 1.3 s on
//! a 38-byte input and over twelve minutes on 200 bytes, while `regex` and
//! `fancy-regex` both answered in microseconds.
//!
//! Nothing in the default dialect is unusual about it -- no backreference, no
//! lookaround, no nested quantifier. It is a plain regular expression, and it
//! is the reason COR1's original premise ("the no-blowup property plausibly
//! already holds") was withdrawn: auto-atomicity only reaches ambiguity inside
//! a *loop*, and here `reduce` rewrites each `(?:a|aa)` into `a` followed by an
//! optional `a`, leaving a chain of ambiguous optionals with no loop to make
//! atomic.
//!
//! Failure memoization (F1 item 1) closed it. A long enough chain of ambiguity
//! points is now compiled with a `(memo point, position)` table, so a suffix
//! that already failed at a position is never re-explored. The same 200-byte
//! input now answers in well under a millisecond.
//!
//! Most of this file asserts *answers* rather than times, because wall-clock
//! thresholds are flaky under load and a test that fails at random teaches
//! people to ignore it. The one timing assertion below is written with several
//! orders of magnitude of headroom, so it can only fire if the exponential
//! genuinely comes back.

use std::time::{Duration, Instant};

use regexity::{Regex, regex};

include!("support/strategy.rs");

// Eight copies: enough that a regression in the reduction passes shows up in
// the answers, small enough to stay instant even with today's blowup.
regex!(
    AmbiguousChain,
    r"(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)x"
);

// The loop spelling of the same language. Auto-atomicity already handles this
// one; it is here so that a change which "fixes" the chain by breaking the
// loop cannot pass unnoticed.
regex!(AmbiguousLoop, r"(?:a|aa)+x");

#[test]
fn an_ambiguous_alternation_chain_still_answers_correctly() {
    // Eight slots, each taking one or two `a`s, so the run before `x` must be
    // at least 8. There is no upper bound: the search is unanchored, so a
    // longer run simply matches from a later offset. Expectations here were
    // cross-checked against the `regex` crate.
    assert!(
        !AmbiguousChain.is_match("aaaaaaax"),
        "7 a's cannot fill 8 slots"
    );
    assert!(AmbiguousChain.is_match("aaaaaaaax"), "8 a's, one per slot");
    assert!(
        AmbiguousChain.is_match("aaaaaaaaaaaaaaaax"),
        "16 a's, two per slot"
    );
    assert!(
        AmbiguousChain.is_match("aaaaaaaaaaaaaaaaax"),
        "17 a's matches from a later start; the search is unanchored"
    );

    // The failing case is the expensive one: no split of the run reaches `x`,
    // and the engine must exhaust every one of them from every start.
    assert!(!AmbiguousChain.is_match("aaaaaaaaaaaaaaaaaaaaaaaa"));
}

#[test]
fn the_loop_spelling_agrees_with_the_chain_where_they_overlap() {
    // Only from 8 up: below that the two genuinely differ, because the loop has
    // no minimum of eight iterations to satisfy.
    for n in 8..=16 {
        let haystack = format!("{}x", "a".repeat(n));
        assert_eq!(
            AmbiguousChain.is_match(&haystack),
            AmbiguousLoop.is_match(&haystack),
            "chain and loop disagree on {n} a's"
        );
    }
    assert!(
        AmbiguousLoop.is_match("aaaaaaax"),
        "the loop has no minimum"
    );
    assert!(!AmbiguousLoop.is_match("aaaaaaaaaaaaaaaaaaaaaaaa"));
}

// Sixteen copies, which is past the threshold at which a chain of ambiguity
// points is compiled with a memo table. The eight-copy chain above deliberately
// sits below it, so between them the two spellings cover both code paths.
regex!(
    MemoizedChain,
    r"(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)(?:a|aa)x"
);

/// Which of these carry a memo table is the claim the whole file rests on, and
/// the only evidence for it so far is wall-clock time -- which the file header
/// itself calls flaky, and which every one of these would satisfy anyway if the
/// exponential merely got slower rather than coming back. This reads the answer
/// off the compiler.
///
/// It also pins the `MEMO_THRESHOLD` boundary end to end. The eight- and
/// sixteen-copy chains are here to "cover both code paths"; nothing checked that
/// they still land on either side of the line, so moving the threshold to one or
/// to a thousand left the file green with both spellings on the same path.
#[test]
fn each_spelling_lands_on_the_code_path_its_comment_claims() {
    let chain = |n: usize| "(?:a|aa)".repeat(n) + "x";

    // The threshold counts ambiguity points in the pattern: eight is below it,
    // sixteen above.
    assert_memoized(&chain(8), Dialect::Pcre, false);
    assert_memoized(&chain(16), Dialect::Pcre, true);

    // Handled by auto-atomicity instead, which is why the loop spelling is here.
    assert_memoized(r"(?:a|aa)+x", Dialect::Pcre, false);

    // Ambiguity that repeats per iteration must either be memoized soundly or
    // routed to a backend with a published work bound.
    for pat in [
        r"^(\w+\s*)+$",
        r"^(?:a+b?)+c$",
        r"^(?:a*)*$",
        r"^(?:a*|b)*c$",
        r"^(a+)+$",
        r"[abc]+(b*?b+)(_)(?:c*_?b+?)",
    ] {
        let facts = facts(pat, Dialect::Pcre);
        let chosen = facts
            .backends
            .iter()
            .find(|attempt| attempt.backend == facts.backends.chosen)
            .expect("the chosen backend is published");
        assert!(
            facts.memoized || chosen.complexity.worst_case_is_proven(),
            "`{pat}` has neither sound memoization nor a published work bound: {chosen:?}"
        );
    }
}

/// The bounded repeat is fixed by *not unrolling*, so what it must not do is the
/// thing no answer can reveal. Sixty-four iterations emitted as a counter is a
/// handful of functions; unrolled it would be scores of them, and the timing
/// assertion beside it is the only thing standing in for that today.
#[test]
fn a_bound_past_the_unroll_limit_is_emitted_as_a_counter() {
    let facts = |n: u32| facts(&format!(r"^(?:abc){{1,{n}}}$"), Dialect::Pcre);

    // Just inside `MAX_UNROLL`: unrolled, so the emitted function count tracks
    // the bound.
    let small = facts(12).emitted_funcs;
    assert!(
        facts(11).emitted_funcs < small,
        "a bound inside the unroll limit should still cost more code as it grows"
    );

    // Past it: a counter, whose cost does not depend on the bound at all.
    let big = facts(64);
    assert!(!big.memoized, "the counter needs no memo table");
    assert_eq!(
        big.emitted_funcs,
        facts(1000).emitted_funcs,
        "a bound past `MAX_UNROLL` must cost the same however large it is"
    );
    assert!(
        big.emitted_funcs < small,
        "`{{1,64}}` emitted {} functions, more than `{{1,12}}`'s {small} -- it is          being unrolled, and the near-miss below is exponential again",
        big.emitted_funcs
    );
}

#[test]
fn memoization_does_not_change_the_answers() {
    // Sixteen slots, one or two `a`s each, so a run of at least 16 is needed and
    // there is no upper bound -- the search is unanchored. Cross-checked against
    // the eight-copy chain's documented behaviour.
    assert!(!MemoizedChain.is_match("a".repeat(15)), "no trailing x");
    assert!(
        !MemoizedChain.is_match(format!("{}x", "a".repeat(15))),
        "15 a's cannot fill 16 slots"
    );
    for n in 16..=40 {
        assert!(
            MemoizedChain.is_match(format!("{}x", "a".repeat(n))),
            "{n} a's followed by x should match"
        );
    }

    // Captures and match positions have to survive memoization too, not just the
    // yes/no answer.
    let h = format!("bb{}x!", "a".repeat(20));
    let m = MemoizedChain.find(&h).expect("should match");
    assert_eq!(m.start(), 2);
    assert_eq!(m.end(), h.len() - 1);
}

#[test]
fn the_failing_case_no_longer_explodes() {
    // The expensive shape: no split of the run reaches `x`, so every way of
    // spelling it has to be refuted, from every start position. Before
    // memoization this exact call took over twelve minutes; it now takes well
    // under a millisecond.
    //
    // Sizing the bound: memoized this call takes ~2 ms in a debug build, and
    // with the memo lookup stubbed out to always miss it takes ~4.4 s -- a factor
    // of about 1900. At 250 ms it sits two orders of magnitude above the working
    // case, so a loaded shared machine cannot trip it, and more than an order of
    // magnitude below the broken one, so a regression cannot slip past.
    let haystack = "a".repeat(200);
    let started = Instant::now();
    assert!(!MemoizedChain.is_match(&haystack));
    let elapsed = started.elapsed();
    assert!(
        elapsed.as_secs_f64() < 0.25,
        "refuting a 200-byte run took {elapsed:?}; the exponential is back"
    );
}

// A bounded general repeat past the unrolling limit. Unrolling emitted one
// optional layer per iteration, and each layer could be *skipped* and the loop
// then resumed at the next -- so the paths reaching a given layer were every
// subset of the iterations rather than every prefix, which is exponential. A
// near-miss is the case that pays the whole bill, because it has to refute all
// of them. This is emitted as a counter instead, which admits one path per
// count.
regex!(BoundedRepeat, r"^(?:abc){1,64}$");

#[test]
fn a_bounded_repeat_refutes_a_near_miss_without_exploding() {
    // Right up to the last byte, so every iteration count has to be tried.
    let near_miss = "abc".repeat(63) + "abd";
    let started = Instant::now();
    assert!(!BoundedRepeat.is_match(near_miss.as_str()));
    let elapsed = started.elapsed();

    // Sizing the bound as for the chain above: this call takes ~1 us, and
    // unrolled it did not finish in 50 minutes. Measured unrolled at smaller
    // bounds the growth is ~1.8x per unit: 4.2 us at 16, 48.6 us at 20, 523.6 us
    // at 24. 100 ms therefore sits far above the working case and far below
    // anything exponential -- an unrolled bound of 64 could not reach it.
    assert!(
        elapsed.as_secs_f64() < 0.1,
        "refuting a near-miss took {elapsed:?}; the bounded repeat is exponential again"
    );

    // The answers, so a "fix" that simply stopped matching cannot pass.
    assert!(BoundedRepeat.is_match("abc".repeat(64).as_str()));
    assert!(BoundedRepeat.is_match("abc"));
    assert!(!BoundedRepeat.is_match("abc".repeat(65).as_str()));
    assert!(!BoundedRepeat.is_match(""));
}

// An ambiguous *general* loop: a body that can match more than one width, so
// the loop can re-enter itself at more than one position after the same number
// of iterations. That is the ambiguity of the chain above, except that here it
// repeats once per iteration rather than once per copy in the pattern -- so its
// chain is as long as the input, and one of these is already fatal.
//
// The memo threshold counts ambiguity points in the *pattern*, which is the
// right count for a chain and the wrong one for a loop. These two patterns each
// have about one point, sat far below the threshold, and so were compiled with
// memoization switched off entirely.
regex!(WordRun, r"^(\w+\s*)+$");
regex!(AmbiguousBody, r"^(?:a+b?)+c$");

#[test]
fn an_ambiguous_general_loop_refutes_without_exploding() {
    // A run of word characters with no whitespace, so every way of cutting it
    // into `\w+` pieces reaches the same positions, followed by a byte that can
    // end neither piece nor line. Nothing matches, and every partition has to
    // be refuted.
    let word_run = format!("{}!", "a".repeat(30));
    let ambiguous_body = format!("{}d", "a".repeat(30));

    let started = Instant::now();
    assert!(!WordRun.is_match(&word_run));
    assert!(!AmbiguousBody.is_match(&ambiguous_body));
    let elapsed = started.elapsed();

    // Sizing the bound as for the cases above: memoized these two calls take
    // ~1 ms together in a debug build; with the loop's memo point removed they
    // took 20.8 s and 37.7 s respectively, a factor of about 50,000. 1 s sits
    // three orders of magnitude above the working case and well over an order
    // of magnitude below either broken one.
    assert!(
        elapsed.as_secs_f64() < 1.0,
        "refuting two 30-byte runs took {elapsed:?}; the exponential is back"
    );

    // Growth has to stay polynomial, not merely be fast at one length. An
    // exponential cannot survive another thirty characters; a polynomial
    // barely notices them.
    let longer = format!("{}!", "a".repeat(60));
    let started = Instant::now();
    assert!(!WordRun.is_match(&longer));
    assert!(
        started.elapsed().as_secs_f64() < 1.0,
        "growth is not polynomial"
    );

    // The answers, so a "fix" that simply stopped matching cannot pass.
    assert!(WordRun.is_match("hello world"));
    assert!(WordRun.is_match("a"));
    assert!(!WordRun.is_match("hello world!"));
    assert!(AmbiguousBody.is_match("aabc"));
    assert!(AmbiguousBody.is_match("ac"));
    assert!(!AmbiguousBody.is_match("abd"));
}

// The nullable-body case: a general loop whose body can match empty. These loops
// carry a progress slot recording where the current iteration began, and every
// vertex *inside* the body can answer differently depending on that value, so
// the body's interior is off limits to a table keyed on position alone.
//
// Re-entry is not. The loop's `star` function overwrites the progress slot
// before it reads anything, so its answer at a position does not depend on the
// incoming value, and memoizing it is sound. Without that, `^(?:a*)*$` was the
// textbook exponential: 40 us at n=14 rising to 1.36 s at n=26, about 2^n, which
// put us alongside Node/V8 (1.29 s) and Python (4.24 s) rather than Perl (11 us),
// whose super-linear cache is the same failure memoization we already had --
// just not reaching here.
regex!(NullableStar, r"^(?:a*)*$");
regex!(NullableAlt, r"^(?:a*|b)*c$");
regex!(NestedPlus, r"^(a+)+$");

#[test]
fn a_nullable_general_loop_refutes_without_exploding() {
    // A run of `a` followed by a byte that can neither be consumed by the body
    // nor satisfy the continuation, so every partition of the run -- and for a
    // nullable body there are exponentially many, since empty iterations may be
    // interleaved anywhere -- has to be refuted.
    let refuting = format!("{}X", "a".repeat(26));

    let started = Instant::now();
    assert!(!NullableStar.is_match(&refuting));
    assert!(!NullableAlt.is_match(&refuting));
    assert!(!NestedPlus.is_match(&refuting));
    let elapsed = started.elapsed();

    // Sizing the bound as for the cases above: memoized these three calls take
    // ~30 ms together in a debug build; with the re-entry memo point suppressed
    // for nullable bodies they took 104.6 s, a factor of about 3,000. 0.5 s in a
    // release build (where they take ~0.4 ms) sits three orders of magnitude
    // above the working case and well below the broken one.
    assert!(
        elapsed.as_secs_f64() < 0.5,
        "refuting three 26-byte runs took {elapsed:?}; the exponential is back"
    );

    // Growth has to stay polynomial, not merely be fast at one length. Doubling
    // the input squares an exponential and barely moves a polynomial.
    let longer = format!("{}X", "a".repeat(52));
    let started = Instant::now();
    assert!(!NullableStar.is_match(&longer));
    assert!(!NullableAlt.is_match(&longer));
    assert!(!NestedPlus.is_match(&longer));
    assert!(
        started.elapsed().as_secs_f64() < 0.5,
        "growth is not polynomial"
    );

    // The answers, so a "fix" that simply stopped matching cannot pass.
    assert!(NullableStar.is_match(""));
    assert!(NullableStar.is_match("aaaa"));
    assert!(!NullableStar.is_match("aaab"));
    assert!(NullableAlt.is_match("c"));
    assert!(NullableAlt.is_match("aabbaac"));
    assert!(!NullableAlt.is_match("aabbaa"));
    assert!(NestedPlus.is_match("aaaa"));
    assert!(!NestedPlus.is_match(""));

    // Captures have to survive re-entry memoization, not just the yes/no answer.
    let caps = NestedPlus.captures("aaaa").expect("should match");
    assert_eq!(caps.get(1).expect("group 1 participates").range(), 0..4);
}

// The polynomial cousin, from COR1. Each of these is a chain of *unbounded*
// ambiguous single loops: `[abc]+` and `b*?` can each give ground at any
// position, so the split between one and what follows is free everywhere it
// reaches. A point like that offers `O(n)` ways to carry on rather than a
// constant number, so `k` of them in sequence cost `O(n^k)`.
//
// That is the shape the memo threshold was blind to. Its "k points cost at most
// `2^k`" argument only holds while each point offers constantly many choices, so
// counting these against a threshold of twelve measured the wrong quantity --
// two of them already outrun it. Being polynomial rather than exponential is
// exactly why this survived a search framed around exponential blowup, and at
// `O(n^4)` it is fatal all the same.
regex!(PolynomialChain, r"[abc]+(b*?b+)(_)(?:c*_?b+?)");

#[test]
fn a_chain_of_unbounded_ambiguous_loops_refutes_without_exploding() {
    // A wall-clock budget would be the obvious assertion and is the wrong one:
    // it measures the machine and the build profile as much as the matcher. The
    // bound here used to be a bare `elapsed < 0.2`, sized in the comment from a
    // *release* measurement while `cargo test` builds in debug. On this machine
    // the debug call takes 180-260 ms, so eleven runs gave five passes and six
    // failures -- a coin toss on the merge gate, guarding a real regression.
    //
    // Growth has no such problem. Timing the same pattern on the same shape of
    // haystack at 40 bytes and then at 320 and 640 divides out every constant
    // factor -- profile, machine, contention -- and leaves the only quantity
    // this regression was ever about. Memoized the cost is near-linear, so 8x
    // and 16x; unmemoized it is quartic, so 4096x and 65536x. A ceiling of 128x
    // is an order of magnitude clear of both.
    const GROWTH_CAP: f64 = 128.0;
    // Below this a measurement is timer resolution rather than work, and a ratio
    // taken against noise is noise.
    const NOISE_FLOOR: Duration = Duration::from_micros(20);

    // The minimum of several runs: every error here is additive and one-sided,
    // so the fastest run is the least contaminated.
    fn refute(n: usize) -> Duration {
        // All `b`, so `[abc]+` and both `b` loops overlap completely and every
        // way of dividing the run has to be refuted; the `_` is never found. The
        // haystack shape matters more than its length here: the same pattern
        // over `"aaa..."` answers in microseconds either way, which is why the
        // search that found this had to vary haystacks and not just sizes.
        let haystack = "b".repeat(n);
        let mut best = Duration::MAX;
        for _ in 0..5 {
            let started = Instant::now();
            let matched = PolynomialChain.is_match(&haystack);
            let took = started.elapsed();
            assert!(!matched, "a {n}-byte run of `b` has no `_` to match");
            best = best.min(took);
        }
        best
    }

    let base = refute(40).max(NOISE_FLOOR).as_secs_f64();
    let long = refute(320).as_secs_f64();
    let longer = refute(640).as_secs_f64();

    assert!(
        long < base * GROWTH_CAP,
        "refuting 320 bytes cost {long:.6}s against {base:.6}s for 40, a factor \
         of {:.0}; the polynomial blowup is back",
        long / base
    );
    // Growth has to stay well under the quartic. Doubling the input multiplied
    // the unmemoized cost by 16; memoized it barely moves.
    assert!(
        longer < base * GROWTH_CAP,
        "refuting 640 bytes cost {longer:.6}s against {base:.6}s for 40, a \
         factor of {:.0}; growth is still quartic",
        longer / base
    );

    // The answers, so a "fix" that simply stopped matching cannot pass.
    assert!(PolynomialChain.is_match("abb_b"));
    assert!(PolynomialChain.is_match("cbbbb_bb"));
    // `b*?` is lazy but nullable, so one `b` satisfies `b*?b+`; these two fail
    // on the parts that are genuinely required.
    assert!(!PolynomialChain.is_match("abb"), "the `_` is required");
    assert!(
        !PolynomialChain.is_match("abb_"),
        "the trailing `b+?` is required"
    );
}

// A backreference used to switch memoization off for the whole pattern, on the
// grounds that the table is keyed on position alone and a backreference reads a
// capture slot. True of a point a live slot reaches -- and of no other. Here the
// body writes group 1 and only then reads it, so at the loop's re-entry the slot
// is dead, the position is the whole state again, and the point is sound.
//
// Unmemoized this was the worst case COR1's growth sweep ever found:
// exponential, 4.9 ms refuting 32 bytes and **395 s** refuting 64.
regex!(DeadSlotLoop, r"(?:([ab]+)\1)+c", dialect = Pcre);
// The same shape with the read *inside* the group rather than after it, which
// stays excluded: a capture's close writes `(start, pos)`, `start` comes from
// the open, and every vertex between them can be reached with the group having
// begun in more than one place.
regex!(LiveSlotRun, r"((?:a|aa)b*)\1c", dialect = Pcre);

#[test]
fn a_loop_that_rewrites_its_group_refutes_without_exploding() {
    let run = "ab".repeat(64);
    let started = Instant::now();
    assert!(!DeadSlotLoop.is_match(&run));
    let elapsed = started.elapsed();

    // Sizing the bound as for the cases above: memoized this call takes ~1 ms in
    // a debug build, against 395 s for 64 bytes before the liveness pass -- and
    // this run is 128. Five seconds is three orders of magnitude above the
    // working case and two below the broken one at half the length.
    assert!(
        elapsed.as_secs_f64() < 5.0,
        "refuting a 128-byte run took {elapsed:?}; the exponential is back"
    );
}

#[test]
fn memoizing_around_a_backreference_keeps_the_answers() {
    // Verified against Python's engine, which is leftmost-first and so agrees
    // on captures as well as on extents.
    for (haystack, want) in [
        ("aac", Some((0, 3, "a"))),
        ("ababc", Some((0, 5, "ab"))),
        ("aabbc", Some((0, 5, "b"))),
        ("aabbaabbc", Some((0, 9, "aabb"))),
        ("abababab", None),
        ("ababa", None),
        ("c", None),
    ] {
        let got = DeadSlotLoop.captures(haystack).map(|c| {
            let whole = c.get(0).unwrap();
            (
                whole.start(),
                whole.end(),
                c.get(1).unwrap().as_str().to_owned(),
            )
        });
        let want = want.map(|(s, e, g): (usize, usize, &str)| (s, e, g.to_owned()));
        assert_eq!(got, want, "`(?:([ab]+)\\1)+c` on {haystack:?}");
    }

    for (haystack, want) in [
        ("aac", Some((0, 3, "a"))),
        ("aabaabc", Some((0, 7, "aab"))),
        ("aabbaabbc", Some((0, 9, "aabb"))),
        ("aaaac", Some((0, 5, "aa"))),
        ("ab", None),
    ] {
        let got = LiveSlotRun.captures(haystack).map(|c| {
            let whole = c.get(0).unwrap();
            (
                whole.start(),
                whole.end(),
                c.get(1).unwrap().as_str().to_owned(),
            )
        });
        let want = want.map(|(s, e, g): (usize, usize, &str)| (s, e, g.to_owned()));
        assert_eq!(got, want, "`((?:a|aa)b*)\\1c` on {haystack:?}");
    }
}
