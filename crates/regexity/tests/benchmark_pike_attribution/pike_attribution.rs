//! Run the Pike attribution input tests under the standard test runner.

#[expect(
    dead_code,
    reason = "this integration target executes the included benchmark's attribution tests"
)]
#[path = "../../benches/pike_attribution.rs"]
mod attribution;
