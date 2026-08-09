#![allow(
    missing_docs,
    clippy::panic,
    clippy::unwrap_used,
    reason = "test code: provoking documented panics is the point"
)]
//! One `#[should_panic]` test per documented `# Panics` contract.
//!
//! A `# Panics` section is a promise about behaviour, and an untested one decays
//! in a particular way: the panic gets softened into a default, an empty string
//! or a `None` by someone tidying up, the doc keeps promising a loud failure, and
//! the caller who relied on the loudness silently gets wrong answers instead.
//! Changing `unwrap_or_else(|| panic!(…))` to `unwrap_or_default()` at
//! `Captures::index` used to break nothing in this repository.
//!
//! Every test names a distinctive fragment of the message rather than merely
//! asserting that *something* panicked, so a test cannot start passing on an
//! unrelated panic raised earlier on the same path -- an index panic from the
//! standard library, say, standing in for the contract's own.
//!
//! Kept together in one file, rather than beside the feature each contract
//! belongs to, so the set is auditable against `grep -rn "# Panics"`: the
//! published crates have thirteen such sections and this file is where the
//! question "is that one tested?" is answered. Two are covered elsewhere and
//! said so below (`window.rs`); the rest are here.
//!
//! Two were once recorded here as untestable, and both now are tested.
//! `SetPrefilter::presence_word`'s `debug_assert` fires when a set exceeds one
//! word; generated code picks `presence` instead in exactly that case, so no
//! *pattern* reaches it -- but `SetPrefilter` is `pub`, and a direct call is the
//! caller the assertion is guarding against, so it is covered at the bottom of
//! this file. The prefilter-construction panics in
//! `helpers/literal/prefilter.rs` really are unreachable by input -- they need a
//! literal larger than two gibibytes -- so they were folded into one `built`
//! helper whose message contract is tested beside it, in that module.

use regexity::helpers::INLINE_PATTERNS;
use regexity::{Haystack, Regex, SetPrefilter, regex};

regex!(Pair, r"(\d+)-(\d+)");
regex!(Named, r"(?<num>\d+)");
// A group inside an alternation branch that need not be taken, so a match can
// leave it unparticipating -- which is a different contract violation from an
// index that is simply out of range.
regex!(Optional, r"(?:(a)|b)");
regex!(Multi, r"\p{L}+");

// ---------------------------------------------------------------------------
// `Captures::extract` -- captures.rs
// ---------------------------------------------------------------------------

/// The arity clause: `N` must be `len() - 1`.
#[test]
#[should_panic(expected = "extract")]
fn extract_with_the_wrong_group_count_panics() {
    let caps = Pair.captures("10-20").expect("the pattern matches");
    let _: (&str, [&str; 1]) = caps.extract();
}

/// The *second* clause, distinct from the arity assert above: every one of the
/// `N` groups must have participated.
#[test]
#[should_panic(expected = "participate")]
fn extract_with_a_group_that_did_not_participate_panics() {
    let caps = Optional.captures("b").expect("the `b` branch matches");
    let _: (&str, [&str; 1]) = caps.extract();
}

// ---------------------------------------------------------------------------
// `Index for Captures` -- captures.rs
// ---------------------------------------------------------------------------

#[test]
#[should_panic(expected = "no group at index")]
fn indexing_captures_past_the_last_group_panics() {
    let caps = Pair.captures("10-20").expect("the pattern matches");
    let _ = &caps[7];
}

#[test]
#[should_panic(expected = "no group at index")]
fn indexing_a_capture_group_that_did_not_participate_panics() {
    let caps = Optional.captures("b").expect("the `b` branch matches");
    let _ = &caps[1];
}

#[test]
#[should_panic(expected = "no group named")]
fn indexing_captures_by_an_unknown_name_panics() {
    let caps = Named.captures("42").expect("the pattern matches");
    let _ = &caps["nope"];
}

// ---------------------------------------------------------------------------
// Search origins -- regex.rs and helpers/search.rs
// ---------------------------------------------------------------------------
//
// The four `*_at` entry points each carry the same contract and each is
// separately emitted -- `captures_read_at` in particular is not a wrapper around
// `captures_at` -- so a test of one says nothing about the others.

/// A three-byte character, so byte 1 is inside it and byte 3 is the next
/// boundary.
const MID_CHAR: &str = "€uro";

#[test]
#[should_panic(expected = "character boundary")]
fn find_at_a_non_boundary_panics() {
    let _ = Multi.find_at(MID_CHAR, 1);
}

