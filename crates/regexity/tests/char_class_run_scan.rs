#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::regex_creation_in_loops,
    dead_code,
    reason = "test/bench/example code"
)]
//! The character-level leading-run scan.
//!
//! A pattern that opens with `X{min,}` for a class `X` must begin with `min`
//! consecutive members of `X`, and that requirement is worth scanning for: it
//! lets the search reject a whole short run at once instead of paying the
//! minimum over again at every position inside it.
//!
//! The byte scan behind [`SearchStrategy::ClassRun`] can only do this when a
//! byte test can decide membership. A `\p{...}` class is neither exactly known
//! on ASCII at compile time nor uniform across high characters, so it falls to
//! the character scan behind `CharClassRun`, which decodes.
//!
//! Two things can go wrong in a run scan, and both are silent — they change
//! which positions are *attempted*, and a wrongly skipped position is simply a
//! match that is never reported:
//!
//! * skipping too far past a short run, so a match starting inside it is lost;
//! * requiring the wrong number of characters, so runs of exactly the minimum
//!   length are rejected.
//!
//! Neither is visible to a test that only checks a pattern matching text that
//! sits comfortably away from the boundary, so the cases here are built at it.

include!("support/strategy.rs");

use regexity::Regex;

regexity::regex!(Letters8To13, r"\p{L}{8,13}");
regexity::regex!(Letters8Up, r"\p{L}{8,}");
regexity::regex!(Letters4To6, r"\p{L}{4,6}");
regexity::regex!(Upper5Up, r"\p{Lu}{5,}");
regexity::regex!(LettersThenShcha, r"\p{L}{8,13}щ");

/// A Unicode class run reaches the character scan rather than falling back to a
/// bare first-character search.
///
/// Without this the rest of the file would still pass with the optimisation
/// deleted, since every assertion below is about answers and the unscanned
/// search produces the same ones.
#[test]
fn unicode_class_run_uses_the_character_scan() {
    assert_compiles_to(r"\p{L}{8,13}", Dialect::Rust, SearchStrategy::CharClassRun);
    assert_compiles_to(r"\p{L}{8,}", Dialect::Rust, SearchStrategy::CharClassRun);
    assert!(
        facts(r"\p{L}{8,13}", Dialect::Rust).fused_leading_run,
        "the decoded run scanner should hand its confirmed endpoint to the entry loop"
    );

    // The control: the same shape over a class a byte test *can* decide keeps
    // the cheaper byte scan, so the fallback is reached by the refusal and not
    // by every class run.
    assert_compiles_to("[A-Za-z]{8,13}", Dialect::Rust, SearchStrategy::ClassRun);
}

/// A run of exactly the minimum length matches.
///
/// This is the off-by-one on the bound. A scan that counted one character too
/// many would reject every one of these while still matching anything longer.
#[test]
fn a_run_of_exactly_the_minimum_matches() {
    let re = Letters8To13;
    assert_eq!(re.find("привет!!").map(|m| m.as_str()), None);
    assert_eq!(
        re.find("приветик").map(|m| m.as_str()),
        Some("приветик"),
        "eight Cyrillic letters is exactly the minimum"
    );
    assert_eq!(
        re.find("!!приветик!!").map(|m| m.as_str()),
        Some("приветик"),
        "and it is still found when it does not start the haystack"
    );
}

/// A match that begins inside a longer run is still found.
///
/// The scan returns the *start* of a confirmed run. When the match must begin
/// later than that — here because of what precedes it — the search has to go on
/// from inside the run rather than past it.
#[test]
fn a_match_beginning_inside_a_run_is_found() {
    let re = LettersThenShcha;
    // The run starts at `а`, but no match can: the repeat is greedy and
    // bounded at 13, so the match must start late enough for `щ` to be within
    // reach and early enough to take as many letters as it can. Leftmost-first
    // puts that at the fourth character, inside the run the scan confirmed.
    let hay = "абвгдежзиклмнопрщ";
    assert_eq!(
        re.find(hay).map(|m| (m.start(), m.end())),
        regex::Regex::new(r"\p{L}{8,13}щ")
            .unwrap()
            .find(hay)
            .map(|m| (m.start(), m.end())),
        "agreement with the `regex` crate on where the match begins"
    );
    assert_eq!(re.find(hay).map(|m| m.as_str()), Some("гдежзиклмнопрщ"));
}

