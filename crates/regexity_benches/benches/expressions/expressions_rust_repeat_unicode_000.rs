//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_000";
regexity::regex!(Native0, "(\\s*\\(Build [^)]*[0-9]\\))", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "(?m)(?P<outer>\\$\\{\\s*(?P<inner>.*?)\\s*})",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "(?i)(Bearer\\s+)[A-Za-z0-9\\-_.]{20,}",
    dialect = Rust
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "(?i)(bearer\\s+)\\S+", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "(?i)(https?://[^\\s`#]+)#[^\\s`]+", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)(api[_-]?key[=:\\s]+)\\S+", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "([?&][^=\\s&`]+)=[^&#\\s`]+", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "([A-Za-z_][A-Za-z0-9_]*)\\s*\\(", dialect = Rust);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "([A-Za-z_][A-Za-z0-9_-]*)=\"([^\"]*)\"",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "([a-zA-Z][a-zA-Z0-9+\\-.]*://)[^/\\s@]+@",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(\\w+\\*{0,2})\\s+(\\w+)", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "([^\\\\](\\\\\\\\)*)\\\\[\\n\\r][[:space:]]*",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(\\n\\s*})(\\n\\s{0,8}[^} ])", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(\\n\\s*})(\\r\\n\\s{0,8}[^} ])", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "(<\\s*a[^>]*>).*?<\\s*/\\s*a>", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(tauri\\s*::\\s*Builder\\s*::\\s*default\\(\\))(\\s*)",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "(['\"])([-()\\w '\"]+)(['\"])", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(\\w+)\\s+Q6_\\w+\\(([^)]*)\\)", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "(\\d+)\\s*([a-z]+)", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?P<name>[^@]+)@(?P<realm>[^@]+)", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(\\w+)=([^\\s]+)", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(\\w+)\\.(\\w+)\\s*\\(", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "(\\d+) \\w+\\(\\-\\)", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "(\\d+) \\w+\\(\\+\\)", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "(.*),(.*)", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "([\\s,/\\(])(--?[A-Za-z§][\\w\\-=]*)",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)function\\s+\\w+\\s*\\([^)]*\\)\\s*\\{[^}]*\\}",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "[fF][aA][cC][eE][bB][oO][oO][kK].*(?:.{0,42})",
    dialect = Rust
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "[tT][wW][iI][tT][tT][eE][rR].*[0-9a-zA-Z]{35,44}",
    dialect = Rust
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?i)Average duration[^0-9]*([0-9.]+)\\s*ms",
    dialect = Rust
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "(?i)Bearer\\s+\\S+", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "(?i)bearer\\s+[a-zA-Z0-9._-]+", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14426usize,
        id: "f79bb1ba531acf1d",
        pattern: "(\\s*\\(Build [^)]*[0-9]\\))",
        engine: "Rust regex",
        url: "https://github.com/gusquadri/zed/blob/42e7811d4536ea284078d5461bbd45fd0b589dd8/crates/client/src/telemetry.rs#L104",
        dialect: "rust",
        native: Some(native_count_0),
        rust: Some(native_count_0),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 14312usize,
        id: "bedc4169c97da4b4",
        pattern: "(?m)(?P<outer>\\$\\{\\s*(?P<inner>.*?)\\s*})",
        engine: "Rust regex",
        url: "https://github.com/matter-labs/foundry-zksync/blob/363eaf2401ab7beb77a02a38145323011a2dc39a/crates/config/src/resolve.rs#L8",
        dialect: "rust",
        native: Some(native_count_1),
        rust: Some(native_count_1),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 14856usize,
        id: "1d075a4ccec001b4",
        pattern: "(?i)(Bearer\\s+)[A-Za-z0-9\\-_.]{20,}",
        engine: "Rust regex",
        url: "https://github.com/substrate-platform/superscalar/blob/eb60d38945e84f005978889e8e33b2510edf75ae/asp/crates/asp-worker-shell-exec/src/customization_runner.rs#L69",
        dialect: "rust",
        native: Some(native_count_2),
        rust: Some(native_count_2),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 14082usize,
        id: "360c12e4b62b67c0",
        pattern: "(?i)(bearer\\s+)\\S+",
        engine: "Rust regex",
        url: "https://github.com/tinyhumansai/openhuman/blob/f86c53b1e13d8efe170eae8f787b71ac8a260205/src/core/log_redaction.rs#L18",
        dialect: "rust",
        native: Some(native_count_3),
        rust: Some(native_count_3),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 14094usize,
        id: "0636b56238010ed3",
        pattern: "(?i)(https?://[^\\s`#]+)#[^\\s`]+",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L122",
        dialect: "rust",
        native: Some(native_count_4),
        rust: Some(native_count_4),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 14083usize,
        id: "b6696ba76971caf2",
        pattern: "(?i)(api[_-]?key[=:\\s]+)\\S+",
        engine: "Rust regex",
        url: "https://github.com/tinyhumansai/openhuman/blob/f86c53b1e13d8efe170eae8f787b71ac8a260205/src/core/log_redaction.rs#L21",
        dialect: "rust",
        native: Some(native_count_5),
        rust: Some(native_count_5),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 14093usize,
        id: "552065bdebb2322e",
        pattern: "([?&][^=\\s&`]+)=[^&#\\s`]+",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L117",
        dialect: "rust",
        native: Some(native_count_6),
        rust: Some(native_count_6),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 14620usize,
        id: "abb04ffcd180ed2d",
        pattern: "([A-Za-z_][A-Za-z0-9_]*)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/IBMark/verum/blob/c5e5a83dfdf85ed8d8dc21cd42c285a09201833c/crates/verum-lumen/src/taint.rs#L266",
        dialect: "rust",
        native: Some(native_count_7),
        rust: Some(native_count_7),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 14434usize,
        id: "13d3b9cc57a31e17",
        pattern: "([A-Za-z_][A-Za-z0-9_-]*)=\"([^\"]*)\"",
        engine: "Rust regex",
        url: "https://github.com/KimaniDJ11/Vox-Jot/blob/ae414912177807de4b106d28e1ca8b75e4648f45/src-tauri/src/commands/story_studio.rs#L61",
        dialect: "rust",
        native: Some(native_count_8),
        rust: Some(native_count_8),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 14310usize,
        id: "d78081df72e3f249",
        pattern: "([a-zA-Z][a-zA-Z0-9+\\-.]*://)[^/\\s@]+@",
        engine: "Rust regex",
        url: "https://github.com/agent-of-empires/agent-of-empires/blob/1929ce52a66ff2b4fdb19e8e0e18c7d6fc62711c/src/git/worktree.rs#L29",
        dialect: "rust",
        native: Some(native_count_9),
        rust: Some(native_count_9),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 14192usize,
        id: "a1e529dfb4bc9ef1",
        pattern: "(\\w+\\*{0,2})\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/library/stdarch/crates/stdarch-gen-hexagon/src/scalar.rs#L311",
        dialect: "rust",
        native: Some(native_count_10),
        rust: Some(native_count_10),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 2514usize,
        id: "c5d69318d5a918d7",
        pattern: "([^\\\\](\\\\\\\\)*)\\\\[\\n\\r][[:space:]]*",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rustfmt/blob/138684c5526224e58f8850d7995b2214ec3440e0/src/string.rs#L76",
        dialect: "rust",
        native: Some(native_count_11),
        rust: Some(native_count_11),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 2796usize,
        id: "441a56597613cf59",
        pattern: "(\\n\\s*})(\\n\\s{0,8}[^} ])",
        engine: "Rust regex",
        url: "https://github.com/oxidecomputer/progenitor/blob/e1166913fb81069ac8e183e49f81962505d73cfa/progenitor-impl/src/lib.rs#L672",
        dialect: "rust",
        native: Some(native_count_12),
        rust: Some(native_count_12),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 2797usize,
        id: "ba77b76083b9c66b",
        pattern: "(\\n\\s*})(\\r\\n\\s{0,8}[^} ])",
        engine: "Rust regex",
        url: "https://github.com/oxidecomputer/progenitor/blob/e1166913fb81069ac8e183e49f81962505d73cfa/progenitor-impl/src/lib.rs#L675",
        dialect: "rust",
        native: Some(native_count_13),
        rust: Some(native_count_13),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 790usize,
        id: "9afa56d22db78231",
        pattern: "(<\\s*a[^>]*>).*?<\\s*/\\s*a>",
        engine: "Rust regex",
        url: "https://github.com/getzola/zola/blob/5835ee8ea605ae7bc6a8dba28f032233a6c00b43/components/markdown/src/markdown.rs#L40",
        dialect: "rust",
        native: Some(native_count_14),
        rust: Some(native_count_14),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 14123usize,
        id: "94dc72c32a3ffd04",
        pattern: "(tauri\\s*::\\s*Builder\\s*::\\s*default\\(\\))(\\s*)",
        engine: "Rust regex",
        url: "https://github.com/tauri-apps/tauri/blob/dd6befda925845fc74ca595d6d42de6c49580dd8/crates/tauri-cli/src/add.rs#L144",
        dialect: "rust",
        native: Some(native_count_15),
        rust: Some(native_count_15),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 14413usize,
        id: "5a5b052faab59b11",
        pattern: "(['\"])([-()\\w '\"]+)(['\"])",
        engine: "Rust regex",
        url: "https://github.com/ismh16/PCBA-Dataset/blob/6ce9e2d6a50bfac0c438d9cca661db0aeeea7945/YOLOv8_Lightweight/examples/YOLOv8-ONNXRuntime-Rust/src/ort_backend.rs#L441",
        dialect: "rust",
        native: Some(native_count_16),
        rust: Some(native_count_16),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 14191usize,
        id: "bb72193eb01e7803",
        pattern: "(\\w+)\\s+Q6_\\w+\\(([^)]*)\\)",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/library/stdarch/crates/stdarch-gen-hexagon/src/scalar.rs#L310",
        dialect: "rust",
        native: Some(native_count_17),
        rust: Some(native_count_17),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 2751usize,
        id: "668cd09b0af7b766",
        pattern: "(\\d+)\\s*([a-z]+)",
        engine: "Rust regex",
        url: "https://github.com/helix-editor/helix/blob/079a789e8cb08ead67f19e1971a1b7438b37354b/helix-core/src/history.rs#L331",
        dialect: "rust",
        native: Some(native_count_18),
        rust: Some(native_count_18),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 14297usize,
        id: "298895dac3b47217",
        pattern: "(?P<name>[^@]+)@(?P<realm>[^@]+)",
        engine: "Rust regex",
        url: "https://github.com/kanidm/kanidm/blob/6666b8f692d3c176d8854d44e8af7236409aa65d/server/lib/src/value.rs#L50",
        dialect: "rust",
        native: Some(native_count_19),
        rust: Some(native_count_19),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 14126usize,
        id: "78041e503ff7594e",
        pattern: "(\\w+)=([^\\s]+)",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/ai/agent/util.rs#L31",
        dialect: "rust",
        native: Some(native_count_20),
        rust: Some(native_count_20),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 14351usize,
        id: "f6476ba166e33d62",
        pattern: "(\\w+)\\.(\\w+)\\s*\\(",
        engine: "Rust regex",
        url: "https://github.com/pinoox/neuromesh/blob/0748fe05c36ffcd75d1c1490f68ee815f5f6d915/crates/neuromesh-parser/src/vue.rs#L145",
        dialect: "rust",
        native: Some(native_count_21),
        rust: Some(native_count_21),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 2725usize,
        id: "ed3574da24ce44f5",
        pattern: "(\\d+) \\w+\\(\\-\\)",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/git_metrics.rs#L363",
        dialect: "rust",
        native: Some(native_count_22),
        rust: Some(native_count_22),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 2724usize,
        id: "fe521ada2e702aeb",
        pattern: "(\\d+) \\w+\\(\\+\\)",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/git_metrics.rs#L362",
        dialect: "rust",
        native: Some(native_count_23),
        rust: Some(native_count_23),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 14374usize,
        id: "75daf3d5ec273771",
        pattern: "(.*),(.*)",
        engine: "Rust regex",
        url: "https://github.com/nbrenwald/advent-of-code/blob/95e4fa72ad3c76393515b0523a1784f86c869eee/2024/day18/src/main.rs#L21",
        dialect: "rust",
        native: Some(native_count_24),
        rust: Some(native_count_24),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 2423usize,
        id: "bd0925587c6ff29c",
        pattern: "([\\s,/\\(])(--?[A-Za-z§][\\w\\-=]*)",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/util.rs#L60",
        dialect: "rust",
        native: Some(native_count_25),
        rust: Some(native_count_25),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 14278usize,
        id: "d4c020634f70e7b9",
        pattern: "(?i)function\\s+\\w+\\s*\\([^)]*\\)\\s*\\{[^}]*\\}",
        engine: "Rust regex",
        url: "https://github.com/xberg-io/xberg/blob/3025e8cbb22bd653443428a4ac352489a7f9b831/crates/xberg/src/text/quality.rs#L44",
        dialect: "rust",
        native: Some(native_count_26),
        rust: Some(native_count_26),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 6212usize,
        id: "40146bb199b3dc69",
        pattern: "[fF][aA][cC][eE][bB][oO][oO][kK].*(?:.{0,42})",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L219",
        dialect: "rust",
        native: Some(native_count_27),
        rust: Some(native_count_27),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 6220usize,
        id: "44a1d0ee1fbf51ed",
        pattern: "[tT][wW][iI][tT][tT][eE][rR].*[0-9a-zA-Z]{35,44}",
        engine: "Rust regex",
        url: "https://github.com/biomejs/biome/blob/e2fc03669886732ac9c768aa00f3ffae46241848/crates/biome_js_analyze/src/lint/security/no_secrets.rs#L216",
        dialect: "rust",
        native: Some(native_count_28),
        rust: Some(native_count_28),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 1479usize,
        id: "18dc1d66885a6dda",
        pattern: "(?i)Average duration[^0-9]*([0-9.]+)\\s*ms",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/cmd/src/bin/query_regression_runner/remote/read_bench.rs#L309",
        dialect: "rust",
        native: Some(native_count_29),
        rust: Some(native_count_29),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 14342usize,
        id: "1e2836c1566faceb",
        pattern: "(?i)Bearer\\s+\\S+",
        engine: "Rust regex",
        url: "https://github.com/OpenAgentsInc/openagents/blob/5f53c8baa780ea2078a6ec23df10796c34e7f0ac/crates/openagents-cli/src/computer.rs#L871",
        dialect: "rust",
        native: Some(native_count_30),
        rust: Some(native_count_30),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 14071usize,
        id: "496672a0a7a19a08",
        pattern: "(?i)bearer\\s+[a-zA-Z0-9._-]+",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L522",
        dialect: "rust",
        native: Some(native_count_31),
        rust: Some(native_count_31),
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        reference_error: None,
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_f79bb1ba531acf1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F79BB1BA531ACF1D,
        GROUP_NAME,
        "count_rust_s_build_0_9_f79bb1ba531acf1d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::space_run(args = (8usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::alternating(args = (10usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f79bb1ba531acf1d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f79bb1ba531acf1d)]
    fn native_f79bb1ba531acf1d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f79bb1ba531acf1d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f79bb1ba531acf1d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F79BB1BA531ACF1D,
        GROUP_NAME,
        "count_rust_s_build_0_9_f79bb1ba531acf1d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f79bb1ba531acf1d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f79bb1ba531acf1d)]
    fn reference_f79bb1ba531acf1d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f79bb1ba531acf1d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bedc4169c97da4b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BEDC4169C97DA4B4,
        GROUP_NAME,
        "count_rust_m_p_outer_s_bedc4169c97da4b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bedc4169c97da4b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bedc4169c97da4b4)]
    fn native_bedc4169c97da4b4(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bedc4169c97da4b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bedc4169c97da4b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BEDC4169C97DA4B4,
        GROUP_NAME,
        "count_rust_m_p_outer_s_bedc4169c97da4b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bedc4169c97da4b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bedc4169c97da4b4)]
    fn reference_bedc4169c97da4b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bedc4169c97da4b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1d075a4ccec001b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1D075A4CCEC001B4,
        GROUP_NAME,
        "count_rust_i_bearer_s_a_1d075a4ccec001b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1d075a4ccec001b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1d075a4ccec001b4)]
    fn native_1d075a4ccec001b4(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1d075a4ccec001b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1d075a4ccec001b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1D075A4CCEC001B4,
        GROUP_NAME,
        "count_rust_i_bearer_s_a_1d075a4ccec001b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1d075a4ccec001b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1d075a4ccec001b4)]
    fn reference_1d075a4ccec001b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1d075a4ccec001b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_360c12e4b62b67c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_360C12E4B62B67C0,
        GROUP_NAME,
        "count_rust_i_bearer_s_s_360c12e4b62b67c0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_360c12e4b62b67c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_360c12e4b62b67c0)]
    fn native_360c12e4b62b67c0(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_360c12e4b62b67c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_360c12e4b62b67c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_360C12E4B62B67C0,
        GROUP_NAME,
        "count_rust_i_bearer_s_s_360c12e4b62b67c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_360c12e4b62b67c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_360c12e4b62b67c0)]
    fn reference_360c12e4b62b67c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_360c12e4b62b67c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0636b56238010ed3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0636B56238010ED3,
        GROUP_NAME,
        "count_rust_i_https_s_s_0636b56238010ed3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0636b56238010ed3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0636b56238010ed3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0636b56238010ed3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0636b56238010ed3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0636b56238010ed3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0636b56238010ed3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0636b56238010ed3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0636b56238010ed3)]
    #[bench::space_run(args = (8usize), setup = setup_native_0636b56238010ed3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0636b56238010ed3)]
    #[bench::alternating(args = (10usize), setup = setup_native_0636b56238010ed3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0636b56238010ed3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0636b56238010ed3)]
    fn native_0636b56238010ed3(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0636b56238010ed3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0636b56238010ed3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0636B56238010ED3,
        GROUP_NAME,
        "count_rust_i_https_s_s_0636b56238010ed3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0636b56238010ed3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0636b56238010ed3)]
    fn reference_0636b56238010ed3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0636b56238010ed3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6696ba76971caf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6696BA76971CAF2,
        GROUP_NAME,
        "count_rust_i_api_key_s_b6696ba76971caf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6696ba76971caf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6696ba76971caf2)]
    fn native_b6696ba76971caf2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6696ba76971caf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6696ba76971caf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6696BA76971CAF2,
        GROUP_NAME,
        "count_rust_i_api_key_s_b6696ba76971caf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6696ba76971caf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6696ba76971caf2)]
    fn reference_b6696ba76971caf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6696ba76971caf2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_552065bdebb2322e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_552065BDEBB2322E, GROUP_NAME, "count_rust_s_s_552065bdebb2322e")]
    #[bench::empty(args = (0usize), setup = setup_native_552065bdebb2322e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_552065bdebb2322e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_552065bdebb2322e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_552065bdebb2322e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_552065bdebb2322e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_552065bdebb2322e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_552065bdebb2322e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_552065bdebb2322e)]
    #[bench::space_run(args = (8usize), setup = setup_native_552065bdebb2322e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_552065bdebb2322e)]
    #[bench::alternating(args = (10usize), setup = setup_native_552065bdebb2322e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_552065bdebb2322e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_552065bdebb2322e)]
    fn native_552065bdebb2322e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_552065bdebb2322e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_552065bdebb2322e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_552065BDEBB2322E,
        GROUP_NAME,
        "count_rust_s_s_552065bdebb2322e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_552065bdebb2322e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_552065bdebb2322e)]
    fn reference_552065bdebb2322e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_552065bdebb2322e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_abb04ffcd180ed2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ABB04FFCD180ED2D,
        GROUP_NAME,
        "count_rust_a_za_z_a_abb04ffcd180ed2d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::space_run(args = (8usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::alternating(args = (10usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_abb04ffcd180ed2d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_abb04ffcd180ed2d)]
    fn native_abb04ffcd180ed2d(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_abb04ffcd180ed2d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_abb04ffcd180ed2d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ABB04FFCD180ED2D,
        GROUP_NAME,
        "count_rust_a_za_z_a_abb04ffcd180ed2d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_abb04ffcd180ed2d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_abb04ffcd180ed2d)]
    fn reference_abb04ffcd180ed2d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_abb04ffcd180ed2d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13d3b9cc57a31e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13D3B9CC57A31E17,
        GROUP_NAME,
        "count_rust_a_za_z_a_13d3b9cc57a31e17"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::space_run(args = (8usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::alternating(args = (10usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13d3b9cc57a31e17)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13d3b9cc57a31e17)]
    fn native_13d3b9cc57a31e17(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13d3b9cc57a31e17"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_13d3b9cc57a31e17(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_13D3B9CC57A31E17,
        GROUP_NAME,
        "count_rust_a_za_z_a_13d3b9cc57a31e17"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_13d3b9cc57a31e17)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_13d3b9cc57a31e17)]
    fn reference_13d3b9cc57a31e17(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_13d3b9cc57a31e17"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d78081df72e3f249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D78081DF72E3F249,
        GROUP_NAME,
        "count_rust_a_za_z_a_d78081df72e3f249"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d78081df72e3f249)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d78081df72e3f249)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d78081df72e3f249)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d78081df72e3f249)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d78081df72e3f249)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d78081df72e3f249)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d78081df72e3f249)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d78081df72e3f249)]
    #[bench::space_run(args = (8usize), setup = setup_native_d78081df72e3f249)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d78081df72e3f249)]
    #[bench::alternating(args = (10usize), setup = setup_native_d78081df72e3f249)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d78081df72e3f249)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d78081df72e3f249)]
    fn native_d78081df72e3f249(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d78081df72e3f249"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d78081df72e3f249(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D78081DF72E3F249,
        GROUP_NAME,
        "count_rust_a_za_z_a_d78081df72e3f249"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d78081df72e3f249)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d78081df72e3f249)]
    fn reference_d78081df72e3f249(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d78081df72e3f249"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1e529dfb4bc9ef1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1E529DFB4BC9EF1,
        GROUP_NAME,
        "count_rust_w_0_2_s_a1e529dfb4bc9ef1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1e529dfb4bc9ef1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1e529dfb4bc9ef1)]
    fn native_a1e529dfb4bc9ef1(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1e529dfb4bc9ef1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a1e529dfb4bc9ef1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A1E529DFB4BC9EF1,
        GROUP_NAME,
        "count_rust_w_0_2_s_a1e529dfb4bc9ef1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a1e529dfb4bc9ef1)]
    fn reference_a1e529dfb4bc9ef1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a1e529dfb4bc9ef1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5d69318d5a918d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5D69318D5A918D7,
        GROUP_NAME,
        "count_rust_n_r_space_c5d69318d5a918d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5d69318d5a918d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5d69318d5a918d7)]
    fn native_c5d69318d5a918d7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5d69318d5a918d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5d69318d5a918d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5D69318D5A918D7,
        GROUP_NAME,
        "count_rust_n_r_space_c5d69318d5a918d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5d69318d5a918d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5d69318d5a918d7)]
    fn reference_c5d69318d5a918d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5d69318d5a918d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_441a56597613cf59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_441A56597613CF59,
        GROUP_NAME,
        "count_rust_n_s_n_s_441a56597613cf59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_441a56597613cf59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_441a56597613cf59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_441a56597613cf59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_441a56597613cf59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_441a56597613cf59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_441a56597613cf59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_441a56597613cf59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_441a56597613cf59)]
    #[bench::space_run(args = (8usize), setup = setup_native_441a56597613cf59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_441a56597613cf59)]
    #[bench::alternating(args = (10usize), setup = setup_native_441a56597613cf59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_441a56597613cf59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_441a56597613cf59)]
    fn native_441a56597613cf59(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_441a56597613cf59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_441a56597613cf59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_441A56597613CF59,
        GROUP_NAME,
        "count_rust_n_s_n_s_441a56597613cf59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_441a56597613cf59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_441a56597613cf59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_441a56597613cf59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_441a56597613cf59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_441a56597613cf59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_441a56597613cf59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_441a56597613cf59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_441a56597613cf59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_441a56597613cf59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_441a56597613cf59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_441a56597613cf59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_441a56597613cf59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_441a56597613cf59)]
    fn reference_441a56597613cf59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_441a56597613cf59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ba77b76083b9c66b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BA77B76083B9C66B,
        GROUP_NAME,
        "count_rust_n_s_r_n_ba77b76083b9c66b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ba77b76083b9c66b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ba77b76083b9c66b)]
    fn native_ba77b76083b9c66b(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ba77b76083b9c66b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ba77b76083b9c66b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BA77B76083B9C66B,
        GROUP_NAME,
        "count_rust_n_s_r_n_ba77b76083b9c66b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ba77b76083b9c66b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ba77b76083b9c66b)]
    fn reference_ba77b76083b9c66b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ba77b76083b9c66b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9afa56d22db78231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AFA56D22DB78231,
        GROUP_NAME,
        "count_rust_s_a_s_s_9afa56d22db78231"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9afa56d22db78231)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9afa56d22db78231)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9afa56d22db78231)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9afa56d22db78231)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9afa56d22db78231)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9afa56d22db78231)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9afa56d22db78231)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9afa56d22db78231)]
    #[bench::space_run(args = (8usize), setup = setup_native_9afa56d22db78231)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9afa56d22db78231)]
    #[bench::alternating(args = (10usize), setup = setup_native_9afa56d22db78231)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9afa56d22db78231)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9afa56d22db78231)]
    fn native_9afa56d22db78231(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9afa56d22db78231"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9afa56d22db78231(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AFA56D22DB78231,
        GROUP_NAME,
        "count_rust_s_a_s_s_9afa56d22db78231"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9afa56d22db78231)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9afa56d22db78231)]
    fn reference_9afa56d22db78231(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9afa56d22db78231"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94dc72c32a3ffd04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94DC72C32A3FFD04,
        GROUP_NAME,
        "count_rust_tauri_s_s_builder_94dc72c32a3ffd04"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::space_run(args = (8usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::alternating(args = (10usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94dc72c32a3ffd04)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94dc72c32a3ffd04)]
    fn native_94dc72c32a3ffd04(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94dc72c32a3ffd04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94dc72c32a3ffd04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94DC72C32A3FFD04,
        GROUP_NAME,
        "count_rust_tauri_s_s_builder_94dc72c32a3ffd04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94dc72c32a3ffd04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94dc72c32a3ffd04)]
    fn reference_94dc72c32a3ffd04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94dc72c32a3ffd04"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5a5b052faab59b11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5A5B052FAAB59B11, GROUP_NAME, "count_rust_w_5a5b052faab59b11")]
    #[bench::empty(args = (0usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::space_run(args = (8usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::alternating(args = (10usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5a5b052faab59b11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5a5b052faab59b11)]
    fn native_5a5b052faab59b11(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5a5b052faab59b11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5a5b052faab59b11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5A5B052FAAB59B11,
        GROUP_NAME,
        "count_rust_w_5a5b052faab59b11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5a5b052faab59b11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5a5b052faab59b11)]
    fn reference_5a5b052faab59b11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5a5b052faab59b11"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb72193eb01e7803(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB72193EB01E7803,
        GROUP_NAME,
        "count_rust_w_s_q6_w_bb72193eb01e7803"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb72193eb01e7803)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb72193eb01e7803)]
    fn native_bb72193eb01e7803(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb72193eb01e7803"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb72193eb01e7803(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB72193EB01E7803,
        GROUP_NAME,
        "count_rust_w_s_q6_w_bb72193eb01e7803"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb72193eb01e7803)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb72193eb01e7803)]
    fn reference_bb72193eb01e7803(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb72193eb01e7803"
        );
        std::hint::black_box(result)
    }
    fn setup_native_668cd09b0af7b766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_668CD09B0AF7B766,
        GROUP_NAME,
        "count_rust_d_s_a_z_668cd09b0af7b766"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::zero_run(args = (7usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::space_run(args = (8usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::newline_run(args = (9usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::alternating(args = (10usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_668cd09b0af7b766)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_668cd09b0af7b766)]
    fn native_668cd09b0af7b766(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_668cd09b0af7b766"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_668cd09b0af7b766(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_668CD09B0AF7B766,
        GROUP_NAME,
        "count_rust_d_s_a_z_668cd09b0af7b766"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_668cd09b0af7b766)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_668cd09b0af7b766)]
    fn reference_668cd09b0af7b766(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_668cd09b0af7b766"
        );
        std::hint::black_box(result)
    }
    fn setup_native_298895dac3b47217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_298895DAC3B47217,
        GROUP_NAME,
        "count_rust_p_name_p_realm_298895dac3b47217"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_298895dac3b47217)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_298895dac3b47217)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_298895dac3b47217)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_298895dac3b47217)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_298895dac3b47217)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_298895dac3b47217)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_298895dac3b47217)]
    #[bench::zero_run(args = (7usize), setup = setup_native_298895dac3b47217)]
    #[bench::space_run(args = (8usize), setup = setup_native_298895dac3b47217)]
    #[bench::newline_run(args = (9usize), setup = setup_native_298895dac3b47217)]
    #[bench::alternating(args = (10usize), setup = setup_native_298895dac3b47217)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_298895dac3b47217)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_298895dac3b47217)]
    fn native_298895dac3b47217(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_298895dac3b47217"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_298895dac3b47217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_298895DAC3B47217,
        GROUP_NAME,
        "count_rust_p_name_p_realm_298895dac3b47217"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_298895dac3b47217)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_298895dac3b47217)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_298895dac3b47217)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_298895dac3b47217)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_298895dac3b47217)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_298895dac3b47217)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_298895dac3b47217)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_298895dac3b47217)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_298895dac3b47217)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_298895dac3b47217)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_298895dac3b47217)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_298895dac3b47217)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_298895dac3b47217)]
    fn reference_298895dac3b47217(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_298895dac3b47217"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78041e503ff7594e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_78041E503FF7594E, GROUP_NAME, "count_rust_w_s_78041e503ff7594e")]
    #[bench::empty(args = (0usize), setup = setup_native_78041e503ff7594e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78041e503ff7594e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78041e503ff7594e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78041e503ff7594e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78041e503ff7594e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78041e503ff7594e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78041e503ff7594e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78041e503ff7594e)]
    #[bench::space_run(args = (8usize), setup = setup_native_78041e503ff7594e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78041e503ff7594e)]
    #[bench::alternating(args = (10usize), setup = setup_native_78041e503ff7594e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78041e503ff7594e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78041e503ff7594e)]
    fn native_78041e503ff7594e(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78041e503ff7594e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78041e503ff7594e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78041E503FF7594E,
        GROUP_NAME,
        "count_rust_w_s_78041e503ff7594e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78041e503ff7594e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78041e503ff7594e)]
    fn reference_78041e503ff7594e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78041e503ff7594e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6476ba166e33d62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6476BA166E33D62,
        GROUP_NAME,
        "count_rust_w_w_s_f6476ba166e33d62"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6476ba166e33d62)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6476ba166e33d62)]
    fn native_f6476ba166e33d62(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6476ba166e33d62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6476ba166e33d62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6476BA166E33D62,
        GROUP_NAME,
        "count_rust_w_w_s_f6476ba166e33d62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6476ba166e33d62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6476ba166e33d62)]
    fn reference_f6476ba166e33d62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6476ba166e33d62"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed3574da24ce44f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_ED3574DA24CE44F5, GROUP_NAME, "count_rust_d_w_ed3574da24ce44f5")]
    #[bench::empty(args = (0usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed3574da24ce44f5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed3574da24ce44f5)]
    fn native_ed3574da24ce44f5(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed3574da24ce44f5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed3574da24ce44f5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED3574DA24CE44F5,
        GROUP_NAME,
        "count_rust_d_w_ed3574da24ce44f5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed3574da24ce44f5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed3574da24ce44f5)]
    fn reference_ed3574da24ce44f5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed3574da24ce44f5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe521ada2e702aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FE521ADA2E702AEB, GROUP_NAME, "count_rust_d_w_fe521ada2e702aeb")]
    #[bench::empty(args = (0usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe521ada2e702aeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe521ada2e702aeb)]
    fn native_fe521ada2e702aeb(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe521ada2e702aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe521ada2e702aeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE521ADA2E702AEB,
        GROUP_NAME,
        "count_rust_d_w_fe521ada2e702aeb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe521ada2e702aeb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe521ada2e702aeb)]
    fn reference_fe521ada2e702aeb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe521ada2e702aeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75daf3d5ec273771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75DAF3D5EC273771,
        GROUP_NAME,
        "count_rust_pattern_75daf3d5ec273771"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::space_run(args = (8usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::alternating(args = (10usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75daf3d5ec273771)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75daf3d5ec273771)]
    fn native_75daf3d5ec273771(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75daf3d5ec273771"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75daf3d5ec273771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75DAF3D5EC273771,
        GROUP_NAME,
        "count_rust_pattern_75daf3d5ec273771"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75daf3d5ec273771)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75daf3d5ec273771)]
    fn reference_75daf3d5ec273771(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75daf3d5ec273771"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bd0925587c6ff29c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BD0925587C6FF29C,
        GROUP_NAME,
        "count_rust_s_a_za_z_bd0925587c6ff29c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::space_run(args = (8usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::alternating(args = (10usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bd0925587c6ff29c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bd0925587c6ff29c)]
    fn native_bd0925587c6ff29c(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bd0925587c6ff29c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd0925587c6ff29c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD0925587C6FF29C,
        GROUP_NAME,
        "count_rust_s_a_za_z_bd0925587c6ff29c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd0925587c6ff29c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd0925587c6ff29c)]
    fn reference_bd0925587c6ff29c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd0925587c6ff29c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4c020634f70e7b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4C020634F70E7B9,
        GROUP_NAME,
        "count_rust_i_function_s_w_d4c020634f70e7b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4c020634f70e7b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4c020634f70e7b9)]
    fn native_d4c020634f70e7b9(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4c020634f70e7b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d4c020634f70e7b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D4C020634F70E7B9,
        GROUP_NAME,
        "count_rust_i_function_s_w_d4c020634f70e7b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d4c020634f70e7b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d4c020634f70e7b9)]
    fn reference_d4c020634f70e7b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d4c020634f70e7b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40146bb199b3dc69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40146BB199B3DC69,
        GROUP_NAME,
        "count_rust_ff_aa_cc_ee_40146bb199b3dc69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::space_run(args = (8usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::alternating(args = (10usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40146bb199b3dc69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40146bb199b3dc69)]
    fn native_40146bb199b3dc69(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40146bb199b3dc69"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40146bb199b3dc69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40146BB199B3DC69,
        GROUP_NAME,
        "count_rust_ff_aa_cc_ee_40146bb199b3dc69"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40146bb199b3dc69)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40146bb199b3dc69)]
    fn reference_40146bb199b3dc69(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40146bb199b3dc69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44a1d0ee1fbf51ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44A1D0EE1FBF51ED,
        GROUP_NAME,
        "count_rust_tt_ww_ii_tt_44a1d0ee1fbf51ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44a1d0ee1fbf51ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44a1d0ee1fbf51ed)]
    fn native_44a1d0ee1fbf51ed(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44a1d0ee1fbf51ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44a1d0ee1fbf51ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44A1D0EE1FBF51ED,
        GROUP_NAME,
        "count_rust_tt_ww_ii_tt_44a1d0ee1fbf51ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44a1d0ee1fbf51ed)]
    fn reference_44a1d0ee1fbf51ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44a1d0ee1fbf51ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18dc1d66885a6dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18DC1D66885A6DDA,
        GROUP_NAME,
        "count_rust_i_average_duration_0_18dc1d66885a6dda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::space_run(args = (8usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::alternating(args = (10usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18dc1d66885a6dda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18dc1d66885a6dda)]
    fn native_18dc1d66885a6dda(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18dc1d66885a6dda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18dc1d66885a6dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18DC1D66885A6DDA,
        GROUP_NAME,
        "count_rust_i_average_duration_0_18dc1d66885a6dda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18dc1d66885a6dda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18dc1d66885a6dda)]
    fn reference_18dc1d66885a6dda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18dc1d66885a6dda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e2836c1566faceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E2836C1566FACEB,
        GROUP_NAME,
        "count_rust_i_bearer_s_s_1e2836c1566faceb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e2836c1566faceb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e2836c1566faceb)]
    fn native_1e2836c1566faceb(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e2836c1566faceb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1e2836c1566faceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1E2836C1566FACEB,
        GROUP_NAME,
        "count_rust_i_bearer_s_s_1e2836c1566faceb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1e2836c1566faceb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1e2836c1566faceb)]
    fn reference_1e2836c1566faceb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1e2836c1566faceb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_496672a0a7a19a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_496672A0A7A19A08,
        GROUP_NAME,
        "count_rust_i_bearer_s_a_496672a0a7a19a08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::space_run(args = (8usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::alternating(args = (10usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_496672a0a7a19a08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_496672a0a7a19a08)]
    fn native_496672a0a7a19a08(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_496672a0a7a19a08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_496672a0a7a19a08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_496672A0A7A19A08,
        GROUP_NAME,
        "count_rust_i_bearer_s_a_496672a0a7a19a08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_496672a0a7a19a08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_496672a0a7a19a08)]
    fn reference_496672a0a7a19a08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_496672a0a7a19a08"
        );
        std::hint::black_box(result)
    }
    #[expect(
        clippy::too_many_lines,
        reason = "registers each fixed comparison separately"
    )]
    fn criterion_benchmarks(criterion: &mut criterion::Criterion) {
        let mut group = criterion.benchmark_group(GROUP_NAME);
        group.sample_size(20);
        group.warm_up_time(std::time::Duration::from_millis(500));
        group.measurement_time(std::time::Duration::from_secs(2));
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F79BB1BA531ACF1D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f79bb1ba531acf1d(regime);
                    bencher.iter(|| native_f79bb1ba531acf1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F79BB1BA531ACF1D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f79bb1ba531acf1d(regime);
                    bencher.iter(|| reference_f79bb1ba531acf1d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BEDC4169C97DA4B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bedc4169c97da4b4(regime);
                    bencher.iter(|| native_bedc4169c97da4b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BEDC4169C97DA4B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bedc4169c97da4b4(regime);
                    bencher.iter(|| reference_bedc4169c97da4b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1D075A4CCEC001B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1d075a4ccec001b4(regime);
                    bencher.iter(|| native_1d075a4ccec001b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1D075A4CCEC001B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1d075a4ccec001b4(regime);
                    bencher.iter(|| reference_1d075a4ccec001b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_360C12E4B62B67C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_360c12e4b62b67c0(regime);
                    bencher.iter(|| native_360c12e4b62b67c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_360C12E4B62B67C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_360c12e4b62b67c0(regime);
                    bencher.iter(|| reference_360c12e4b62b67c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0636B56238010ED3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0636b56238010ed3(regime);
                    bencher.iter(|| native_0636b56238010ed3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0636B56238010ED3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0636b56238010ed3(regime);
                    bencher.iter(|| reference_0636b56238010ed3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6696BA76971CAF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6696ba76971caf2(regime);
                    bencher.iter(|| native_b6696ba76971caf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6696BA76971CAF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6696ba76971caf2(regime);
                    bencher.iter(|| reference_b6696ba76971caf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_552065BDEBB2322E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_552065bdebb2322e(regime);
                    bencher.iter(|| native_552065bdebb2322e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_552065BDEBB2322E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_552065bdebb2322e(regime);
                    bencher.iter(|| reference_552065bdebb2322e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ABB04FFCD180ED2D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_abb04ffcd180ed2d(regime);
                    bencher.iter(|| native_abb04ffcd180ed2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ABB04FFCD180ED2D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_abb04ffcd180ed2d(regime);
                    bencher.iter(|| reference_abb04ffcd180ed2d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13D3B9CC57A31E17.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13d3b9cc57a31e17(regime);
                    bencher.iter(|| native_13d3b9cc57a31e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_13D3B9CC57A31E17.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_13d3b9cc57a31e17(regime);
                    bencher.iter(|| reference_13d3b9cc57a31e17(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D78081DF72E3F249.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d78081df72e3f249(regime);
                    bencher.iter(|| native_d78081df72e3f249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D78081DF72E3F249.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d78081df72e3f249(regime);
                    bencher.iter(|| reference_d78081df72e3f249(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1E529DFB4BC9EF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1e529dfb4bc9ef1(regime);
                    bencher.iter(|| native_a1e529dfb4bc9ef1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A1E529DFB4BC9EF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a1e529dfb4bc9ef1(regime);
                    bencher.iter(|| reference_a1e529dfb4bc9ef1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5D69318D5A918D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5d69318d5a918d7(regime);
                    bencher.iter(|| native_c5d69318d5a918d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5D69318D5A918D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5d69318d5a918d7(regime);
                    bencher.iter(|| reference_c5d69318d5a918d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_441A56597613CF59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_441a56597613cf59(regime);
                    bencher.iter(|| native_441a56597613cf59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_441A56597613CF59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_441a56597613cf59(regime);
                    bencher.iter(|| reference_441a56597613cf59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BA77B76083B9C66B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ba77b76083b9c66b(regime);
                    bencher.iter(|| native_ba77b76083b9c66b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BA77B76083B9C66B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ba77b76083b9c66b(regime);
                    bencher.iter(|| reference_ba77b76083b9c66b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AFA56D22DB78231.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9afa56d22db78231(regime);
                    bencher.iter(|| native_9afa56d22db78231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AFA56D22DB78231.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9afa56d22db78231(regime);
                    bencher.iter(|| reference_9afa56d22db78231(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94DC72C32A3FFD04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94dc72c32a3ffd04(regime);
                    bencher.iter(|| native_94dc72c32a3ffd04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94DC72C32A3FFD04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94dc72c32a3ffd04(regime);
                    bencher.iter(|| reference_94dc72c32a3ffd04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5A5B052FAAB59B11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5a5b052faab59b11(regime);
                    bencher.iter(|| native_5a5b052faab59b11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5A5B052FAAB59B11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5a5b052faab59b11(regime);
                    bencher.iter(|| reference_5a5b052faab59b11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB72193EB01E7803.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb72193eb01e7803(regime);
                    bencher.iter(|| native_bb72193eb01e7803(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB72193EB01E7803.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb72193eb01e7803(regime);
                    bencher.iter(|| reference_bb72193eb01e7803(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_668CD09B0AF7B766.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_668cd09b0af7b766(regime);
                    bencher.iter(|| native_668cd09b0af7b766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_668CD09B0AF7B766.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_668cd09b0af7b766(regime);
                    bencher.iter(|| reference_668cd09b0af7b766(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_298895DAC3B47217.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_298895dac3b47217(regime);
                    bencher.iter(|| native_298895dac3b47217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_298895DAC3B47217.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_298895dac3b47217(regime);
                    bencher.iter(|| reference_298895dac3b47217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78041E503FF7594E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78041e503ff7594e(regime);
                    bencher.iter(|| native_78041e503ff7594e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78041E503FF7594E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78041e503ff7594e(regime);
                    bencher.iter(|| reference_78041e503ff7594e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6476BA166E33D62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6476ba166e33d62(regime);
                    bencher.iter(|| native_f6476ba166e33d62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6476BA166E33D62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6476ba166e33d62(regime);
                    bencher.iter(|| reference_f6476ba166e33d62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED3574DA24CE44F5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed3574da24ce44f5(regime);
                    bencher.iter(|| native_ed3574da24ce44f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED3574DA24CE44F5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed3574da24ce44f5(regime);
                    bencher.iter(|| reference_ed3574da24ce44f5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE521ADA2E702AEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe521ada2e702aeb(regime);
                    bencher.iter(|| native_fe521ada2e702aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE521ADA2E702AEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe521ada2e702aeb(regime);
                    bencher.iter(|| reference_fe521ada2e702aeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75DAF3D5EC273771.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75daf3d5ec273771(regime);
                    bencher.iter(|| native_75daf3d5ec273771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75DAF3D5EC273771.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75daf3d5ec273771(regime);
                    bencher.iter(|| reference_75daf3d5ec273771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BD0925587C6FF29C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bd0925587c6ff29c(regime);
                    bencher.iter(|| native_bd0925587c6ff29c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD0925587C6FF29C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd0925587c6ff29c(regime);
                    bencher.iter(|| reference_bd0925587c6ff29c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4C020634F70E7B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4c020634f70e7b9(regime);
                    bencher.iter(|| native_d4c020634f70e7b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D4C020634F70E7B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d4c020634f70e7b9(regime);
                    bencher.iter(|| reference_d4c020634f70e7b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40146BB199B3DC69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40146bb199b3dc69(regime);
                    bencher.iter(|| native_40146bb199b3dc69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40146BB199B3DC69.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40146bb199b3dc69(regime);
                    bencher.iter(|| reference_40146bb199b3dc69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44A1D0EE1FBF51ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44a1d0ee1fbf51ed(regime);
                    bencher.iter(|| native_44a1d0ee1fbf51ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44A1D0EE1FBF51ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44a1d0ee1fbf51ed(regime);
                    bencher.iter(|| reference_44a1d0ee1fbf51ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18DC1D66885A6DDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18dc1d66885a6dda(regime);
                    bencher.iter(|| native_18dc1d66885a6dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18DC1D66885A6DDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18dc1d66885a6dda(regime);
                    bencher.iter(|| reference_18dc1d66885a6dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E2836C1566FACEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e2836c1566faceb(regime);
                    bencher.iter(|| native_1e2836c1566faceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1E2836C1566FACEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1e2836c1566faceb(regime);
                    bencher.iter(|| reference_1e2836c1566faceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_496672A0A7A19A08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_496672a0a7a19a08(regime);
                    bencher.iter(|| native_496672a0a7a19a08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_496672A0A7A19A08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_496672a0a7a19a08(regime);
                    bencher.iter(|| reference_496672a0a7a19a08(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F79BB1BA531ACF1D , REFERENCE_F79BB1BA531ACF1D , NATIVE_BEDC4169C97DA4B4 , REFERENCE_BEDC4169C97DA4B4 , NATIVE_1D075A4CCEC001B4 , REFERENCE_1D075A4CCEC001B4 , NATIVE_360C12E4B62B67C0 , REFERENCE_360C12E4B62B67C0 , NATIVE_0636B56238010ED3 , REFERENCE_0636B56238010ED3 , NATIVE_B6696BA76971CAF2 , REFERENCE_B6696BA76971CAF2 , NATIVE_552065BDEBB2322E , REFERENCE_552065BDEBB2322E , NATIVE_ABB04FFCD180ED2D , REFERENCE_ABB04FFCD180ED2D , NATIVE_13D3B9CC57A31E17 , REFERENCE_13D3B9CC57A31E17 , NATIVE_D78081DF72E3F249 , REFERENCE_D78081DF72E3F249 , NATIVE_A1E529DFB4BC9EF1 , REFERENCE_A1E529DFB4BC9EF1 , NATIVE_C5D69318D5A918D7 , REFERENCE_C5D69318D5A918D7 , NATIVE_441A56597613CF59 , REFERENCE_441A56597613CF59 , NATIVE_BA77B76083B9C66B , REFERENCE_BA77B76083B9C66B , NATIVE_9AFA56D22DB78231 , REFERENCE_9AFA56D22DB78231 , NATIVE_94DC72C32A3FFD04 , REFERENCE_94DC72C32A3FFD04 , NATIVE_5A5B052FAAB59B11 , REFERENCE_5A5B052FAAB59B11 , NATIVE_BB72193EB01E7803 , REFERENCE_BB72193EB01E7803 , NATIVE_668CD09B0AF7B766 , REFERENCE_668CD09B0AF7B766 , NATIVE_298895DAC3B47217 , REFERENCE_298895DAC3B47217 , NATIVE_78041E503FF7594E , REFERENCE_78041E503FF7594E , NATIVE_F6476BA166E33D62 , REFERENCE_F6476BA166E33D62 , NATIVE_ED3574DA24CE44F5 , REFERENCE_ED3574DA24CE44F5 , NATIVE_FE521ADA2E702AEB , REFERENCE_FE521ADA2E702AEB , NATIVE_75DAF3D5EC273771 , REFERENCE_75DAF3D5EC273771 , NATIVE_BD0925587C6FF29C , REFERENCE_BD0925587C6FF29C , NATIVE_D4C020634F70E7B9 , REFERENCE_D4C020634F70E7B9 , NATIVE_40146BB199B3DC69 , REFERENCE_40146BB199B3DC69 , NATIVE_44A1D0EE1FBF51ED , REFERENCE_44A1D0EE1FBF51ED , NATIVE_18DC1D66885A6DDA , REFERENCE_18DC1D66885A6DDA , NATIVE_1E2836C1566FACEB , REFERENCE_1E2836C1566FACEB , NATIVE_496672A0A7A19A08 , REFERENCE_496672A0A7A19A08] , } , } ,);
    fn instruction_config() -> gungraun::LibraryBenchmarkConfig {
        let mut config = gungraun::LibraryBenchmarkConfig::default();
        config.tool(
            gungraun::Callgrind::default()
                .soft_limits([(gungraun::EventKind::Ir, 1.0)])
                .fail_fast(false),
        );
        config
    }
    pub(super) fn run() {
        main();
    }
}
fn run_benchmarks() {
    measurements::run();
}
fn main() {
    if !support::handle_command(GROUP_NAME, &ENTRIES) {
        run_benchmarks();
    }
}
