//! Public captures contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    reason = "test/bench/example code"
)]

use regexity::CaptureNames;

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
