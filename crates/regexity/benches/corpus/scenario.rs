#![expect(
    clippy::allow_attributes,
    reason = "benchmark and test consumers read different metadata fields"
)]

/// One workload in the unified performance benchmark.
#[cfg_attr(
    test,
    allow(dead_code, reason = "parity tests do not read report metadata")
)]
pub(crate) struct Scenario {
    /// Criterion benchmark id / report row name.
    pub(crate) name: &'static str,
    /// The report section this belongs to.
    pub(crate) group: &'static str,
    /// One line on what this case exercises, for the report.
    pub(crate) about: &'static str,
    /// A human-readable size of the effective haystack, e.g. `"878.0 KB"`.
    pub(crate) size: &'static str,
    /// The input, shared for the process.
    pub(crate) input: fn() -> &'static str,
    /// This crate's arm.
    pub(crate) ours: fn(&str) -> usize,
    /// The `regex` crate doing the identical job.
    pub(crate) theirs: fn(&str) -> usize,
}
