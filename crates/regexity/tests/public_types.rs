#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]
//! Unit-level tests for the small public types, exercised the way a consumer
//! reaches them.
//!
//! These live here rather than beside their types because they need nothing the
//! crate does not already export. The tests that stayed in `src/` are the ones
//! that genuinely reach private internals -- `Captures`'s inline/heap `Groups`
//! representation, for instance -- and moving those would mean widening
//! visibility to suit a test.

use regexity::{CaptureNames, Haystack, SetMatches};

const NAMES: &[Option<&str>] = &[None, Some("key"), None, Some("val")];

#[test]
fn capture_names_yields_names_in_group_order() {
    let it = CaptureNames::from_slice(NAMES);
    assert_eq!(it.collect::<Vec<_>>(), NAMES);
}

#[test]
fn capture_names_is_exact_size_clone_and_debug() {
    let mut it = CaptureNames::from_slice(NAMES);
    assert_eq!(it.len(), 4);
    // `Clone` restarts independently of the original.
    let restart = it.clone();
    assert_eq!(it.next(), Some(None));
    assert_eq!(it.len(), 3);
    assert_eq!(restart.len(), 4);
    // The type is nameable *and* `Debug`, which is the whole point of it
    // existing rather than an opaque `impl Trait`.
    let named: CaptureNames<'_> = restart;
    assert!(!format!("{named:?}").is_empty());
}

#[test]
fn capture_names_is_fused_and_double_ended() {
    let mut it = CaptureNames::from_slice(NAMES);
    assert_eq!(it.next_back(), Some(Some("val")));
    assert_eq!(it.len(), 3);

    let mut empty = CaptureNames::from_slice(&[]);
    assert_eq!(empty.next(), None);
    // Fused: still `None` after exhaustion.
    assert_eq!(empty.next(), None);
    assert_eq!(empty.len(), 0);
}

#[test]
fn set_matches_set_is_idempotent_and_ignores_out_of_range_indices() {
    let mut m = SetMatches::new(2);
    assert!(!m.matched_any());
    // An index past the end is ignored rather than panicking or widening.
    m.set(2);
    assert!(!m.matched_any());
    m.set(0);
    assert!(m.matched_any());
    // Setting the same slot again is a no-op.
    m.set(0);
    assert_eq!(m.iter().collect::<Vec<_>>(), vec![0]);
}

/// `[u8]` must remain a usable haystack kind or `regexity::bytes`'s aliases stop
/// meaning anything. The bound is checked when this compiles.
#[test]
fn byte_slices_are_a_haystack_kind() {
    fn assert_haystack<H: ?Sized + Haystack>() {}
    assert_haystack::<[u8]>();
}

/// The three iterators that already implement [`FusedIterator`] must keep doing
/// so. Deleting any one of these impls compiles and passes the whole suite
/// otherwise, since fused *behaviour* is unaffected -- only the bound is lost,
/// and only generic callers notice.
///
/// The other two public iterators, `Matches` and `CaptureMatches`, need a
/// compiled pattern to name, so their bound is asserted in `api_surface.rs`
/// alongside the `regex!` instances that already exist there.
const _: fn() = || {
    fn assert_fused<I: core::iter::FusedIterator>(_: I) {}

    // Generic over the haystack, so this holds for `[u8]` as much as for `str`.
    fn sub_captures<H: Haystack + ?Sized>(c: &regexity::Captures<'_, H>) {
        assert_fused(c.iter());
    }

    assert_fused(CaptureNames::from_slice(NAMES));
    assert_fused(SetMatches::new(2).iter());
    let _ = sub_captures::<str>;
};
