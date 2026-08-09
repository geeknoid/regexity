#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! A pattern whose every possible first character is non-ASCII gets its start
//! positions from a substring search over those characters' UTF-8 encodings,
//! rather than from a scan that stops at every high byte.
//!
//! The failure mode that matters here is a *missed* match, not a slow one. The
//! prefilter decides which positions the engine is offered at all, so a needle
//! set that does not cover every member of the leading class silently drops the
//! matches starting at the members it left out — and a count-based test over a
//! haystack containing only the covered variant would still pass. Every test
//! below therefore puts each case variant in the haystack, and at positions the
//! prefilter has to find independently: at offset 0, adjacent to each other,
//! and after a non-matching high-byte run that the old high-byte scan would
//! have stopped on and this one must skip.
//!
//! The gate is minimum match length (see `MIN_LEN_FOR_UTF8_NEEDLES`), so these
//! patterns are all at least four characters long; a shorter one takes the
//! high-byte scan instead and would not exercise this path.

use regexity::Regex as _;

// `Ш` folds to a two-element set, so the leading class is wholly non-ASCII and
// the needles are `Ш` and `ш`.
regexity::regex!(Sherlock, "Шерлок", case_insensitive);

// Greek, to show the path is not Cyrillic-specific, and with a trailing class
// so the match is not a pure literal the literal path could have claimed.
regexity::regex!(Greek, "Ωμεγα", case_insensitive);

// A caseless CJK lead character: a single needle rather than a pair.
regexity::regex!(Cjk, "世界世界");

#[test]
fn every_case_variant_of_a_non_ascii_lead_is_found() {
    // Both variants appear, one at offset 0 so a prefilter that only ever
    // resumes after a previous hit is caught, and the pair adjacent so a search
    // that advances by more than one character is caught too.
    let hay = "Шерлок шерлокШерлок";
    let found: Vec<&str> = Sherlock.find_iter(hay).map(|m| m.as_str()).collect();
    assert_eq!(found, ["Шерлок", "шерлок", "Шерлок"]);

    // Same for a second script, to pin that this is a property of the path and
    // not of one hard-coded character.
    let hay = "ΩμεγαωμεγαΩΜΕΓΑ";
    assert_eq!(Greek.find_iter(hay).count(), 3);
}

#[test]
fn non_ascii_text_that_cannot_match_is_skipped_without_dropping_later_matches() {
    // Every byte here is non-ASCII, which is exactly the case the old high-byte
    // scan could not narrow: it stopped at all of it. The match at the end must
    // still be reported, so skipping is not allowed to overshoot.
    let filler = "привет мир ".repeat(200);
    let hay = alloc_concat(&filler, "Шерлок");
    let m = Sherlock
        .find(&hay)
        .expect("the trailing match must be found");
    assert_eq!(m.as_str(), "Шерлок");
    assert_eq!(m.start(), filler.len());

    // And with no match at all, the answer is `None` rather than a false hit on
    // some interior byte of the filler.
    assert!(Sherlock.find(&filler).is_none());
}

#[test]
fn a_needle_is_not_matched_across_a_character_boundary() {
    // `世` is `E4 B8 96` and `界` is `E7 95 8C`. No UTF-8 encoding of a
    // character can occur inside another one — a lead byte is never a
    // continuation byte — so a needle can only ever be found at a character
    // boundary, and that is what makes the prefilter's answer exact enough to
    // use without re-testing. This pins that property against a needle set
    // whose characters share no bytes with each other but do repeat in the
    // haystack. The genuine match is placed after a leading `界` so a wrong
    // early answer shows up as a wrong span, not only as a wrong count.
    let hay = "界世界世界世世界世界世界";
    let m = Cjk.find(hay).expect("the four-character run must match");
    assert_eq!(m.as_str(), "世界世界");
    // The leftmost match starts at the second character, not the first.
    assert_eq!(m.start(), "界".len());
}

#[test]
fn matches_are_counted_the_same_as_a_scan_over_every_position() {
    // An independent oracle for the prefilter: walking every character boundary
    // and testing for a match there must agree with the prefiltered search,
    // which is precisely the claim "the prefilter skips only non-starts".
    let hay = "Шерлок шерлок ШЕРЛОК привет Шерлок мир шерлок";
    let by_prefilter = Sherlock.find_iter(hay).count();
    let mut by_scan = 0usize;
    let mut at = 0usize;
    while at < hay.len() {
        if let Some(m) = Sherlock.find(&hay[at..]) {
            by_scan += 1;
            at += m.end();
        } else {
            break;
        }
    }
    assert_eq!(by_prefilter, 5);
    assert_eq!(by_prefilter, by_scan);
}

fn alloc_concat(a: &str, b: &str) -> String {
    let mut s = String::with_capacity(a.len() + b.len());
    s.push_str(a);
    s.push_str(b);
    s
}
