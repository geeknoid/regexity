#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! `reduce` factors a literal shared by the end of every alternation branch out
//! of the alternation: `[0-9]+ing|[A-Z]+ing` becomes `(?:[0-9]+|[A-Z]+)ing`.
//!
//! The rewrite exists for the prefilter, not for the bytes it saves.
//! `detect_reverse_inner` only inspects a `Concatenate` root, so an alternation
//! root never reaches it and a pattern whose every branch requires the same
//! literal used to get no literal prefilter at all -- `next_start` scanned for
//! the union of the branches' first bytes instead. Factoring makes the root a
//! concatenation ending in that literal, so `next_start` becomes a `memmem`
//! skip-scan.
//!
//! A rewrite that moves nodes across an alternation boundary can change which
//! branch wins and where capture groups land, and both would be *silent* wrong
//! answers, so every case here is checked against the `regex` crate for the
//! match span and for every capture group, not merely for `is_match`.

use regexity::{Captures, Regex, regex};

include!("../../support/strategy.rs");

#[track_caller]
fn agree(ours: Option<&Captures<'_>>, pat: &str, haystack: &str) {
    let theirs =
        regex::Regex::new(pat).expect("test fixture must compile or produce the expected match");
    let theirs = theirs.captures(haystack);
    match (ours, &theirs) {
        (None, None) => {}
        (Some(o), Some(t)) => {
            assert_eq!(
                (
                    o.get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .start(),
                    o.get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .end()
                ),
                (
                    t.get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .start(),
                    t.get(0)
                        .expect("test fixture must compile or produce the expected match")
                        .end()
                ),
                "span for `{pat}` on {haystack:?}"
            );
            assert_eq!(o.len(), t.len(), "group count for `{pat}`");
            for i in 0..o.len() {
                assert_eq!(
                    o.get(i).map(|m| (m.start(), m.end())),
                    t.get(i).map(|m| (m.start(), m.end())),
                    "group {i} of `{pat}` on {haystack:?}"
                );
            }
        }
        _ => panic!(
            "`{pat}` on {haystack:?}: {:?} vs {:?}",
            ours.is_some(),
            theirs.is_some()
        ),
    }
}

/// The rewrite's whole purpose is invisible to every other test in this file.
/// Factored or not, the answers are identical -- that is the correctness claim
/// the rest of the file makes, and it would hold just as well if `reduce` had
/// stopped factoring entirely. What would be lost is the prefilter, so that is
/// what this asserts.
///
/// The negative half matters as much. A factoring pass that fired where it must
/// not would also answer correctly, so the cases where the rewrite is declined
/// are pinned to the strategies they fall back to.
#[test]
fn factoring_is_what_buys_the_literal_prefilter() {
    for (pat, strategy) in [
        // Factoring proves the shared literal is an exact suffix, so the
        // planner records the stronger suffix-position fact.
        (r"[0-9]+ing|[A-Z]+ing", SearchStrategy::None),
        // Distinct captured prefixes provide an even cheaper forward set.
        (r"(a)x|(b)x", SearchStrategy::Literals),
        (r"([0-9]+)ing|([A-Z]+)ing", SearchStrategy::None),
        (r"(?:(a)|(bb))zz", SearchStrategy::Literals),
        // `ing` and `ung` share only `ng`, which is still enough.
        (r"[a-z]+ing|[a-z]+ung", SearchStrategy::None),
        // Already a concatenation, and pure-literal expansion can now skip the
        // engine entirely.
        (r"(?:foo|bar)baz", SearchStrategy::LiteralSet),
        // Three branches whose distinct prefixes are themselves literal enough to
        // be worth an Aho-Corasick scan, which beats the factored suffix.
        (r"x[0-9]+end|y[a-z]+end|zqend", SearchStrategy::None),
        // Not factorable: one branch *is* the suffix, so removing it would leave
        // an empty branch that matches everywhere.
        (r"[0-9]+ing|ing", SearchStrategy::None),
        (r"ing|[0-9]+ing", SearchStrategy::None),
        // The shared one-byte tail is selective enough for the suffix scanner.
        (r"a+b|c+b", SearchStrategy::None),
        // Captures wrapping the whole branch keep the alternation a root, so the
        // union of first bytes is still all `next_start` has.
        (r"([0-9a-z]+)ing|([0-9]+)ing", SearchStrategy::None),
        (r"(a[a-y]*)Q|([a-y]+)Q", SearchStrategy::None),
        // Pure literal alternations skip the engine entirely, factored or not.
        (r"ab|b", SearchStrategy::LiteralSet),
        // Anchoring leaves nothing to scan for.
        (r"^[0-9]+ing|^[A-Z]+ing$", SearchStrategy::AnchoredStart),
    ] {
        assert_prefilter_is(pat, Dialect::Pcre, strategy);
    }
}

// The shape the rewrite is for: every branch ends in the same literal, and the
// branches' first bytes are common enough that scanning for them is the whole
// cost.
regex!(Ing, r"[0-9]+ing|[A-Z]+ing");
regex!(IngThree, r"x[0-9]+end|y[a-z]+end|zqend");

#[test]
fn a_shared_trailing_literal_still_matches_where_it_did() {
    for h in [
        "",
        "ing",
        "9ing",
        "Aing",
        "99ing",
        "AAing",
        "abcing",
        "9in",
        "z9ing",
        "ABCing9ing",
    ] {
        agree(Ing.captures(h).as_ref(), r"[0-9]+ing|[A-Z]+ing", h);
    }
    for h in [
        "", "end", "x9end", "yaend", "zqend", "x9zqend", "yzqend", "xend",
    ] {
        agree(
            IngThree.captures(h).as_ref(),
            r"x[0-9]+end|y[a-z]+end|zqend",
            h,
        );
    }
}

