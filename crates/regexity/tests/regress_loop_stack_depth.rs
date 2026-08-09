//! A general loop must not turn haystack length into native stack depth.
//!
//! Every emitted function calls its continuation, so a loop that recurses once
//! per iteration is as deep as the haystack is long. `^(?:abc)+$` did not
//! degrade on a large input, it **aborted the process**: a stack overflow raises
//! `SIGABRT`, which no `catch_unwind` and no test harness can intercept, so the
//! failure mode was the whole binary dying rather than one test failing.
//!
//! A body with no choice point has no second answer to offer, so nothing needs
//! its frame kept alive, and the loop can iterate. These tests pin both halves:
//! that the qualifying shapes survive an input far past the old ceiling, and
//! that they still produce the same answers as the recursive form they replaced
//! — the walk back through a greedy loop's iterations is the part that is easy
//! to get subtly wrong.
//!
//! A regression here aborts rather than failing cleanly. That is inherent to
//! what is being tested and is still the signal: an aborted run is a failed run.

use regexity::{Regex, regex};

/// The haystack length that reliably overflowed before the loop became
/// iterative — a debug build died somewhere above 300 KB.
const DEEP: usize = 1 << 20;

regex!(Plus, r"^(?:abc)+$");
regex!(Lazy, r"^(?:abc)+?$");
regex!(Captured, r"^((?:abc)+)$");
regex!(CaptureInBody, r"^(?:(abc))+$");
regex!(Unwind, r"^(?:ab)+ab$");
regex!(MinThree, r"^(?:abc){3,}$");
regex!(Wide, "^(?:\u{263A}\u{263A})+$");
regex!(Behind, r"(?<=(?:abc)+)x$", dialect = DotNet);
regex!(Alt, r"^(?:ab|abc)+$");
regex!(AltLazy, r"^(?:ab|abc)+?$");
regex!(Disjoint, r"^(?:ab|cd)+$");
regex!(DisjointUnwind, r"^(?:ab|cd)+cd$");
regex!(DisjointBehind, r"(?<=(?:ab|cd)+)x$", dialect = DotNet);
regex!(RaggedDisjoint, r"^(?:a|bb)+$");
// The counted general loop, whose `rep` calls the body which calls `rep`. A
// *pattern* reaches the depth limit here rather than a haystack: the repeat
// count is written by the author, and `(?:abc){1,100000}` aborted with nothing
// unusual on the input side at all.
regex!(Counted, r"^(?:abc){1,1000000}$");
regex!(CountedLazy, r"^(?:abc){1,1000000}?$");
regex!(CountedExact, r"^(?:abc){300000}$");
regex!(CountedUnwind, r"^(?:ab){1,1000000}ab$");
// Forward-disjoint but backward-overlapping: `ab` and `b` have different first
// characters and the same last one. Lazy, so the greedy path's fixed-width
// requirement does not mask a wrong answer about the edge.
regex!(BackwardRagged, r"(?<=(?:ab|b)+?)x$", dialect = DotNet);
// The same raggedness where the *second* branch is the one that lets the
// continuation succeed: `ab` matches first and leaves no room for the leading
// `aa`, so the loop has to be able to offer `b` instead.
regex!(
    BackwardRaggedGiveBack,
    r"(?<=aa(?:ab|b)+?)x",
    dialect = DotNet
);

// The control: an *unqualifying* shape, kept alongside so a change that
// accidentally routed everything through the iterative driver would show up as
// this test's behaviour changing rather than as silence. `ab` and `ac` share
// their first character, so the haystack does not pick the branch and re-entry
// really does have a second answer to offer.
regex!(Control, r"^(?:ab|ac)+$");

// An ambiguous body that is nonetheless the *last* thing in the pattern. There
// is no continuation to fail, so no reachable answer ever needs an iteration
// given back, and the loop can be made atomic on that ground alone -- which in
// turn makes it eligible for the iterative driver. `x(?:a|aa)+` is `Control`'s
// shape with the trailing anchor removed, so the pair brackets exactly what the
// ending case buys.
regex!(EndingAmbiguous, r"x(?:a|aa)+");
regex!(EndingAmbiguousStar, r"x(?:a|aa)*");
regex!(EndingCaptured, r"x(a+)+");

fn deep_haystack(unit: &str) -> String {
    unit.repeat(DEEP / unit.len())
}

