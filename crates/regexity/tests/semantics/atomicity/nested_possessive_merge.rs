#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! A possessive quantifier nested inside another was merged into a single count,
//! which is sound for the language but not for the commitment.
//!
//! `(?:X{c,d}+){a,b}+` allocates iterations greedily and locally: each outer
//! iteration takes the most `X` it can from where it starts and never gives any
//! back, so a later iteration can be starved below its own minimum and the whole
//! match fails. Merged to `X{ac,bd}+` there is one commitment to one total, which
//! can be satisfied when no valid per-iteration allocation exists. The merge
//! therefore *invented* matches — the worst direction for a construct written to
//! make failure fast and definite.
//!
//! `regex` has no possessive quantifiers, so the expectations below are pinned to
//! what PCRE2, Perl and Java all report.

use regexity::{Regex, regex};

// `{2,3}+` inside `{2}+`: totals 4, 5 and 6 are contiguous, so the language
// argument permits the merge and only the commitment forbids it.
regex!(FixedOuter, r"(?:(?:ab){2,3}+){2}+", dialect = Pcre);
// `{2,3}+` inside `{1,2}+`: the intervals [2,3] and [4,6] abut exactly, which is
// `too_lumpy`'s accepting boundary case.
regex!(RangeOuter, r"(?:(?:ab){2,3}+){1,2}+c", dialect = Pcre);
// An unbounded inner range: the first iteration takes everything.
regex!(UnboundedInner, r"(?:(?:ab){2,}+){2}+", dialect = Pcre);

// Controls. A fixed inner count offers no allocation to get wrong, and greedy and
// lazy quantifiers search the totals rather than committing to one, so all three
// must keep merging and keep matching.
regex!(FixedInner, r"(?:(?:ab){2}+){2}+", dialect = Pcre);
regex!(Greedy, r"(?:(?:ab){2,3}){2}", dialect = Pcre);
regex!(Lazy, r"(?:(?:ab){2,3}?){2}?", dialect = Pcre);

fn span<R: Regex>(r: &R, hay: &str) -> Option<(usize, usize)> {
    r.find(hay).map(|m| (m.start(), m.end()))
}

/// The first iteration of `(?:ab){2,3}+` takes three `ab` and cannot give one
/// back, leaving one `ab` for a second iteration that needs two. No start
/// position works, so the pattern does not match — but `(?:ab){4,6}+` takes four
/// and matches the whole haystack.
#[test]
fn a_starved_second_iteration_is_not_rescued_by_merging() {
    assert_eq!(span(&FixedOuter, "abababab"), None);
    // Six `ab` do allow two iterations of three, so the pattern is not vacuous.
    assert_eq!(span(&FixedOuter, "abababababab"), Some((0, 12)));
}

/// Here the outer minimum is 1, so the starved second iteration is simply not
/// taken and the match ends early — at a position where `c` does not follow.
/// Leftmost-first then moves the start, giving `2..9` rather than `0..9`.
#[test]
fn a_possessive_outer_loop_stops_rather_than_rebalancing() {
    assert_eq!(span(&RangeOuter, "ababababc"), Some((2, 9)));
    // With three `ab` the single iteration takes all three and `c` follows.
    assert_eq!(span(&RangeOuter, "abababc"), Some((0, 7)));
}

/// `{2,}+` takes every `ab` in the haystack, so a second iteration can never
/// reach its minimum however many are present.
#[test]
fn an_unbounded_inner_range_starves_every_later_iteration() {
    for hay in ["abababab", "abababababab", "ababababababababab"] {
        assert_eq!(span(&UnboundedInner, hay), None, "{hay}");
    }
}

/// The controls: withholding the merge must not cost these their match.
#[test]
fn fixed_inner_counts_and_searching_quantifiers_are_unaffected() {
    assert_eq!(span(&FixedInner, "abababab"), Some((0, 8)));
    assert_eq!(span(&FixedInner, "ababab"), None);

    // Greedy backtracks into the allocation, so 4 `ab` are matched as 2 + 2.
    assert_eq!(span(&Greedy, "abababab"), Some((0, 8)));
    // Lazy takes the fewest, which is 2 + 2.
    assert_eq!(span(&Lazy, "abababab"), Some((0, 8)));
}
