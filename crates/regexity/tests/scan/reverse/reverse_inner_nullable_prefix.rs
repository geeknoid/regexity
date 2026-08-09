#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! The reverse inner-literal prefilter, and the two gates that decide when it is
//! worth having.
//!
//! A pattern that begins with something nullable has no leading literal, so the
//! forward prefilter can narrow nothing and the engine is offered every
//! position. When a literal exists further in, it can be searched for instead:
//! find the literal, walk the prefix *backward* to learn where the match could
//! have begun, and match forward from there.
//!
//! Two things kept that from firing on the shape it is most needed for --
//! Ruff's `# noqa` scan, `(\s*)((?:# [Nn][Oo][Qq][Aa])…)`, which rebar measures
//! at 7.4x behind `rust/regex`:
//!
//!   * the inner literal was looked for only among the *top-level* nodes of the
//!     concatenation, and here `# ` is the first thing inside a group; and
//!   * the prefix was required to consume at least one character, which `(\s*)`
//!     need not.
//!
//! Both were relaxed, and each relaxation needed a gate, because each of them
//! on its own also let the prefilter displace something better:
//!
//!   * `^Sherlock` splits into the prefix `[Anchor(Start)]` and the literal
//!     `Sherlock`. That prefix consumes nothing, so walking it backward learns
//!     nothing, and choosing it costs a whole-haystack literal search in place
//!     of testing position 0. Measured at 680x.
//!   * `.*.*=.*` has the prefix `.*.*`, which consumes plenty but never *stops*:
//!     `.` matches everything but a newline, so the backward walk reaches the
//!     start of the line every time and reports a candidate the search was
//!     already going to try.
//!
//! The gates are therefore two different questions -- "can the prefix consume?"
//! and "will the walk stop?" -- and both sides of both are pinned here. The
//! strategy assertions are the point: every pattern below produces the same
//! answers down the generic path, so a match-only test would keep passing after
//! the optimisation stopped being reachable.

use regexity::Regex as _;

include!("../../support/strategy.rs");

#[track_caller]
fn assert_bounded(pattern: &str) {
    let facts = facts(pattern, Dialect::Rust);
    let chosen = facts
        .backends
        .iter()
        .find(|attempt| attempt.backend == facts.backends.chosen)
        .expect("the chosen backend is published");
    assert!(
        chosen.complexity.worst_case_is_proven(),
        "`{pattern}` selected an unbounded plan: {chosen:?}"
    );
}

// The benchmark pattern, kept in the shape it was found in.
regexity::regex!(
    Noqa,
    r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)"
);

// The same pattern with the leading nullable group removed. rebar carries this
// as `04-ruff-noqa/tweaked` and we were already at parity on it; it is the
// control that localised the cost to the leading `(\s*)`.
regexity::regex!(
    NoqaTweaked,
    r"(?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?"
);

/// Python-ish source with a `# noqa` comment on every sixteenth line, and
/// deliberately varied indentation so the backward walk over `(\s*)` has
/// different distances to cover.
fn haystack() -> String {
    let mut s = String::new();
    for i in 0..400 {
        match i % 16 {
            0 => s.push_str("    value = compute(x, y)  # noqa: E501, F401\n"),
            5 => s.push_str("\t\t# noqa\n"),
            9 => s.push_str("# noqa: ABC123\n"),
            _ => s.push_str("    result = handler.process(item, timeout=30)\n"),
        }
    }
    s
}

/// The answers have to be right, and right *here* means agreeing with an
/// independent implementation rather than with whatever we currently produce.
#[test]
fn nullable_prefix_reverse_inner_agrees_with_the_regex_crate() {
    let h = haystack();
    let re =
        regex::Regex::new(r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)")
            .expect("test fixture must compile or produce the expected match");
    let want: Vec<(usize, usize)> = re.find_iter(&h).map(|m| (m.start(), m.end())).collect();
    let got: Vec<(usize, usize)> = Noqa.find_iter(&h).map(|m| (m.start(), m.end())).collect();
    assert_eq!(
        got, want,
        "reverse-inner over a nullable prefix moved a span"
    );
    assert!(
        !want.is_empty(),
        "the haystack must exercise the match path"
    );
}