// Branch order is match priority, and factoring re-brackets the alternation
// without reordering it. These branches overlap -- either can match the same
// text at the same position -- so whichever is tried first is the one whose
// capture group fills. A rewrite that reordered the branches would show up here
// as the wrong group being set, with an identical span.
regex!(OrderWide, r"([0-9a-z]+)ing|([0-9]+)ing");
regex!(OrderNarrow, r"([0-9]+)ing|([0-9a-z]+)ing");
regex!(OrderQ, r"(a[a-y]*)Q|([a-y]+)Q");
regex!(OrderQRev, r"([a-y]+)Q|(a[a-y]*)Q");

#[test]
fn factoring_preserves_branch_priority() {
    for h in ["9ing", "a9ing", "abing", "99ing", "ing"] {
        agree(
            OrderWide.captures(h).as_ref(),
            r"([0-9a-z]+)ing|([0-9]+)ing",
            h,
        );
        agree(
            OrderNarrow.captures(h).as_ref(),
            r"([0-9]+)ing|([0-9a-z]+)ing",
            h,
        );
    }
    for h in ["abQ", "aQ", "bQ", "abcQ", "Q"] {
        agree(OrderQ.captures(h).as_ref(), r"(a[a-y]*)Q|([a-y]+)Q", h);
        agree(OrderQRev.captures(h).as_ref(), r"([a-y]+)Q|(a[a-y]*)Q", h);
    }
}

// Branches that are *entirely* literal leave no remainder, so the pass refuses
// them; these pin that the refusal keeps them correct.
regex!(Priority, r"ab|b");
regex!(PriorityRev, r"b|ab");
regex!(Overlap, r"aab|ab");

#[test]
fn all_literal_branches_are_refused_and_still_correct() {
    for h in ["ab", "b", "aab", "aabb", "xab"] {
        agree(Priority.captures(h).as_ref(), r"ab|b", h);
        agree(PriorityRev.captures(h).as_ref(), r"b|ab", h);
        agree(Overlap.captures(h).as_ref(), r"aab|ab", h);
    }
}

// Only literal nodes move, so no capture can change span or number -- but that
// is the claim the rewrite rests on, so it is pinned rather than asserted.
regex!(CapBefore, r"(a)x|(b)x");
regex!(CapWhole, r"([0-9]+)ing|([A-Z]+)ing");
regex!(CapNested, r"(?:(a)|(bb))zz");

#[test]
fn factoring_leaves_capture_groups_where_they_were() {
    for h in ["ax", "bx", "cx", "aax"] {
        agree(CapBefore.captures(h).as_ref(), r"(a)x|(b)x", h);
    }
    for h in ["9ing", "Aing", "99ing", "ing"] {
        agree(CapWhole.captures(h).as_ref(), r"([0-9]+)ing|([A-Z]+)ing", h);
    }
    for h in ["azz", "bbzz", "zz"] {
        agree(CapNested.captures(h).as_ref(), r"(?:(a)|(bb))zz", h);
    }
}

// A branch that is *entirely* the shared literal would leave an empty branch
// behind, whose priority against the `X?`/`X??` normalization is a separate
// question, so the pass refuses it. These pin that it stays correct either way.
regex!(WholeBranch, r"[0-9]+ing|ing");
regex!(WholeBranchFirst, r"ing|[0-9]+ing");

#[test]
fn a_branch_that_is_only_the_shared_literal_is_still_correct() {
    for h in ["ing", "9ing", "99ing", "xing"] {
        agree(WholeBranch.captures(h).as_ref(), r"[0-9]+ing|ing", h);
        agree(WholeBranchFirst.captures(h).as_ref(), r"ing|[0-9]+ing", h);
    }
}

// The loop bodies overlap the shared literal, so the greedy loop has to give
// characters back before the factored-out literal can match. This is where a
// naive factoring that also made the loop atomic would lose matches.
regex!(BodyOverlapsSuffix, r"[a-z]+ing|[a-z]+ung");
regex!(PlusShared, r"a+b|c+b");

#[test]
fn a_loop_that_can_match_the_shared_literal_still_backtracks() {
    for h in ["singing", "sing", "ing", "sung", "ssung", "ung"] {
        agree(
            BodyOverlapsSuffix.captures(h).as_ref(),
            r"[a-z]+ing|[a-z]+ung",
            h,
        );
    }
    for h in ["ab", "aab", "cb", "ccb", "b", "acb"] {
        agree(PlusShared.captures(h).as_ref(), r"a+b|c+b", h);
    }
}

// Anchors and alternations already in factored form must be untouched.
regex!(Anchored, r"^[0-9]+ing|^[A-Z]+ing$");
regex!(AlreadyFactored, r"(?:foo|bar)baz");

#[test]
fn anchored_and_already_factored_patterns_are_unchanged() {
    for h in ["9ing", "Aing", "x9ing", "AingX"] {
        agree(Anchored.captures(h).as_ref(), r"^[0-9]+ing|^[A-Z]+ing$", h);
    }
    for h in ["foobaz", "barbaz", "bazbaz", "xfoobaz"] {
        agree(AlreadyFactored.captures(h).as_ref(), r"(?:foo|bar)baz", h);
    }
}