#[test]
fn a_greedy_general_loop_survives_a_deep_haystack() {
    let s = deep_haystack("abc");
    assert!(Plus.is_match(&s));
}

#[test]
fn a_lazy_general_loop_survives_a_deep_haystack() {
    let s = deep_haystack("abc");
    assert!(Lazy.is_match(&s));
}

#[test]
fn a_loop_under_a_capture_survives_a_deep_haystack() {
    let s = deep_haystack("abc");
    let caps = Captured.captures(&s).expect("the whole haystack matches");
    assert_eq!(caps.get(1).map(|m| m.range()), Some(0..s.len()));
}

#[test]
fn a_minimum_count_survives_a_deep_haystack() {
    // The forced iterations run in a counted loop rather than as unrolled
    // copies, so the minimum costs nothing in depth either.
    let s = deep_haystack("abc");
    assert!(MinThree.is_match(&s));
}

#[test]
fn a_multibyte_body_survives_a_deep_haystack() {
    // The walk back subtracts the body's width in *bytes*; a three-byte
    // character catches a width computed in characters.
    let s = "\u{263A}".repeat(2 * (DEEP / 6));
    assert!(Wide.is_match(&s));
}

#[test]
fn a_backward_loop_survives_a_deep_haystack() {
    // Matching backwards, giving an iteration back moves the position the other
    // way, which is the one place the two directions do not share code.
    let mut s = deep_haystack("abc");
    s.push('x');
    assert!(Behind.is_match(&s));
}

#[test]
fn a_greedy_loop_gives_back_iterations_until_the_tail_fits() {
    // The loop swallows all three `ab`s, fails to find the trailing `ab`, and
    // has to unwind exactly one iteration. If the unwind arithmetic were wrong
    // this is where it shows.
    assert!(Unwind.is_match("ababab"));
    assert!(Unwind.is_match("abab"));
    assert!(!Unwind.is_match("ab"));
    assert!(!Unwind.is_match("ababa"));
}

#[test]
fn giving_back_iterations_still_finds_a_match_deep_in_the_haystack() {
    let mut s = "ab".repeat(DEEP / 2);
    s.push('c');
    assert!(!Unwind.is_match(&s));
    assert!(Unwind.is_match("ab".repeat(DEEP / 2).as_str()));
}

#[test]
fn the_iterative_and_recursive_forms_agree() {
    // Same language, one driven by iteration and one still by recursion,
    // checked over inputs short enough for both.
    for n in 0..40usize {
        let s = "abc".repeat(n);
        assert_eq!(Plus.is_match(&s), n >= 1, "greedy at {n}");
        assert_eq!(Lazy.is_match(&s), n >= 1, "lazy at {n}");
        assert_eq!(MinThree.is_match(&s), n >= 3, "counted at {n}");
        assert_eq!(
            CaptureInBody.is_match(&s),
            n >= 1,
            "capture in body at {n} (still recursive)"
        );
    }
}

#[test]
fn a_capture_inside_the_body_still_reports_the_last_iteration() {
    // This shape does not qualify for the iterative driver precisely because
    // the walk back would have to restore the group; the recursive form must
    // keep behaving as it did.
    let caps = CaptureInBody
        .captures("abcabcabc")
        .expect("three iterations match");
    assert_eq!(caps.get(1).map(|m| m.range()), Some(6..9));
}

#[test]
fn control_a_body_with_a_choice_point_is_unaffected() {
    // `(?:ab|ac)` can answer differently on re-entry, so it keeps the recursive
    // driver. Short inputs only: this is the shape that still has the depth
    // limit, which is what remains of the defect.
    assert!(Control.is_match("abac"));
    assert!(Control.is_match("acab"));
    assert!(!Control.is_match("abad"));
    assert!(!Control.is_match("a"));

    assert!(Alt.is_match("ababc"));
    assert!(Alt.is_match("abcab"));
    assert!(!Alt.is_match("abca"));
}

#[test]
fn a_disjoint_alternation_body_survives_a_deep_haystack() {
    // No two branches of `(?:ab|cd)` can match at the same position, so the
    // haystack picks the branch and re-entry has nothing left to try — the body
    // has no choice point despite being an alternation.
    let s = "abcd".repeat(DEEP / 4);
    assert!(Disjoint.is_match(&s));
}