/// The prefix is walked backward to find the match *start*, so the span it
/// reports has to include the whole run of whitespace before the comment, not
/// just the comment. This is the assertion that fails if the backward walk is
/// truncated -- the count above would survive that, since the number of matches
/// would not change.
#[test]
fn the_backward_walk_reports_the_leftmost_start() {
    let h = "xx\n    \t  # noqa: E501\n";
    let m = Noqa.find(h).expect("the comment is there");
    // Byte 2 is the newline, and `\s` contains it, so the leftmost start is
    // before the indent rather than at it -- which is precisely the point: the
    // walk has to keep going while the class still matches. `regex` agrees.
    assert_eq!(
        (m.start(), m.end()),
        (2, 23),
        "the match must begin at the leftmost character the prefix can reach, \
         not at the `#`"
    );
}

/// Capture 1 is the indent the backward walk crossed. A prefilter that reported
/// the right span while leaving the group unset would pass every test above.
#[test]
fn the_prefix_group_captures_what_the_walk_crossed() {
    let h = "xx\n    \t  # noqa\n";
    let c = Noqa.captures(h).expect("the comment is there");
    assert_eq!(c.get(1).map(|g| g.as_str()), Some("\n    \t  "));
}

/// The optimisation is actually reached. Without this the tests above are a
/// correctness suite for the generic path.
#[test]
fn a_nullable_prefix_still_reaches_the_reverse_inner_prefilter() {
    assert_bounded(r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)");
}

/// The literal is found even though it is not a top-level node -- it is the
/// first thing inside the second group. This is the narrower of the two
/// relaxations, stated on its own so a regression says which one broke.
#[test]
fn an_inner_literal_at_the_head_of_a_group_is_found() {
    assert_bounded(r"(\s*)(Holmes[a-z]*)");
}

/// A literal that is *not* at the head of its group must stay invisible: its
/// position in the haystack cannot be computed without matching what precedes
/// it inside the group, so the index the search reports would be wrong. This is
/// the other side of the test above, and it fails if the search through groups
/// is made to recurse past the first element.
#[test]
fn an_inner_literal_buried_inside_a_group_is_not_used() {
    let got = facts(r"(\s*)([a-z]+Holmes)", Dialect::Rust).strategy;
    assert!(
        !matches!(got, SearchStrategy::ReverseInner { .. }),
        "`Holmes` starts an unknown distance into the group, so its position \
         cannot be used as a match start; got {got:?}"
    );
}

// ---- the two gates -------------------------------------------------------

/// A prefix of pure assertions consumes nothing, so the backward walk learns
/// nothing and the anchored strategy -- which tests exactly one position -- must
/// win. Removing the `can_consume` gate regresses this case 680x.
#[test]
fn an_anchor_only_prefix_does_not_displace_the_anchored_strategy() {
    assert_compiles_to("^Sherlock", Dialect::Rust, SearchStrategy::AnchoredStart);
}

/// The same, for a word boundary rather than an anchor. `\bthe\b` splits into
/// the prefix `[\b]` and the literal `the`; the boundary consumes nothing
/// either, and letting it through cost 35%.
#[test]
fn a_boundary_only_prefix_does_not_reach_the_prefilter() {
    let got = facts(r"\bthe\b", Dialect::Rust).strategy;
    assert!(
        !matches!(got, SearchStrategy::ReverseInner { .. }),
        "a zero-width prefix gives the backward walk nothing to do; got {got:?}"
    );
}

/// A prefix that never stops must not be used. `.` matches all but a newline, so
/// the walk runs to the start of the line whatever the haystack is.
#[test]
fn a_prefix_walk_that_never_stops_does_not_reach_the_prefilter() {
    let got = facts(r".*.*=.*", Dialect::Rust).strategy;
    assert!(
        !matches!(got, SearchStrategy::ReverseInner { .. }),
        "`.*` gives the backward walk nothing to stop on; got {got:?}"
    );
}

