//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_lookahead_000";
static ENTRIES: [support::Entry; 1usize] = [support::Entry {
    local: 0usize,
    index: 467usize,
    id: "541de0b478855ec5",
    pattern: "'(?i:[sdmt]|ll|ve|re)|[^\\r\\n\\p{L}\\p{N}]?+\\p{L}+|\\p{N}{1,3}| ?[^\\s\\p{L}\\p{N}]++[\\r\\n]*|\\s*[\\r\\n]|\\s+(?!\\S)",
    engine: "Rust regex",
    url: "https://github.com/Systemcluster/kitoken/blob/11b655924c8e2a5d51fa3dc6d374bf75d2eada29/src/convert/tiktoken.rs#L215",
    dialect: "rust",
    native: None,
    rust: None,
    native_compilation: support::Compilation {
        status: "not-compiled",
        error: Some(
            "parse error at 102: lookahead `(?=...)` / `(?!...)` is not part of the Rust dialect (available in the DotNet, Pcre, JavaScript, Python, Java dialects; select one with `dialect = DotNet` in the macro, or `.dialect(Dialect::DotNet)` on the builder)",
        ),
    },
    rust_compilation: support::Compilation {
        status: "not-applicable",
        error: None,
    },
    reference_error: Some(
        "regex parse error:\n    '(?i:[sdmt]|ll|ve|re)|[^\\r\\n\\p{L}\\p{N}]?+\\p{L}+|\\p{N}{1,3}| ?[^\\s\\p{L}\\p{N}]++[\\r\\n]*|\\s*[\\r\\n]|\\s+(?!\\S)\n                                                                                                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
    ),
    inputs: OnceLock::new(),
    reference: OnceLock::new(),
}];
fn run_benchmarks() {
    support::print_inventory(GROUP_NAME, &ENTRIES);
    eprintln!("{GROUP_NAME}: no enabled implementation; no runtime measurements");
}
fn main() {
    if !support::handle_command(GROUP_NAME, &ENTRIES) {
        run_benchmarks();
    }
}
