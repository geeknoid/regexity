//! SIMD byte-class scanning primitives for generated matchers.
//!
//! This module is the **only** place in the crate that uses `unsafe`: the rest of
//! the crate is `#![deny(unsafe_code)]` and this module is gated with
//! `#[allow(unsafe_code)]`. Targets without a SIMD backend transparently use the
//! scalar path.
//!
//! # Scope of `unsafe`
//!
//! Every `unsafe` block in this module is restricted to three narrow surfaces:
//!
//! - Runtime CPU-feature dispatch into `#[target_feature]` functions once the
//!   corresponding feature check has succeeded.
//! - Unaligned SIMD vector loads and pointer-offset arithmetic over slices whose
//!   bounds are checked before entering the SIMD loop (or discharged via `&[u8; N]`
//!   chunks).
//! - Unaligned SIMD stores into fixed-size stack buffers (such as ASCII case
//!   folding helpers).
//!
//! All safe wrappers are validated against a scalar reference implementation by
//! the property tests in this module.

mod alternation_candidates;
mod ascii_pair_set;
mod backend;
mod byte_class;
mod byte_search;
#[path = "fixed_byte_set_scanner.rs"]
mod byte_set;
mod ci_substring;
mod ci_teddy;
mod class_counter;
mod class_probe_scanner;
mod folded_ascii_pair;
mod pair_set_scanner;
mod paired_byte_candidates;
mod probe_scanner;
mod range_scanner;
#[cfg(test)]
mod rng;
#[cfg(test)]
mod test_alphabet;

#[cfg(regexity_backend)]
pub use backend::selected_backend_name;

pub use alternation_candidates::{AlternationCandidates, BranchNeedle};
pub use ascii_pair_set::AsciiPairSet;
pub use byte_class::ByteClass;
pub(crate) use byte_class::{ascii_edge_pair_count, ascii_mask_prefix_len};
pub(crate) use byte_search::{
    byte_mask_short, byte_set_window, find_non_ascii_or_byte, memchr, memchr_or_len, memchr2,
    memchr2_or_len, memchr3, memchr3_or_len, memrchr,
};
pub use byte_search::{contains_ascii_range, is_ascii};
pub(crate) use byte_set::byte_count_reaches;
pub use byte_set::{
    FixedByteSetMatches, FixedByteSetScanner, count_byte, count_byte_set, count_repeated_byte_runs,
    find_byte_set,
};
pub use ci_substring::CiSubstring;
pub use ci_teddy::CiTeddy;
pub use class_counter::{ClassCounter, LeadPairs, NonAsciiMembers};
pub use class_probe_scanner::ClassProbeScanner;
pub use folded_ascii_pair::find_folded_ascii_pair;
pub(crate) use folded_ascii_pair::find_folded_ascii_pair_dynamic;
pub(crate) use pair_set_scanner::PairSetScanner;
pub use paired_byte_candidates::PairedByteCandidates;
pub use probe_scanner::ProbeScanner;
pub(crate) use probe_scanner::find_folded_byte_probes;
pub(crate) use range_scanner::find_ascii_long_word;
pub use range_scanner::{RangeScanner, find_ascii_word_end, find_ascii_word_start_in_range};