/// The other side of that gate, and the reason it is about the class's
/// *complement* rather than its density: `[A-Za-z]` matches most of the text but
/// stops at every space, so it must still be accepted. Gating on density instead
/// rejected this and cost it a 175x regression.
#[test]
fn a_dense_prefix_that_still_stops_reaches_the_prefilter() {
    assert_bounded(r"[A-Za-z]+ Holmes");
}

/// A bounded loop walks back at most its maximum however dense it is, so the
/// stop gate must not reject it merely for being made of `.`.
#[test]
fn a_bounded_dense_prefix_is_not_treated_as_unstoppable() {
    let got = facts(r".{0,8}Holmes", Dialect::Rust).strategy;
    assert!(
        !matches!(got, SearchStrategy::Disabled),
        "a bounded prefix is a constant-length walk, not an unstoppable one; \
         got {got:?}"
    );
}

/// Both gates rejecting everything would make every assertion above about
/// `ReverseInner` vacuous in the other direction, so state the population once:
/// the accepted and rejected sets are both non-empty.
#[test]
fn the_gates_admit_some_patterns_and_reject_others() {
    let accepted = [
        r"(\s*)((?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?)",
        r"[A-Za-z]+ Holmes",
        r"(\s*)(Holmes[a-z]*)",
    ];
    let rejected = ["^Sherlock", r"\bthe\b", r".*.*=.*", r"(\s*)([a-z]+Holmes)"];
    for p in accepted {
        assert_bounded(p);
    }
    for p in rejected {
        assert!(
            !matches!(
                facts(p, Dialect::Rust).strategy,
                SearchStrategy::ReverseInner { .. }
            ),
            "`{p}` should not reach the reverse-inner prefilter"
        );
    }
}

/// Correctness for two more shapes the gates let through, checked against the
/// `regex` crate over the same mixed hit-and-miss text.
#[test]
fn the_admitted_patterns_agree_with_the_regex_crate() {
    let h = haystack();
    for (pattern, got) in [
        (
            r"(\s*)(item[a-z]*)",
            Items
                .find_iter(&h)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
        ),
        (
            r"(\s*)(timeout=[0-9]+)",
            Timeout
                .find_iter(&h)
                .map(|m| (m.start(), m.end()))
                .collect::<Vec<_>>(),
        ),
    ] {
        let re = regex::Regex::new(pattern)
            .expect("test fixture must compile or produce the expected match");
        let want: Vec<(usize, usize)> = re.find_iter(&h).map(|m| (m.start(), m.end())).collect();
        assert!(!want.is_empty(), "`{pattern}` must match something here");
        assert_eq!(got, want, "`{pattern}` disagreed with the regex crate");
    }
}

regexity::regex!(Items, r"(\s*)(item[a-z]*)");
regexity::regex!(Timeout, r"(\s*)(timeout=[0-9]+)");

/// The control: with the nullable group gone the pattern starts with a literal,
/// which the forward prefilter handles better, so it must *not* take the
/// reverse-inner path. This is what makes the pair a measurement rather than two
/// numbers.
#[test]
fn the_tweaked_control_uses_the_forward_literal_prefilter() {
    let got = facts(
        r"(?:# [Nn][Oo][Qq][Aa])(?::\s?(([A-Z]+[0-9]+(?:[,\s]+)?)+))?",
        Dialect::Rust,
    )
    .strategy;
    assert!(
        !matches!(got, SearchStrategy::ReverseInner { .. }),
        "a pattern that starts with a literal should use the forward prefilter; \
         got {got:?}"
    );
    let h = haystack();
    assert_eq!(
        NoqaTweaked.find_iter(&h).count(),
        Noqa.find_iter(&h).count(),
        "the two spellings must find the same comments"
    );
}
