//! Public search contracts.

#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::unwrap_used,
    clippy::panic,
    clippy::unreadable_literal,
    clippy::field_reassign_with_default,
    clippy::too_long_first_doc_paragraph,
    clippy::missing_panics_doc,
    reason = "test/bench/example code"
)]

use core::iter::FusedIterator;

use regexity::{Haystack, Regex, regex};

regex!(Kv, r"(\w+)=(\w+)");

regex!(Word, r"\w+");

regex!(Rtl, r"(\w)\d", right_to_left, dialect = DotNet);

/// Both match iterators must be usable where a [`FusedIterator`] bound is
/// required, for every haystack type and in both directions.
///
/// This is a compile-time assertion: it is the bound itself that is under test,
/// so the body only has to be instantiated, not run. The behavioural half is
/// `both_match_iterators_keep_yielding_none` below.
const _: fn() = || {
    fn assert_fused<I: FusedIterator>(_: I) {}

    // Generic over the haystack, so this holds for `[u8]` as much as for `str`
    // without needing a byte-mode pattern to instantiate it.
    fn over<H: Haystack + ?Sized, R: Regex<H> + ?Sized>(re: &R, h: &H) {
        assert_fused(re.find_iter(h));
        assert_fused(re.captures_iter(h));
    }

    over(&Word, "");
    over(&Rtl, "");
};

/// The contract [`FusedIterator`] states, in both directions: the right-to-left
/// iterators take a different code path (a materialized `vec::IntoIter`) from
/// the forward ones (a latching cursor), so both need exercising.
#[test]
fn both_match_iterators_keep_yielding_none() {
    let mut finds = Word.find_iter("one two");
    assert_eq!(finds.by_ref().count(), 2);
    for _ in 0..3 {
        assert!(finds.next().is_none());
    }

    let mut caps = Kv.captures_iter("a=1 b=2");
    assert_eq!(caps.by_ref().count(), 2);
    for _ in 0..3 {
        assert!(caps.next().is_none());
    }

    let mut rtl = Rtl.find_iter("a1 b2");
    assert_eq!(rtl.by_ref().count(), 2);
    for _ in 0..3 {
        assert!(rtl.next().is_none());
    }

    let mut rtl_caps = Rtl.captures_iter("a1 b2");
    assert_eq!(rtl_caps.by_ref().count(), 2);
    for _ in 0..3 {
        assert!(rtl_caps.next().is_none());
    }
}