#[test]
fn a_deep_backward_extension_retries_past_the_initial_step_limit() {
    // Lookbehind is a non-regular CPS extension, so its iterative loop avoids
    // native stack growth. Exhausting the initial work budget must retry from
    // clean state rather than panic or report a false negative.
    let mut s = "abcd".repeat(DEEP / 4);
    s.push('x');
    assert!(DisjointBehind.is_match(&s));
}

#[test]
fn a_disjoint_alternation_gives_back_iterations_correctly() {
    // The walk back subtracts one body width per iteration; with an alternation
    // body that width has to hold for every branch.
    assert!(DisjointUnwind.is_match("abcd"));
    assert!(DisjointUnwind.is_match("cdcd"));
    assert!(DisjointUnwind.is_match("abababcd"));
    assert!(!DisjointUnwind.is_match("cd"));
    assert!(!DisjointUnwind.is_match("abab"));

    for n in 0..40usize {
        let s = "cd".repeat(n);
        assert_eq!(Disjoint.is_match(&s), n >= 1, "disjoint alternation at {n}");
        assert_eq!(
            DisjointUnwind.is_match(&s),
            n >= 2,
            "disjoint unwind at {n}"
        );
    }
}

#[test]
fn a_backward_loop_judges_disjointness_on_the_edge_it_reads_first() {
    // Going backwards both branches are tried against the same end position and
    // both can succeed, so the body really does have a second answer. Judging
    // this alternation on its *first* characters would call it exclusive and
    // hand it to a driver that cannot offer that second answer.
    assert!(BackwardRagged.is_match("abx"));
    assert!(BackwardRagged.is_match("bx"));
    assert!(BackwardRagged.is_match("abbx"));
    assert!(!BackwardRagged.is_match("x"));
    assert!(!BackwardRagged.is_match("ax"));

    // Judging on the first characters makes this one lose a match outright.
    assert!(BackwardRaggedGiveBack.is_match("aabx"));
    assert!(BackwardRaggedGiveBack.is_match("aaabx"));
    assert!(!BackwardRaggedGiveBack.is_match("abx"));
}

#[test]
fn a_counted_general_loop_survives_a_deep_haystack() {
    // A finite `max` differs from an unbounded one only in stopping the extend
    // phase at the count, so it qualifies for the iterative driver on exactly
    // the same conditions -- and before it did, this aborted.
    let s = deep_haystack("abc");
    assert!(Counted.is_match(&s));
    assert!(CountedLazy.is_match(&s));
    assert!(CountedExact.is_match("abc".repeat(300_000).as_str()));
}

#[test]
fn a_counted_loop_still_respects_its_bounds() {
    // The iterative form has to stop at `max` without the counter the recursive
    // form kept in a scratch slot; a driver that ignored the bound would still
    // pass every test above.
    for n in 0..40usize {
        let s = "abc".repeat(n);
        assert_eq!(Counted.is_match(&s), n >= 1, "greedy at {n}");
        assert_eq!(CountedLazy.is_match(&s), n >= 1, "lazy at {n}");
        assert!(!CountedExact.is_match(&s), "exact 300000 at {n}");
    }
    assert!(!Counted.is_match("abcab"));
    assert!(!CountedExact.is_match("abc".repeat(299_999).as_str()));

    // And it has to give iterations back, which is the walk back with a count.
    assert!(CountedUnwind.is_match("abab"));
    assert!(CountedUnwind.is_match("ababab"));
    assert!(!CountedUnwind.is_match("ab"));
}

/// A bound small enough to be *reached*, so that the extend phase's `count < max`
/// is exercised rather than merely present.
///
/// The bound also has to be large enough to reach the counted driver at all:
/// `max - min` at or under `MAX_UNROLL` (12) is unrolled into optional copies,
/// which have their own stopping rule, so a `{1,3}` test would pass with the cap
/// deleted. 20 is past the limit and still small enough for a haystack to
/// exhaust.
#[test]
fn a_small_counted_bound_stops_the_loop_where_it_should() {
    regex!(Twenty, r"^(?:ab){1,20}$");
    regex!(TwentyLazy, r"^(?:ab){1,20}?$");
    regex!(TwentyTail, r"(?:ab){1,20}c");
    for n in 0..25usize {
        assert_eq!(
            Twenty.is_match("ab".repeat(n)),
            (1..=20).contains(&n),
            "greedy at {n}"
        );
        assert_eq!(
            TwentyLazy.is_match("ab".repeat(n)),
            (1..=20).contains(&n),
            "lazy at {n}"
        );
    }
    // Twenty-five `ab`s then `c`. An unbounded loop matches the whole string
    // from offset 0; capped at twenty it cannot reach the `c` from there, or
    // from any start before the sixth `ab`, so the leftmost match begins at
    // offset 10 and runs to the end.
    let hay = "ab".repeat(25) + "c";
    let m = TwentyTail.find(&hay).expect("a match");
    assert_eq!(m.start(), 10);
    assert_eq!(m.end(), hay.len());
}

