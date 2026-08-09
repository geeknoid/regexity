//! Run the public Count attribution input tests under the standard test runner.

#[expect(
    dead_code,
    reason = "only the benchmark input tests run in this integration target"
)]
#[path = "../../benches/pike_count_attribution.rs"]
mod attribution;