#[test]
#[should_panic(expected = "character boundary")]
fn captures_at_a_non_boundary_panics() {
    let _ = Multi.captures_at(MID_CHAR, 1);
}

#[test]
#[should_panic(expected = "character boundary")]
fn captures_read_at_a_non_boundary_panics() {
    let mut locs = Multi.capture_locations();
    let _ = Multi.captures_read_at(&mut locs, MID_CHAR, 1);
}

#[test]
#[should_panic(expected = "character boundary")]
fn is_match_at_a_non_boundary_panics() {
    let _ = Multi.is_match_at(MID_CHAR, 1);
}

/// The shared gate the four entry points call, exercised directly: the generated
/// code above reaches it, but only for the haystack types those matchers use.
#[test]
#[should_panic(expected = "character boundary")]
fn the_shared_start_check_rejects_a_non_boundary() {
    regexity::helpers::check_start(MID_CHAR, 1);
}

/// The control for the whole group: byte 3 *is* a boundary, so none of this is
/// an assertion that `*_at` panics on every index.
#[test]
fn a_boundary_start_does_not_panic() {
    regexity::helpers::check_start(MID_CHAR, 3);
    assert!(Multi.is_match_at(MID_CHAR, 3));
    assert!(!Multi.is_match_at(MID_CHAR, MID_CHAR.len()));
}

// ---------------------------------------------------------------------------
// `Haystack` -- haystack.rs
// ---------------------------------------------------------------------------

#[test]
#[should_panic(expected = "char boundary")]
fn slicing_a_str_haystack_off_a_character_boundary_panics() {
    let _ = Haystack::slice(MID_CHAR, 0, 1);
}

#[test]
#[should_panic(expected = "out of bounds")]
fn slicing_a_haystack_out_of_bounds_panics() {
    let _ = Haystack::slice("abc", 0, 99);
}

#[test]
#[should_panic(expected = "char boundaries")]
fn building_a_str_haystack_from_invalid_utf8_panics() {
    // The lead byte of a two-byte sequence with its continuation byte missing.
    let _ = <str as Haystack>::from_bytes(&[0xC3]);
}

/// `[u8]` accepts every byte string, so the contract above is a `str`-only one
/// and this is what keeps the two tests above honest about which type they pin.
#[test]
fn a_byte_haystack_accepts_bytes_that_are_not_utf8() {
    let bytes = <[u8] as Haystack>::from_bytes(&[0xC3]);
    assert_eq!(bytes, &[0xC3]);
    assert_eq!(Haystack::slice(bytes, 0, 1), &[0xC3]);
}

// ---------------------------------------------------------------------------
// Streaming -- window.rs
// ---------------------------------------------------------------------------
//
// Both `# Panics` sections here -- `Window::push` and the `assert_not_finished`
// gate it calls -- are covered in `push_after_finish.rs`, which provokes the
// panic after each of the three finishers and pins `reset` as the documented way
// back. Recorded here rather than duplicated, so that the audit of `grep -rn
// "# Panics"` against this file lands somewhere for those two.

// ---------------------------------------------------------------------------
// `SetPrefilter::presence_word` -- set_prefilter.rs
// ---------------------------------------------------------------------------

/// The over-wide-set `debug_assert` is reachable after all -- through the API,
/// which is where a contract lives.
///
/// This file used to record it as untestable, and that was a category error.
/// It is true that *generated code* never reaches it: the emitter picks
/// `presence` for a set that does not fit one word, so no pattern a user writes
/// can get here. But `SetPrefilter` is `pub`, generated code is not the only
/// caller a `pub` function has, and the assertion exists precisely to catch a
/// future emitter that forgets the choice. A direct call is exactly the caller
/// it is guarding against.
#[test]
#[should_panic(expected = "does not fit one word")]
fn a_set_wider_than_one_word_cannot_be_answered_in_one_word() {
    let filter = SetPrefilter::new(&["a"], &[0], INLINE_PATTERNS + 1, false);
    let _ = filter.presence_word(b"a");
}

/// The same call at exactly the boundary must be fine, so the test above is
/// pinning the boundary and not merely the existence of an assertion.
#[test]
fn a_set_that_fills_one_word_exactly_is_answered_in_one_word() {
    let filter = SetPrefilter::new(&["a"], &[0], INLINE_PATTERNS, false);
    assert_eq!(
        filter.presence_word(b"a"),
        1,
        "pattern 0's needle is present and no other pattern's is"
    );
}
