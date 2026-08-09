//! A reverse-prefilter `find_at` must never skip a match.
//!
//! Patterns that get a *reverse* inner-literal (or trailing class-pair) prefilter
//! locate a literal inside the match and walk backwards to recover the start. That
//! backward walk is unconstrained, so it can land before the requested `start`.
//! Discarding the candidate at that point drops real matches, because a *shorter*
//! backward match starting at or after `start` may still exist.

use regexity::{Regex, regex};

// `\wa{1,4}` is the reverse-inner-literal shape from the original report: the
// backward walk is greedy and overshoots on a run of the same character.
regex!(RevInner, r"(?-u)(\wa{1,4}|a)a");
// A trailing class-pair, which takes the other prefilter path in `emit_next_start`.
regex!(ClassPair, r"(?-u)[a-c]+[xy][z]");

/// `find_at` at every start position must agree with the `regex` crate, whose
/// `find_at` has the same "leftmost match at or after `start`" contract.
fn sweep(ours: &impl Regex, pattern: &str, haystack: &str) {
    let oracle = regex::Regex::new(pattern)
        .expect("test fixture must compile or produce the expected match");
    for start in 0..=haystack.len() {
        if !haystack.is_char_boundary(start) {
            continue;
        }
        let got = ours.find_at(haystack, start).map(|m| (m.start(), m.end()));
        let want = oracle
            .find_at(haystack, start)
            .map(|m| (m.start(), m.end()));
        assert_eq!(got, want, "find_at({haystack:?}, {start}) for /{pattern}/");
    }
    // `find_iter` is the most sensitive probe: a dropped match shows up
    // here even when every individual `find_at` agrees.
    let got: Vec<(usize, usize)> = ours
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect();
    let want: Vec<(usize, usize)> = oracle
        .find_iter(haystack)
        .map(|m| (m.start(), m.end()))
        .collect();
    assert_eq!(got, want, "find_iter({haystack:?}) for /{pattern}/");
}

#[test]
fn reverse_inner_literal_start_positions() {
    let pattern = r"(\wa{1,4}|a)a";
    // The original repro: the match at 6..10 was dropped entirely.
    assert_eq!(
        RevInner
            .find_at("aaaaaaaaaa", 6)
            .map(|m| (m.start(), m.end())),
        Some((6, 10))
    );
    for haystack in [
        "aaaaaaaaaa",
        "aaaa",
        "!!!aaaa",
        "baaaaa baaaaa",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "xa aa xaaaa aaaaaaa",
        "",
    ] {
        sweep(&RevInner, pattern, haystack);
    }
}

#[test]
fn trailing_class_pair_start_positions() {
    let pattern = r"[a-c]+[xy][z]";
    for haystack in [
        "abcxz abcyz",
        "aaaaaaaaaaxz",
        "xz",
        "abcxzabcxz",
        "cccccccccccccccccccccccccxz",
        "",
    ] {
        sweep(&ClassPair, pattern, haystack);
    }
}
