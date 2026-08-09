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
#![allow(
    missing_docs,
    clippy::must_use_candidate,
    reason = "no_std compile-only smoke test, not published API"
)]

extern crate alloc;

mod smoke;
pub use smoke::{balanced, exercise, nullable_subroutine, push_count, subroutine_capture};