/// A short run is skipped, and the character that ended it is not swallowed.
///
/// This is the over-skip. Skipping to one past the stopping character rather
/// than to it loses a match that begins there, and only a case whose match
/// starts immediately after a rejected run can see the difference.
#[test]
fn the_character_after_a_short_run_still_starts_a_match() {
    let re = Letters8To13;
    // `абв` is a three-character run, far too short. The next candidate is
    // whatever follows it -- and here what follows is a run that is long
    // enough, with no separator between them beyond the single stopping
    // character.
    assert_eq!(
        re.find("абв1приветик").map(|m| m.as_str()),
        Some("приветик"),
        "the long run begins one character after the rejected short one"
    );
    // ...and with no separator at all the two are a single run, so the match
    // starts at its beginning and the greedy repeat takes its 13-character
    // maximum.
    assert_eq!(
        re.find("абвприветикиии").map(|m| m.as_str()),
        Some("абвприветикии"),
        "with no separator the two are one run, which starts earlier"
    );
}

/// A run that is too short and runs off the end of the haystack yields nothing.
#[test]
fn a_short_run_at_the_end_of_the_haystack_is_not_a_match() {
    let re = Letters8To13;
    assert_eq!(re.find("абвгдеж").map(|m| m.as_str()), None);
    assert_eq!(re.find("").map(|m| m.as_str()), None);
}

/// Every match is found, not merely the first.
///
/// A skip that is too aggressive shows up most readily on iteration, where each
/// match resumes the scan just after the previous one.
#[test]
fn iteration_finds_every_run() {
    let re = Letters8To13;
    let hay = "приветик мир приветик ещё приветиков";
    let ours: Vec<_> = re.find_iter(hay).map(|m| m.as_str()).collect();

    let theirs: Vec<_> = regex::Regex::new(r"\p{L}{8,13}")
        .unwrap()
        .find_iter(hay)
        .map(|m| m.as_str())
        .collect();

    assert_eq!(ours, theirs, "agreement with the `regex` crate");
    assert!(!ours.is_empty(), "and the case is not vacuous");
}

/// The scan agrees with the `regex` crate over text that mixes scripts, digits,
/// punctuation and runs on either side of the minimum.
///
/// The hand-written cases above each isolate one boundary; this one is the
/// blanket check that no other one was missed.
#[test]
fn agrees_with_the_regex_crate_over_mixed_text() {
    let hay = "Hello мир 12345 приветик abcdefgh ab а́бвгдежзийкл \
               ЖЖЖЖЖЖЖЖЖЖЖЖЖЖЖЖ x1y2z3 Ελληνικά 日本語のテキストです ok";

    for pattern in [r"\p{L}{8,13}", r"\p{L}{8,}", r"\p{L}{4,6}", r"\p{Lu}{5,}"] {
        let theirs: Vec<_> = regex::Regex::new(pattern)
            .unwrap()
            .find_iter(hay)
            .map(|m| (m.start(), m.end()))
            .collect();
        let ours: Vec<(usize, usize)> = match pattern {
            r"\p{L}{8,13}" => Letters8To13
                .find_iter(hay)
                .map(|m| (m.start(), m.end()))
                .collect(),
            r"\p{L}{8,}" => Letters8Up
                .find_iter(hay)
                .map(|m| (m.start(), m.end()))
                .collect(),
            r"\p{L}{4,6}" => Letters4To6
                .find_iter(hay)
                .map(|m| (m.start(), m.end()))
                .collect(),
            _ => Upper5Up
                .find_iter(hay)
                .map(|m| (m.start(), m.end()))
                .collect(),
        };
        assert_eq!(ours, theirs, "disagreement on `{pattern}`");
        assert!(!ours.is_empty(), "`{pattern}` matched nothing");
    }
}
