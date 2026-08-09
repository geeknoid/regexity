//! Feature-level Criterion and instruction-count benchmarks.

#![expect(
    dead_code,
    reason = "this benchmark does not use the shared registry's parity-only metadata and reference compiler"
)]

include!("features/harness.rs");
