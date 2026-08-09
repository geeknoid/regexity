//! Smoke test that generated matchers work in a `no_std` + `alloc` crate. Build
//! with `cargo build -p regexity_nostd_tests` (do not unify with std-enabling
//! crates) and run with `cargo test -p regexity_nostd_tests`.
//!
//! `no_std` is conditional on `not(test)` because a `#[test]` harness needs
//! `std`. That costs nothing: the guarantee this crate exists to make is that
//! the matchers *compile and link* without `std`, and that is what the plain
//! `cargo build` above proves. What `cfg(test)` buys is the other half --
//! actually **running** them. `regexity` is depended on with
//! `default-features = false` either way, so even under `cargo test` the
//! matchers are the `no_std` ones, down to the `OnceLock` shim that backs every
//! generated matcher's statics and is compiled only when `std` is off.
#![cfg_attr(not(test), no_std)]
#![cfg_attr(
    test,
    allow(
        redundant_imports,
        reason = "the `std` prelude supplies `String`/`Vec` under the test harness, but the `no_std` build needs the explicit `alloc` imports"
    )
)]
// This crate now inherits the workspace lints. It exists only to prove that
// generated matchers compile and run under `no_std` + `alloc`, so the API-shape
// lints that apply to published code do not apply here.
#![allow(
    missing_docs,
    clippy::must_use_candidate,
    reason = "no_std compile-only smoke test, not published API"
)]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;
use regexity::{Regex, regex};

regex!(Num, r"\d{3}-\d{4}");
regex!(Words, r"\w+");
regex!(
    Names,
    r"Sherlock|Holmes|Watson|Irene|Adler",
    case_insensitive
);
regex!(Kv, r"(\w+)=(\w+)");

/// Exercise every generated entry point so nothing is dead-code-eliminated before
/// type-checking.
#[must_use]
pub fn exercise(input: &str) -> (bool, usize, Vec<&str>, String) {
    let is = Num.is_match(input);
    let n = Words.count(input);
    let parts = Words.split(input).collect();
    let replaced = Kv.replace_all(input, "${1}:${2}").into_owned();
    let _ = Names.find(input);
    let _ = Kv.captures(input);
    (is, n, parts, replaced)
}

// The generated push matcher must build in `no_std` too, and its window is an
// inline array rather than anything from `alloc`.
regexity::regex!(NumPush2, r"\d{3}-\d{4}", push);

/// Drives the push matcher without touching `alloc`.
pub fn push_count(blocks: &[&str]) -> usize {
    use regexity::{Push as _, Pushable as _};

    let mut p = NumPush2::pusher();
    let mut n = 0;
    for b in blocks {
        p.push(b, |_| n += 1);
    }
    p.finish(|_| n += 1);
    n
}

#[cfg(test)]
mod tests {
    use super::{exercise, push_count};

    #[test]
    fn every_entry_point_runs_under_no_std() {
        let (is, n, parts, replaced) = exercise("123-4567");
        // `\d{3}-\d{4}` spans the whole input.
        assert!(is);
        // `\w+` matches "123" and "4567" -- the `-` is not a word character.
        assert_eq!(n, 2);
        // Splitting on those two matches leaves the gap between them and an
        // empty piece at each end.
        assert_eq!(parts, ["", "-", ""]);
        // `(\w+)=(\w+)` finds nothing here, so the input comes back untouched.
        assert_eq!(&*replaced, "123-4567");
    }

    #[test]
    fn a_match_split_across_pushed_blocks_is_found_under_no_std() {
        // The single `123-4567` match spans all three blocks, so finding it
        // requires the window to carry bytes across two `push` calls.
        assert_eq!(push_count(&["12", "3-45", "67"]), 1);
        // A match wholly inside one block still works, and one that never
        // completes must not be reported at `finish`.
        assert_eq!(push_count(&["123-4567"]), 1);
        assert_eq!(push_count(&["123-", "456"]), 0);
    }
}
