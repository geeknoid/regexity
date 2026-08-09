//! Run the attribution harness's input/model tests under the standard test runner.

#[expect(
    dead_code,
    reason = "only the benchmark input tests run in this integration target"
)]
#[path = "../../benches/p12_family_attribution.rs"]
mod attribution;