#[test]
fn a_ragged_disjoint_alternation_still_answers_correctly() {
    // Disjoint branches of *different* widths: the body has no choice point, so
    // nothing needs its frame, but the greedy walk back cannot compute where an
    // iteration began and reads it off a trail instead. The answers are what
    // that arithmetic used to produce.
    assert!(RaggedDisjoint.is_match("abba"));
    assert!(RaggedDisjoint.is_match("aaaa"));
    assert!(!RaggedDisjoint.is_match("abc"));
    assert!(!RaggedDisjoint.is_match("b"));
    // The walk back has to be exercised, not merely present: `bb` swallows the
    // pair, the trailing `a` finds nothing, and the loop has to hand back an
    // iteration whose width is not the one before it.
    assert!(RaggedDisjoint.is_match("bbabba"));
    assert!(RaggedDisjoint.is_match("bb"));
    assert!(!RaggedDisjoint.is_match("bbb"));
    assert!(!RaggedDisjoint.is_match(""));
    for n in 1..40usize {
        // Every non-empty string over {a, bb} matches and nothing else does;
        // `b` at an odd count is the nothing-else. The loop starts at one
        // because the empty string is not in the language: `+` needs an
        // iteration.
        let s = "bb".repeat(n) + &"a".repeat(n);
        assert!(RaggedDisjoint.is_match(&s), "at {n}");
        assert!(!RaggedDisjoint.is_match(&(s + "b")), "odd b at {n}");
    }
}

// The shape this costs something to fix, kept next to the tests that pin the
// fix. `(?:[a-z]+ )+` is `loop/nested` in `benches/features.rs` -- an ordinary
// word-run pattern, not a constructed one -- and it aborted the process on
// prose a megabyte long.
regex!(WordRuns, r"(?:[a-z]+ )+");
regex!(RaggedTail, r"^(?:a|bb)+a$");
regex!(RaggedUnanchored, r"(?:a|bb)+ba");
regex!(RaggedBounded, r"^(?:a|bb){2,4}$");

#[test]
fn a_ragged_walk_back_lands_on_the_right_boundaries() {
    // `a_ragged_disjoint_alternation_still_answers_correctly` exercises the walk
    // back but cannot see *where* it lands: under `^...$` a wrong boundary fails
    // the continuation just as a right one does when there is no match, and when
    // there is one the loop never gives anything back. These shapes need the
    // continuation to succeed at a position the loop had to hand back to reach,
    // so a trail holding the wrong end of an iteration changes the answer.
    //
    // Checked against the `regex` crate over every string in {a, b}* up to
    // length 12 rather than against hand-written expectations, because the ones
    // that discriminate are not the ones that look interesting.
    let ragged_tail = |h: &str| RaggedTail.is_match(h);
    let ragged_unanchored = |h: &str| RaggedUnanchored.is_match(h);
    let ragged_bounded = |h: &str| RaggedBounded.is_match(h);
    let ragged_plain = |h: &str| RaggedDisjoint.is_match(h);
    for (ours, pat) in [
        (&ragged_tail as &dyn Fn(&str) -> bool, r"^(?:a|bb)+a$"),
        (&ragged_unanchored, r"(?:a|bb)+ba"),
        (&ragged_bounded, r"^(?:a|bb){2,4}$"),
        (&ragged_plain, r"^(?:a|bb)+$"),
    ] {
        let theirs = regex::Regex::new(pat).expect("the oracle pattern is valid");
        for n in 0..=12u32 {
            for bits in 0..(1u32 << n) {
                let h: String = (0..n)
                    .map(|i| if bits >> i & 1 == 0 { 'a' } else { 'b' })
                    .collect();
                assert_eq!(ours(&h), theirs.is_match(&h), "`{pat}` on {h:?}");
            }
        }
    }
}

