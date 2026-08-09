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
regex!(Balanced, r"^(\((?:[^()]++|(?1))*+\))$", dialect = Pcre);
regex!(SubCall, r"(a(.)c)(?1)", dialect = Pcre);
regex!(NullableCall, r"^(a?)(?1){3}$", dialect = Pcre);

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
    let _ = Balanced.is_match(input);
    (is, n, parts, replaced)
}

/// Match a recursively balanced parenthesized string.
#[must_use]
pub fn balanced(input: &str) -> bool {
    Balanced.is_match(input)
}

/// Return the nested capture after a subroutine call has restored it.
#[must_use]
pub fn subroutine_capture(input: &str) -> Option<&str> {
    SubCall
        .captures(input)?
        .get(2)
        .map(|capture| capture.as_str())
}

/// Match a nullable subroutine without zero-progress re-entry.
#[must_use]
pub fn nullable_subroutine(input: &str) -> bool {
    NullableCall.is_match(input)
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
