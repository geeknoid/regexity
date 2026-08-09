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

use regexity::_private::helpers::{INLINE_PATTERNS, SetPrefilter};
use regexity::{Haystack, Regex, regex};

regex!(Pair, r"(\d+)-(\d+)");
regex!(Named, r"(?<num>\d+)");
// The branches have different participating capture counts, so extraction is
// invalid for this pattern even when the capturing branch matches.
regex!(Optional, r"(?:(a)|b)");
regex!(Alternating, r"(a)|(b)");
regex!(Multi, r"\p{L}+");

// ---------------------------------------------------------------------------
// `Captures::extract` -- captures.rs
// ---------------------------------------------------------------------------

/// `N` must equal the static participating count minus the overall match.
#[test]
#[should_panic(expected = "pattern has 2 participating explicit groups, but 1 were requested")]
fn extract_with_the_wrong_group_count_panics() {
    assert_eq!(Pair.static_captures_len(), Some(3));
    let caps = Pair.captures("10-20").expect("the pattern matches");
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "10"
    );
    assert_eq!(
        caps.get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "20"
    );
    let _: (&str, [&str; 1]) = caps.extract();
}

#[test]
fn extract_with_the_correct_group_count_succeeds() {
    assert_eq!(Pair.static_captures_len(), Some(3));
    let caps = Pair.captures("10-20").expect("the pattern matches");
    assert_eq!(caps.extract::<2>(), ("10-20", ["10", "20"]));
}

#[test]
#[should_panic(expected = "pattern does not have a static capture count")]
fn extract_with_variable_count_rejects_a_participating_branch() {
    assert_eq!(Optional.static_captures_len(), None);
    let caps = Optional.captures("a").expect("the `a` branch matches");
    assert_eq!(caps.len(), 2);
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a"
    );
    let _: (&str, [&str; 1]) = caps.extract();
}

#[test]
#[should_panic(expected = "pattern does not have a static capture count")]
fn extract_with_variable_count_rejects_a_nonparticipating_branch() {
    assert_eq!(Optional.static_captures_len(), None);
    let caps = Optional.captures("b").expect("the `b` branch matches");
    assert_eq!(caps.len(), 2);
    assert!(caps.get(1).is_none());
    let _: (&str, [&str; 1]) = caps.extract();
}

/// Fixed participation permits absent slots; extraction skips them in index order.
#[test]
fn extract_with_fixed_count_skips_nonparticipating_slots() {
    assert_eq!(Alternating.captures_len(), 3);
    assert_eq!(Alternating.static_captures_len(), Some(2));
    for (text, present, absent) in [("a", 1, 2), ("b", 2, 1)] {
        let caps = Alternating.captures(text).expect("the branch matches");
        assert_eq!(caps.len(), 3);
        assert_eq!(
            caps.get(present)
                .expect("test fixture must compile or produce the expected match")
                .as_str(),
            text
        );
        assert!(caps.get(absent).is_none());
        assert_eq!(caps.extract::<1>(), (text, [text]));
    }
}

#[test]
#[should_panic(expected = "pattern has 1 participating explicit groups, but 2 were requested")]
fn extract_with_fixed_count_rejects_slot_count_on_first_branch() {
    assert_eq!(Alternating.static_captures_len(), Some(2));
    let caps = Alternating.captures("a").expect("the `a` branch matches");
    assert_eq!(caps.len(), 3);
    assert_eq!(
        caps.get(1)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "a"
    );
    assert!(caps.get(2).is_none());
    let _: (&str, [&str; 2]) = caps.extract();
}

#[test]
#[should_panic(expected = "pattern has 1 participating explicit groups, but 2 were requested")]
fn extract_with_fixed_count_rejects_slot_count_on_second_branch() {
    assert_eq!(Alternating.static_captures_len(), Some(2));
    let caps = Alternating.captures("b").expect("the `b` branch matches");
    assert_eq!(caps.len(), 3);
    assert!(caps.get(1).is_none());
    assert_eq!(
        caps.get(2)
            .expect("test fixture must compile or produce the expected match")
            .as_str(),
        "b"
    );
    let _: (&str, [&str; 2]) = caps.extract();
}

#[test]
#[should_panic(expected = "a requested capture group did not participate")]
fn extract_with_inconsistent_generated_metadata_panics() {
    assert_eq!(Optional.static_captures_len(), None);
    let caps = Optional.captures("b").expect("the `b` branch matches");
    assert!(caps.get(1).is_none());
    // Deliberately violate generated metadata to reach the defensive guard.
    // The hidden setter is not an endorsement of overriding counts in user code.
    let caps = caps.with_static_captures_len(Some(2));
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
    regexity::_private::helpers::check_start(MID_CHAR, 1);
}

/// The control for the whole group: byte 3 *is* a boundary, so none of this is
/// an assertion that `*_at` panics on every index.
#[test]
fn a_boundary_start_does_not_panic() {
    regexity::_private::helpers::check_start(MID_CHAR, 3);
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