#[test]
fn an_ordinary_word_run_pattern_survives_a_deep_haystack() {
    let s = "word ".repeat(DEEP / 5);
    let m = WordRuns.find(&s).expect("the whole haystack matches");
    assert_eq!((m.start(), m.end()), (0, s.len()));
    // And the form that has to walk back: without a trailing space the last
    // word cannot close an iteration, so the loop stops one word short.
    let mut ragged = s.clone();
    ragged.push_str("tail");
    let m = WordRuns.find(&ragged).expect("a match");
    assert_eq!((m.start(), m.end()), (0, s.len()));
}

#[test]
fn a_ragged_disjoint_alternation_survives_a_deep_haystack() {
    // Same shape, past the depth that aborted the process before the walk back
    // could be driven from a trail. The mixed haystack is the point: a run of
    // `a` alone would be fixed-width in practice and take the arithmetic path's
    // arguments with it.
    let s = "abb".repeat(DEEP / 3);
    assert!(RaggedDisjoint.is_match(&s));
    // And the failing form, which walks all the way back before giving up --
    // the trail is popped `DEEP/3` times rather than merely filled.
    let mut nope = s;
    nope.push('b');
    assert!(!RaggedDisjoint.is_match(&nope));
}

/// The shape this file was opened for: `ab` and `abc` share their first two
/// characters, so the haystack cannot pick between them and every iteration owes
/// the loop a second answer. This aborted the process — `fatal runtime error:
/// stack overflow`, a `SIGABRT` no `catch_unwind` could intercept — until the
/// frame stack replaced the native one.
///
/// It ran as a child process for as long as that was true, because a test that
/// aborts takes the whole binary with it. It is an ordinary test now, and that
/// it can be one is the point.
#[test]
fn an_ambiguously_branching_body_survives_a_deep_haystack() {
    let s = deep_haystack("abc");
    // Asserted, not merely evaluated: surviving must not come to mean the loop
    // quietly stopped matching.
    assert!(Alt.is_match(&s), "the whole haystack is `abc` repeated");
    // The lazy form drives the same stack in the other order, and the anchored
    // tail is what makes both of them need it: with nothing after the loop the
    // reduce pass makes it atomic and neither driver is reached.
    assert!(AltLazy.is_match(&s), "the whole haystack is `abc` repeated");
}

/// The same body with the loop *failing*, which is the path that has to walk the
/// whole frame stack back rather than merely fill it.
#[test]
fn an_ambiguously_branching_body_refutes_at_depth() {
    let mut s = deep_haystack("abc");
    s.push('z');
    assert!(!Alt.is_match(&s));
}

#[test]
fn an_ambiguous_loop_at_the_end_of_a_pattern_survives_a_deep_haystack() {
    // Nothing follows, so nothing can reject an iteration count, so the body's
    // second answers are unreachable and the loop is atomic. Before that was
    // recognised, this aborted the process.
    let mut s = String::from("x");
    s.push_str(&"a".repeat(DEEP));
    assert!(EndingAmbiguous.is_match(&s));
    assert!(EndingAmbiguousStar.is_match(&s));
    assert!(EndingCaptured.is_match(&s));
}

#[test]
fn an_ambiguous_loop_at_the_end_still_answers_correctly() {
    // Made atomic, the loop no longer offers a second answer -- so if the
    // ending argument were wrong these are the extents that would move.
    for (h, want) in [
        ("xaaa", Some((0, 4))),
        ("bxaab", Some((1, 4))),
        ("xa", Some((0, 2))),
        ("x", None),
        ("ax", None),
    ] {
        assert_eq!(
            EndingAmbiguous.find(h).map(|m| (m.start(), m.end())),
            want,
            "`x(?:a|aa)+` on {h:?}"
        );
    }
    for (h, want) in [("xaaa", Some((0, 4))), ("xa", Some((0, 2)))] {
        let caps = EndingCaptured.captures(h).expect("a match");
        assert_eq!(
            caps.get(0).map(|m| (m.start(), m.end())),
            want,
            "`x(a+)+` on {h:?}"
        );
    }
    // The star form matches the bare `x` with zero iterations.
    assert_eq!(
        EndingAmbiguousStar.find("x").map(|m| (m.start(), m.end())),
        Some((0, 1))
    );
}
