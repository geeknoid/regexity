#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test code"
)]

//! Regression: an unanchored automaton-floor search over a `str` may only
//! begin a match at a character boundary.
//!
//! The Pike-VM (P8) and one-pass (P9) programs are *anchored*: neither carries
//! the self-restarting `(?s:.)*?` prefix the DFA tier's automaton is built
//! with, so the "try the next position" rule lives in the loop around the
//! program instead of in the program's own structure. A loop that steps one
//! *byte* at a time offers those programs start positions interior to a
//! multi-byte character, and a zero-width assertion that holds there reports a
//! span no `str` can be sliced by.
//!
//! `a|(?-u:\B)` on `aé` is the witness. The ASCII `\B` holds at byte offset 2,
//! between the two bytes of `é` (neither is an ASCII word byte), and again at
//! the end of the haystack. Resuming the search after the `a` at `0..1`, a
//! byte-stepping loop reports the empty match at 2 -- inside a character --
//! and `Match::as_str` then panics on a range that is not sliceable. Seeding
//! only at boundaries reports the one at the end instead, which is what an
//! engine that encodes its restart in a UTF-8 automaton reports.
//!
//! The forcing is the point: the Pike-VM floor has no unforced selection route
//! for this pattern, so without `force_backend = Nfa` this file would compile
//! to the ordinary matcher and test nothing about the floor's seeding. The
//! `RegexBuilder` assertion below proves the force took effect -- forcing an
//! ineligible backend falls back to the ordinary decision rather than failing
//! the build.

use regexity::{Regex, regex};
use regexity_macros_impl::{PlanBackend, RegexBuilder};

// The witness, through the Pike-VM floor.
regex!(PikeAltBoundary, r"a|(?-u:\B)", force_backend = Nfa);

// The same witness offered to the one-pass floor. Whether that tier accepts
// the pattern is its own eligibility question (an accepted force is asserted
// for the Pike lowering above); either way the matcher this produces must not
// report a span interior to a character, which is what the assertions below
// check.
regex!(OnePassAltBoundary, r"a|(?-u:\B)", force_backend = OnePass);

// The same shape with a group, so the *tagged* Pike walk -- a different loop,
// with the identical seeding rule -- is exercised too.
regex!(
    PikeCapturedAltBoundary,
    r"(a)|(?-u:\B)",
    force_backend = Nfa
);

/// The haystack: `a` followed by a two-byte `é`, so 2 is the only interior
/// position and 0, 1 and 3 are the boundaries.
const HAYSTACK: &str = "a\u{e9}";

#[test]
fn the_witness_really_compiled_through_the_pike_floor() {
    for (name, pattern) in [
        ("PikeAltBoundary", r"a|(?-u:\B)"),
        ("PikeCapturedAltBoundary", r"(a)|(?-u:\B)"),
    ] {
        let facts = RegexBuilder::new(name, pattern)
            .force_backend(PlanBackend::Nfa)
            .codegen_facts()
            .expect("pattern compiles");
        assert_eq!(
            facts.backends.chosen,
            PlanBackend::Nfa,
            "{pattern} did not compile through the Pike-VM floor"
        );
    }
}

/// Every span a generated matcher reports over a `str` must be sliceable.
///
/// Stated as a property over the reported spans rather than as a fixed list,
/// so it holds whichever backend answered and cannot be satisfied by a
/// matcher that merely finds different interior spans.
#[track_caller]
fn every_span_is_sliceable(spans: impl IntoIterator<Item = (usize, usize)>) {
    for (start, end) in spans {
        assert!(
            HAYSTACK.is_char_boundary(start),
            "span {start}..{end} begins inside a character",
        );
        assert!(
            HAYSTACK.is_char_boundary(end),
            "span {start}..{end} ends inside a character",
        );
        // The panic this file exists to prevent, taken rather than described.
        let _ = &HAYSTACK[start..end];
    }
}

#[test]
fn the_pike_floor_reports_no_span_inside_a_character() {
    every_span_is_sliceable(
        PikeAltBoundary
            .find_iter(HAYSTACK)
            .map(|m| (m.start(), m.end())),
    );
    // Resuming *after* the leading `a` is the position the byte-stepping loop
    // went wrong at: the assertion next holds at 2, which is interior, and
    // then at the end of the haystack, which is not.
    assert_eq!(
        PikeAltBoundary
            .find_at(HAYSTACK, 1)
            .map(|m| (m.start(), m.end())),
        Some((HAYSTACK.len(), HAYSTACK.len())),
    );
    assert_eq!(
        PikeAltBoundary.find(HAYSTACK).map(|m| (m.start(), m.end())),
        Some((0, 1)),
    );
}

#[test]
fn the_tagged_pike_walk_reports_no_span_inside_a_character() {
    every_span_is_sliceable(
        PikeCapturedAltBoundary
            .find_iter(HAYSTACK)
            .map(|m| (m.start(), m.end())),
    );
    assert_eq!(
        PikeCapturedAltBoundary
            .find_at(HAYSTACK, 1)
            .map(|m| (m.start(), m.end())),
        Some((HAYSTACK.len(), HAYSTACK.len())),
    );
    let caps = PikeCapturedAltBoundary
        .captures(HAYSTACK)
        .expect("the `a` branch matches at 0");
    assert_eq!(caps.get(0).map(|m| (m.start(), m.end())), Some((0, 1)));
    assert_eq!(caps.get(1).map(|m| (m.start(), m.end())), Some((0, 1)));
}

#[test]
fn the_one_pass_floor_reports_no_span_inside_a_character() {
    every_span_is_sliceable(
        OnePassAltBoundary
            .find_iter(HAYSTACK)
            .map(|m| (m.start(), m.end())),
    );
    assert_eq!(
        OnePassAltBoundary
            .find_at(HAYSTACK, 1)
            .map(|m| (m.start(), m.end())),
        Some((HAYSTACK.len(), HAYSTACK.len())),
    );
}

/// The identical pattern over `&[u8]`, where every position *is* a legal start
/// and the interior offset is the right answer. The boundary rule must be the
/// haystack mode's, not a blanket refusal.
mod bytes_mode {
    use regexity::bytes::Regex as _;
    use regexity::regex;

    regex!(
        PikeAltBoundaryBytes,
        r"a|(?-u:\B)",
        bytes,
        force_backend = Nfa
    );

    #[test]
    fn a_byte_matcher_still_matches_at_every_position() {
        let haystack = "a\u{e9}".as_bytes();
        assert_eq!(
            PikeAltBoundaryBytes
                .find_at(haystack, 1)
                .map(|m| (m.start(), m.end())),
            Some((2, 2)),
        );
    }
}
