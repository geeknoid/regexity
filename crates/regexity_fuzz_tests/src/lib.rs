//! Differential fuzzing for `regexity`, with hard guards against runaway
//! resource use.
//!
//! # Design
//!
//! `regexity` compiles patterns at **build time**, so a runtime fuzzer cannot
//! synthesise new pattern text. Instead:
//!
//! * `build.rs` compiles a bounded pool of randomly generated patterns
//!   (see `gen.rs`) into real `regexity` matchers.
//! * Bolero fuzzes the pair `(pattern_index, haystack)` at runtime, so the
//!   search still covers the joint pattern × input space, with the pattern axis
//!   sampled rather than mutated.
//! * Each result is diffed against an oracle: the `regex` crate for patterns it
//!   can parse, `fancy-regex` for backtracking-only constructs.
//!
//! # Runaway protection
//!
//! Neither engine under test is linear-time. `regexity` explicitly offers **no
//! linear-time guarantee** (`docs/DESIGN.md`, "Consequences of the design")
//! and `fancy-regex`
//! backtracks, so a generated pattern such as `(a*)*b` can cost time exponential
//! in the haystack length.
//!
//! Protection is layered, because no single mechanism covers every case:
//!
//! | Layer | Guards against | Where |
//! |---|---|---|
//! | Depth + node budget | pattern size explosion | `gen.rs` |
//! | Repetition cap (`{0,3}`) | blowup from large counted repeats | `gen.rs` |
//! | Haystack cap ([`MAX_HAYSTACK`]) | exponential cost in input length | here |
//! | `backtrack_limit` | `fancy-regex` oracle runaway | `Case::fancy_oracle` |
//! | Watchdog: wall-clock | infinite / exponential loops | [`watchdog`] |
//! | Watchdog: RSS | memory exhaustion | [`watchdog`] |
//!
//! The haystack cap matters most: backtracking cost is exponential in *input*
//! length, so bounding it to a few dozen bytes keeps even pathological patterns
//! finishing in milliseconds. The watchdog is the backstop that turns a missed
//! case into a clean, diagnosable abort instead of a dead machine.
//!
//! Crucially the watchdog runs under plain `cargo test`, so the protection does
//! not depend on libFuzzer's `-timeout` / `-rss_limit_mb`.

#![expect(
    clippy::expect_used,
    reason = "test-only harness: a failure to build the watchdog or oracles is \
              unrecoverable and should abort the run loudly"
)]
#![allow(
    missing_docs,
    missing_debug_implementations,
    clippy::must_use_candidate,
    clippy::panic,
    clippy::struct_excessive_bools,
    clippy::option_option,
    clippy::cast_possible_truncation,
    clippy::semicolon_outside_block,
    clippy::match_same_arms,
    clippy::if_then_some_else_none,
    clippy::too_many_lines,
    reason = "differential fuzz harness, not published API"
)]

pub mod exclusion;

pub mod growth;
pub mod watchdog;

#[path = "engine.rs"]
pub mod external;
mod oracle;

include!(concat!(env!("OUT_DIR"), "/fuzz_generated.rs"));

mod b_case;
mod b_snap;
mod case;
mod checked;
mod configuration;
mod growth_case;
mod input;
mod operation_force_case;
mod push_snap;
mod rtl_case;
mod snap;

pub use b_case::{BCase, byte_oracles_available};
pub use b_snap::{BSnap, bsnap, bsnap_of_regex_oracle};
pub use case::{Case, all_cases};
pub use checked::{
    Checked, check_backend_force, check_backend_force_to, check_byte_backend_force, check_bytes,
    check_bytes_reduce, check_fancy, check_heuristics, check_heuristics_to, check_reduce,
    check_reduce_to, check_regex, check_regex_to, check_rtl_reduce,
};
pub use configuration::{
    BACKTRACK_LIMIT, MAX_HAYSTACK, MAX_HAYSTACK_EXTERNAL, MAX_HAYSTACK_LONG, NARROW_LANES,
    WIDE_LANES,
};
pub use growth_case::GrowthCase;
pub use input::project;
pub use operation_force_case::{OperationForceCase, OperationForceDecline};
pub use push_snap::{PushSnap, push_snap};
pub use rtl_case::RtlCase;
pub use snap::{Core, Snap, regex_snap, snap, snap_of_regex_case};
