//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_ascii_000";
regexity::regex!(
    Native0,
    "([a-fA-F0-9]{8}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{12})",
    dialect = Rust
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "([0-9]+), ([0-9]+)", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "([0-9a-f]+):([0-9]+)", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "([a-z_]+)\\(", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "([a-z]+)\\.[a-z0-9-]+\\.amazonaws\\.com",
    dialect = Rust
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "(?i)HTTP/([0-9.]+) ([0-9]+)", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "[A-Za-z_][A-Za-z0-9_]*", dialect = Rust);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "[A-Za-z0-9_./\\-]+\\.[A-Za-z0-9_]+",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, ":([A-Za-z][A-Za-z0-9_]*)", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "openhuman://link/([0-9a-f]+)", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "services-([a-z0-9-]+)", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "\\$([A-Za-z0-9_]+)", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "process\\.env\\.([a-zA-Z0-9_]+)", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "n=31, t=24, alpha=7, M=128, R_F=([0-9]+), R_P=([0-9]+)",
    dialect = Rust
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "branch\\.ab \\+([0-9]+) \\-([0-9]+)",
    dialect = Rust
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "from private dependency '([A-Za-z0-9-_]+)'",
    dialect = Rust
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "x\\[([a-z:]+)\\]", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "<Id>urn:uuid:([0-9a-fA-F-]+)</Id>",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "\\$\\{([A-Za-z0-9_]+)\\}", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "client_id:\"([a-zA-Z0-9]{32})\"", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "\\\\u\\{([0-9a-fA-F]{1,6})}", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "\\\\u\\{([0-9a-f]{4})\\}", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "\\\\u\\{([0-9a-f]{5})\\}", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "@generated (?:SignedSource<<([a-f0-9]{32})>>)",
    dialect = Rust
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "\\{([A-Za-z_]*)\\}", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "\\x1B\\[([0-9;]*)m", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "@[A-Za-z][A-Za-z0-9_.-]{2,}", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "sk-[A-Za-z0-9][A-Za-z0-9_-]{18,}", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "\\$[a-zA-Z_][a-zA-Z_0-9]*", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "xox[abprs]-[A-Za-z0-9-]+", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 2538usize,
        id: "28b218c6378f0d0b",
        pattern: "([a-fA-F0-9]{8}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{4}-[a-fA-F0-9]{12})",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_event_log/src/read.rs#L193",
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
        index: 14414usize,
        id: "d57c1f140c31b151",
        pattern: "([0-9]+), ([0-9]+)",
        engine: "Rust regex",
        url: "https://github.com/ismh16/PCBA-Dataset/blob/6ce9e2d6a50bfac0c438d9cca661db0aeeea7945/YOLOv8_Lightweight/examples/YOLOv8-ONNXRuntime-Rust/src/ort_backend.rs#L457",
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
        index: 2342usize,
        id: "e09f86776461b6c9",
        pattern: "([0-9a-f]+):([0-9]+)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/remote_execution/oss/re_grpc/src/digest.rs#L37",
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
        index: 2572usize,
        id: "1f6ff5fd5c7401c8",
        pattern: "([a-z_]+)\\(",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L610",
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
        index: 14804usize,
        id: "6047eb815d1d0f51",
        pattern: "([a-z]+)\\.[a-z0-9-]+\\.amazonaws\\.com",
        engine: "Rust regex",
        url: "https://github.com/quangdang46/openproxy/blob/ac1d711609d338ee83fe3ea79dba10de69bc48de/src/core/executor/kiro.rs#L48",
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
        index: 1482usize,
        id: "ab138d598bab7f77",
        pattern: "(?i)HTTP/([0-9.]+) ([0-9]+)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/scm/lib/http-client/src/header.rs#L19",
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
        index: 5599usize,
        id: "1ed84a059bed85cf",
        pattern: "[A-Za-z_][A-Za-z0-9_]*",
        engine: "Rust regex",
        url: "https://github.com/jdx/mise/blob/1b78447a2850cd245dcf1636ebd699fc09cdc989/src/tera.rs#L147",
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
        index: 14884usize,
        id: "f6247495381e6f4f",
        pattern: "[A-Za-z0-9_./\\-]+\\.[A-Za-z0-9_]+",
        engine: "Rust regex",
        url: "https://github.com/xerj-org/xerj/blob/087d8f081a20d27ad6eb94fe5f52b8a9dc64b208/engine/crates/xerj-autoindex/src/detect/pathcite.rs#L57",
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
        index: 14072usize,
        id: "c5a5ad759cf513de",
        pattern: "[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\\.[a-zA-Z]{2,}",
        engine: "Rust regex",
        url: "https://github.com/aaif-goose/goose/blob/8ae4e4ba02836529790f47109b8785e8b42843a7/crates/goose/src/posthog.rs#L523",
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
        index: 5507usize,
        id: "7d9f62bb0543b696",
        pattern: "[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}",
        engine: "Rust regex",
        url: "https://github.com/meilisearch/meilisearch/blob/577f7af28942b71782eab1e59f44ad8296ce0a92/crates/meili-snap/src/lib.rs#L14",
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
        index: 14623usize,
        id: "36c9d9ff06e24b4f",
        pattern: ":([A-Za-z][A-Za-z0-9_]*)",
        engine: "Rust regex",
        url: "https://github.com/wasmerio/anybuild/blob/0ab96cfc92a9b181c14aca277e35974df51b9ccd/crates/anybuild/src/providers/staticfile.rs#L24",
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
        index: 14851usize,
        id: "cf670511b2c29d1b",
        pattern: "openhuman://link/([0-9a-f]+)",
        engine: "Rust regex",
        url: "https://github.com/hostbill1/ii-openhuman/blob/f9de38d6f9bc252501ef79f772b96aedf3926a4d/src/openhuman/redirect_links/ops.rs#L26",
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
        index: 13733usize,
        id: "d37220896f0fe839",
        pattern: "services-([a-z0-9-]+)",
        engine: "Rust regex",
        url: "https://github.com/apache/opendal/blob/55530e90e6a70e2420ccbd8aa64e36a0320f0125/dev/src/generate/docs.rs#L271",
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
        index: 14253usize,
        id: "e9a3b87597b72c76",
        pattern: "\\$([A-Za-z0-9_]+)",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/vdev/src/utils/environment.rs#L52",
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
        index: 14080usize,
        id: "f85aa85f4a77fe82",
        pattern: "process\\.env\\.([a-zA-Z0-9_]+)",
        engine: "Rust regex",
        url: "https://github.com/vercel/next.js/blob/7421a868ad7eb878efcaa27cbc280b39e72ed757/crates/next-core/src/raw_ecmascript_module.rs#L154",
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
        index: 14503usize,
        id: "43cba3c1c2a2ef50",
        pattern: "n=31, t=24, alpha=7, M=128, R_F=([0-9]+), R_P=([0-9]+)",
        engine: "Rust regex",
        url: "https://github.com/risc0/risc0/blob/3bbcd44d6459b9ef6ac0df3846dc9215514934e8/xtask/src/bootstrap_poseidon.rs#L87",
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
        index: 13122usize,
        id: "f4c4472306d64c20",
        pattern: "branch\\.ab \\+([0-9]+) \\-([0-9]+)",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/git_status.rs#L715",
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
        index: 13301usize,
        id: "a2502918d748f843",
        pattern: "from private dependency '([A-Za-z0-9-_]+)'",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/cargo/blob/94ba974179df2adb3c911fadf361f03b84aa8f14/src/compiler/mod.rs#L2172",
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
        index: 13922usize,
        id: "c0ef7a15a50e677f",
        pattern: "x\\[([a-z:]+)\\]",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/cmd/help.rs#L661",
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
        index: 14657usize,
        id: "d035071c88ff9041",
        pattern: "<Id>urn:uuid:([0-9a-fA-F-]+)</Id>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L18",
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
        index: 14252usize,
        id: "d5e4aa9b0b9a0fb2",
        pattern: "\\$\\{([A-Za-z0-9_]+)\\}",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/vdev/src/utils/environment.rs#L51",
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
        index: 14629usize,
        id: "3dfb7d6f5fe1ee2a",
        pattern: "client_id:\"([a-zA-Z0-9]{32})\"",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L485",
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
        index: 7547usize,
        id: "5b97c91c41f5eac0",
        pattern: "\\\\u\\{([0-9a-fA-F]{1,6})}",
        engine: "Rust regex",
        url: "https://github.com/GreptimeTeam/greptimedb/blob/6d86e6ff068fe8471c3d7a28e70f9144e7684e15/src/datatypes/src/types/json_type.rs#L419",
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
        index: 7548usize,
        id: "78ead0ba9e1f171f",
        pattern: "\\\\u\\{([0-9a-f]{4})\\}",
        engine: "Rust regex",
        url: "https://github.com/pemistahl/grex/blob/99cc347707375e00514f938b76d885a201dfc110/src/python.rs#L261",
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
        index: 7549usize,
        id: "85848472aeb49358",
        pattern: "\\\\u\\{([0-9a-f]{5})\\}",
        engine: "Rust regex",
        url: "https://github.com/pemistahl/grex/blob/99cc347707375e00514f938b76d885a201dfc110/src/python.rs#L264",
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
        index: 14268usize,
        id: "c1caceaae447c95f",
        pattern: "@generated (?:SignedSource<<([a-f0-9]{32})>>)",
        engine: "Rust regex",
        url: "https://github.com/facebook/relay/blob/d30ab411919014e647e0daef9b7de62dfecb7f5a/compiler/crates/signedsource/src/lib.rs#L19",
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
        index: 8464usize,
        id: "2ee5a1165fd1f453",
        pattern: "\\{([A-Za-z_]*)\\}",
        engine: "Rust regex",
        url: "https://github.com/medialab/xan/blob/60a89e5e2644400dec0f227f0d75ef3962ef92ed/src/moonblade/functions/fmt.rs#L74",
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
        index: 14832usize,
        id: "950f26f42b4a7274",
        pattern: "\\x1B\\[([0-9;]*)m",
        engine: "Rust regex",
        url: "https://github.com/fedonman/sqwatch/blob/4c594fb23bfe7c7c4a213f0e2f5542e6db8b6d15/src/views/script_widget.rs#L18",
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
        index: 14714usize,
        id: "a597381cf38db1eb",
        pattern: "@[A-Za-z][A-Za-z0-9_.-]{2,}",
        engine: "Rust regex",
        url: "https://github.com/fluree/db/blob/54ab2f7c1b071f02aafdbeb660318f1859617a97/fluree-db-memory/src/audit.rs#L365",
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
        index: 14483usize,
        id: "eeb8930eff4cc1bd",
        pattern: "sk-[A-Za-z0-9][A-Za-z0-9_-]{18,}",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L159",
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
        index: 6283usize,
        id: "c33ed23f2cb55dc9",
        pattern: "\\$[a-zA-Z_][a-zA-Z_0-9]*",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_util/src/env_vars.rs#L27",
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
        index: 14484usize,
        id: "006798edce381a31",
        pattern: "xox[abprs]-[A-Za-z0-9-]+",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh-mcp/src/mcp/redactor.rs#L164",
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
    fn setup_native_28b218c6378f0d0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28B218C6378F0D0B,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_28b218c6378f0d0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28b218c6378f0d0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28b218c6378f0d0b)]
    fn native_28b218c6378f0d0b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28b218c6378f0d0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28b218c6378f0d0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28B218C6378F0D0B,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_28b218c6378f0d0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28b218c6378f0d0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28b218c6378f0d0b)]
    fn reference_28b218c6378f0d0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28b218c6378f0d0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d57c1f140c31b151(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D57C1F140C31B151,
        GROUP_NAME,
        "count_rust_0_9_0_9_d57c1f140c31b151"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::space_run(args = (8usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::alternating(args = (10usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d57c1f140c31b151)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d57c1f140c31b151)]
    fn native_d57c1f140c31b151(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d57c1f140c31b151"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d57c1f140c31b151(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D57C1F140C31B151,
        GROUP_NAME,
        "count_rust_0_9_0_9_d57c1f140c31b151"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d57c1f140c31b151)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d57c1f140c31b151)]
    fn reference_d57c1f140c31b151(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d57c1f140c31b151"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e09f86776461b6c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E09F86776461B6C9,
        GROUP_NAME,
        "count_rust_0_9a_f_0_e09f86776461b6c9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e09f86776461b6c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e09f86776461b6c9)]
    fn native_e09f86776461b6c9(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e09f86776461b6c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e09f86776461b6c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E09F86776461B6C9,
        GROUP_NAME,
        "count_rust_0_9a_f_0_e09f86776461b6c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e09f86776461b6c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e09f86776461b6c9)]
    fn reference_e09f86776461b6c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e09f86776461b6c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f6ff5fd5c7401c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1F6FF5FD5C7401C8, GROUP_NAME, "count_rust_a_z_1f6ff5fd5c7401c8")]
    #[bench::empty(args = (0usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f6ff5fd5c7401c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f6ff5fd5c7401c8)]
    fn native_1f6ff5fd5c7401c8(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f6ff5fd5c7401c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f6ff5fd5c7401c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F6FF5FD5C7401C8,
        GROUP_NAME,
        "count_rust_a_z_1f6ff5fd5c7401c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f6ff5fd5c7401c8)]
    fn reference_1f6ff5fd5c7401c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f6ff5fd5c7401c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6047eb815d1d0f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6047EB815D1D0F51,
        GROUP_NAME,
        "count_rust_a_z_a_z0_6047eb815d1d0f51"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::space_run(args = (8usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::alternating(args = (10usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6047eb815d1d0f51)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6047eb815d1d0f51)]
    fn native_6047eb815d1d0f51(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6047eb815d1d0f51"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6047eb815d1d0f51(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6047EB815D1D0F51,
        GROUP_NAME,
        "count_rust_a_z_a_z0_6047eb815d1d0f51"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6047eb815d1d0f51)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6047eb815d1d0f51)]
    fn reference_6047eb815d1d0f51(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6047eb815d1d0f51"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab138d598bab7f77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB138D598BAB7F77,
        GROUP_NAME,
        "count_rust_i_http_0_9_ab138d598bab7f77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab138d598bab7f77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab138d598bab7f77)]
    fn native_ab138d598bab7f77(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab138d598bab7f77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab138d598bab7f77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB138D598BAB7F77,
        GROUP_NAME,
        "count_rust_i_http_0_9_ab138d598bab7f77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab138d598bab7f77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab138d598bab7f77)]
    fn reference_ab138d598bab7f77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab138d598bab7f77"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ed84a059bed85cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1ED84A059BED85CF,
        GROUP_NAME,
        "count_rust_a_za_z_a_1ed84a059bed85cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ed84a059bed85cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ed84a059bed85cf)]
    fn native_1ed84a059bed85cf(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ed84a059bed85cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ed84a059bed85cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1ED84A059BED85CF,
        GROUP_NAME,
        "count_rust_a_za_z_a_1ed84a059bed85cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ed84a059bed85cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ed84a059bed85cf)]
    fn reference_1ed84a059bed85cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ed84a059bed85cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6247495381e6f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6247495381E6F4F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f6247495381e6f4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6247495381e6f4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6247495381e6f4f)]
    fn native_f6247495381e6f4f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6247495381e6f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6247495381e6f4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6247495381E6F4F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f6247495381e6f4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6247495381e6f4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6247495381e6f4f)]
    fn reference_f6247495381e6f4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6247495381e6f4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5a5ad759cf513de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5A5AD759CF513DE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c5a5ad759cf513de"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5a5ad759cf513de)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5a5ad759cf513de)]
    fn native_c5a5ad759cf513de(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5a5ad759cf513de"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5a5ad759cf513de(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5A5AD759CF513DE,
        GROUP_NAME,
        "count_rust_a_za_z0_9_c5a5ad759cf513de"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5a5ad759cf513de)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5a5ad759cf513de)]
    fn reference_c5a5ad759cf513de(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5a5ad759cf513de"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d9f62bb0543b696(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D9F62BB0543B696,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_7d9f62bb0543b696"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d9f62bb0543b696)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d9f62bb0543b696)]
    fn native_7d9f62bb0543b696(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d9f62bb0543b696"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d9f62bb0543b696(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D9F62BB0543B696,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_7d9f62bb0543b696"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d9f62bb0543b696)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d9f62bb0543b696)]
    fn reference_7d9f62bb0543b696(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d9f62bb0543b696"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36c9d9ff06e24b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36C9D9FF06E24B4F,
        GROUP_NAME,
        "count_rust_a_za_z_a_36c9d9ff06e24b4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36c9d9ff06e24b4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36c9d9ff06e24b4f)]
    fn native_36c9d9ff06e24b4f(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36c9d9ff06e24b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36c9d9ff06e24b4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36C9D9FF06E24B4F,
        GROUP_NAME,
        "count_rust_a_za_z_a_36c9d9ff06e24b4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36c9d9ff06e24b4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36c9d9ff06e24b4f)]
    fn reference_36c9d9ff06e24b4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36c9d9ff06e24b4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cf670511b2c29d1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CF670511B2C29D1B,
        GROUP_NAME,
        "count_rust_openhuman_link_0_9a_cf670511b2c29d1b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::space_run(args = (8usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::alternating(args = (10usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cf670511b2c29d1b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cf670511b2c29d1b)]
    fn native_cf670511b2c29d1b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cf670511b2c29d1b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf670511b2c29d1b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF670511B2C29D1B,
        GROUP_NAME,
        "count_rust_openhuman_link_0_9a_cf670511b2c29d1b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf670511b2c29d1b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf670511b2c29d1b)]
    fn reference_cf670511b2c29d1b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf670511b2c29d1b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d37220896f0fe839(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D37220896F0FE839,
        GROUP_NAME,
        "count_rust_services_a_z0_9_d37220896f0fe839"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d37220896f0fe839)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d37220896f0fe839)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d37220896f0fe839)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d37220896f0fe839)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d37220896f0fe839)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d37220896f0fe839)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d37220896f0fe839)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d37220896f0fe839)]
    #[bench::space_run(args = (8usize), setup = setup_native_d37220896f0fe839)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d37220896f0fe839)]
    #[bench::alternating(args = (10usize), setup = setup_native_d37220896f0fe839)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d37220896f0fe839)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d37220896f0fe839)]
    fn native_d37220896f0fe839(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d37220896f0fe839"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d37220896f0fe839(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D37220896F0FE839,
        GROUP_NAME,
        "count_rust_services_a_z0_9_d37220896f0fe839"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d37220896f0fe839)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d37220896f0fe839)]
    fn reference_d37220896f0fe839(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d37220896f0fe839"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9a3b87597b72c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9A3B87597B72C76,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e9a3b87597b72c76"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9a3b87597b72c76)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9a3b87597b72c76)]
    fn native_e9a3b87597b72c76(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9a3b87597b72c76"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9a3b87597b72c76(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9A3B87597B72C76,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e9a3b87597b72c76"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9a3b87597b72c76)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9a3b87597b72c76)]
    fn reference_e9a3b87597b72c76(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9a3b87597b72c76"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f85aa85f4a77fe82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F85AA85F4A77FE82,
        GROUP_NAME,
        "count_rust_process_env_a_za_f85aa85f4a77fe82"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::space_run(args = (8usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::alternating(args = (10usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f85aa85f4a77fe82)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f85aa85f4a77fe82)]
    fn native_f85aa85f4a77fe82(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f85aa85f4a77fe82"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f85aa85f4a77fe82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F85AA85F4A77FE82,
        GROUP_NAME,
        "count_rust_process_env_a_za_f85aa85f4a77fe82"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f85aa85f4a77fe82)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f85aa85f4a77fe82)]
    fn reference_f85aa85f4a77fe82(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f85aa85f4a77fe82"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43cba3c1c2a2ef50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43CBA3C1C2A2EF50,
        GROUP_NAME,
        "count_rust_n_31_t_24_43cba3c1c2a2ef50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::space_run(args = (8usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::alternating(args = (10usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43cba3c1c2a2ef50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43cba3c1c2a2ef50)]
    fn native_43cba3c1c2a2ef50(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43cba3c1c2a2ef50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43cba3c1c2a2ef50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43CBA3C1C2A2EF50,
        GROUP_NAME,
        "count_rust_n_31_t_24_43cba3c1c2a2ef50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43cba3c1c2a2ef50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43cba3c1c2a2ef50)]
    fn reference_43cba3c1c2a2ef50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43cba3c1c2a2ef50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4c4472306d64c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4C4472306D64C20,
        GROUP_NAME,
        "count_rust_branch_ab_0_9_f4c4472306d64c20"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4c4472306d64c20)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4c4472306d64c20)]
    fn native_f4c4472306d64c20(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4c4472306d64c20"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4c4472306d64c20(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4C4472306D64C20,
        GROUP_NAME,
        "count_rust_branch_ab_0_9_f4c4472306d64c20"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4c4472306d64c20)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4c4472306d64c20)]
    fn reference_f4c4472306d64c20(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4c4472306d64c20"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2502918d748f843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2502918D748F843,
        GROUP_NAME,
        "count_rust_from_private_dependency_a_a2502918d748f843"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2502918d748f843)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2502918d748f843)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2502918d748f843)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2502918d748f843)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2502918d748f843)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2502918d748f843)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2502918d748f843)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2502918d748f843)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2502918d748f843)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2502918d748f843)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2502918d748f843)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2502918d748f843)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2502918d748f843)]
    fn native_a2502918d748f843(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2502918d748f843"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a2502918d748f843(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A2502918D748F843,
        GROUP_NAME,
        "count_rust_from_private_dependency_a_a2502918d748f843"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a2502918d748f843)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a2502918d748f843)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a2502918d748f843)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a2502918d748f843)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a2502918d748f843)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a2502918d748f843)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a2502918d748f843)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a2502918d748f843)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a2502918d748f843)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a2502918d748f843)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a2502918d748f843)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a2502918d748f843)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a2502918d748f843)]
    fn reference_a2502918d748f843(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a2502918d748f843"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0ef7a15a50e677f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0EF7A15A50E677F,
        GROUP_NAME,
        "count_rust_x_a_z_c0ef7a15a50e677f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0ef7a15a50e677f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0ef7a15a50e677f)]
    fn native_c0ef7a15a50e677f(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0ef7a15a50e677f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0ef7a15a50e677f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0EF7A15A50E677F,
        GROUP_NAME,
        "count_rust_x_a_z_c0ef7a15a50e677f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0ef7a15a50e677f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0ef7a15a50e677f)]
    fn reference_c0ef7a15a50e677f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0ef7a15a50e677f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d035071c88ff9041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D035071C88FF9041,
        GROUP_NAME,
        "count_rust_id_urn_uuid_0_d035071c88ff9041"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d035071c88ff9041)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d035071c88ff9041)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d035071c88ff9041)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d035071c88ff9041)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d035071c88ff9041)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d035071c88ff9041)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d035071c88ff9041)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d035071c88ff9041)]
    #[bench::space_run(args = (8usize), setup = setup_native_d035071c88ff9041)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d035071c88ff9041)]
    #[bench::alternating(args = (10usize), setup = setup_native_d035071c88ff9041)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d035071c88ff9041)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d035071c88ff9041)]
    fn native_d035071c88ff9041(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d035071c88ff9041"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d035071c88ff9041(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D035071C88FF9041,
        GROUP_NAME,
        "count_rust_id_urn_uuid_0_d035071c88ff9041"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d035071c88ff9041)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d035071c88ff9041)]
    fn reference_d035071c88ff9041(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d035071c88ff9041"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5e4aa9b0b9a0fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5E4AA9B0B9A0FB2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d5e4aa9b0b9a0fb2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5e4aa9b0b9a0fb2)]
    fn native_d5e4aa9b0b9a0fb2(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5e4aa9b0b9a0fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5e4aa9b0b9a0fb2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5E4AA9B0B9A0FB2,
        GROUP_NAME,
        "count_rust_a_za_z0_9_d5e4aa9b0b9a0fb2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5e4aa9b0b9a0fb2)]
    fn reference_d5e4aa9b0b9a0fb2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5e4aa9b0b9a0fb2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dfb7d6f5fe1ee2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DFB7D6F5FE1EE2A,
        GROUP_NAME,
        "count_rust_client_id_a_za_3dfb7d6f5fe1ee2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dfb7d6f5fe1ee2a)]
    fn native_3dfb7d6f5fe1ee2a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dfb7d6f5fe1ee2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dfb7d6f5fe1ee2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DFB7D6F5FE1EE2A,
        GROUP_NAME,
        "count_rust_client_id_a_za_3dfb7d6f5fe1ee2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dfb7d6f5fe1ee2a)]
    fn reference_3dfb7d6f5fe1ee2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dfb7d6f5fe1ee2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b97c91c41f5eac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B97C91C41F5EAC0,
        GROUP_NAME,
        "count_rust_u_0_9a_fa_5b97c91c41f5eac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b97c91c41f5eac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b97c91c41f5eac0)]
    fn native_5b97c91c41f5eac0(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b97c91c41f5eac0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b97c91c41f5eac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B97C91C41F5EAC0,
        GROUP_NAME,
        "count_rust_u_0_9a_fa_5b97c91c41f5eac0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b97c91c41f5eac0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b97c91c41f5eac0)]
    fn reference_5b97c91c41f5eac0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b97c91c41f5eac0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78ead0ba9e1f171f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78EAD0BA9E1F171F,
        GROUP_NAME,
        "count_rust_u_0_9a_f_78ead0ba9e1f171f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::space_run(args = (8usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::alternating(args = (10usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78ead0ba9e1f171f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78ead0ba9e1f171f)]
    fn native_78ead0ba9e1f171f(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78ead0ba9e1f171f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78ead0ba9e1f171f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78EAD0BA9E1F171F,
        GROUP_NAME,
        "count_rust_u_0_9a_f_78ead0ba9e1f171f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78ead0ba9e1f171f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78ead0ba9e1f171f)]
    fn reference_78ead0ba9e1f171f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78ead0ba9e1f171f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85848472aeb49358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85848472AEB49358,
        GROUP_NAME,
        "count_rust_u_0_9a_f_85848472aeb49358"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85848472aeb49358)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85848472aeb49358)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85848472aeb49358)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85848472aeb49358)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85848472aeb49358)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85848472aeb49358)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85848472aeb49358)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85848472aeb49358)]
    #[bench::space_run(args = (8usize), setup = setup_native_85848472aeb49358)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85848472aeb49358)]
    #[bench::alternating(args = (10usize), setup = setup_native_85848472aeb49358)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85848472aeb49358)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85848472aeb49358)]
    fn native_85848472aeb49358(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85848472aeb49358"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_85848472aeb49358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_85848472AEB49358,
        GROUP_NAME,
        "count_rust_u_0_9a_f_85848472aeb49358"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_85848472aeb49358)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_85848472aeb49358)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_85848472aeb49358)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_85848472aeb49358)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_85848472aeb49358)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_85848472aeb49358)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_85848472aeb49358)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_85848472aeb49358)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_85848472aeb49358)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_85848472aeb49358)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_85848472aeb49358)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_85848472aeb49358)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_85848472aeb49358)]
    fn reference_85848472aeb49358(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_85848472aeb49358"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1caceaae447c95f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C1CACEAAE447C95F,
        GROUP_NAME,
        "count_rust_generated_signedsource_a_f0_c1caceaae447c95f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1caceaae447c95f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1caceaae447c95f)]
    fn native_c1caceaae447c95f(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1caceaae447c95f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1caceaae447c95f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1CACEAAE447C95F,
        GROUP_NAME,
        "count_rust_generated_signedsource_a_f0_c1caceaae447c95f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1caceaae447c95f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1caceaae447c95f)]
    fn reference_c1caceaae447c95f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1caceaae447c95f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ee5a1165fd1f453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EE5A1165FD1F453,
        GROUP_NAME,
        "count_rust_a_za_z_2ee5a1165fd1f453"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ee5a1165fd1f453)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ee5a1165fd1f453)]
    fn native_2ee5a1165fd1f453(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ee5a1165fd1f453"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ee5a1165fd1f453(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EE5A1165FD1F453,
        GROUP_NAME,
        "count_rust_a_za_z_2ee5a1165fd1f453"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ee5a1165fd1f453)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ee5a1165fd1f453)]
    fn reference_2ee5a1165fd1f453(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ee5a1165fd1f453"
        );
        std::hint::black_box(result)
    }
    fn setup_native_950f26f42b4a7274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_950F26F42B4A7274,
        GROUP_NAME,
        "count_rust_x1b_0_9_m_950f26f42b4a7274"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::zero_run(args = (7usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::space_run(args = (8usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::newline_run(args = (9usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::alternating(args = (10usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_950f26f42b4a7274)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_950f26f42b4a7274)]
    fn native_950f26f42b4a7274(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_950f26f42b4a7274"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_950f26f42b4a7274(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_950F26F42B4A7274,
        GROUP_NAME,
        "count_rust_x1b_0_9_m_950f26f42b4a7274"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_950f26f42b4a7274)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_950f26f42b4a7274)]
    fn reference_950f26f42b4a7274(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_950f26f42b4a7274"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a597381cf38db1eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A597381CF38DB1EB,
        GROUP_NAME,
        "count_rust_a_za_z_a_a597381cf38db1eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::space_run(args = (8usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::alternating(args = (10usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a597381cf38db1eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a597381cf38db1eb)]
    fn native_a597381cf38db1eb(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a597381cf38db1eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a597381cf38db1eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A597381CF38DB1EB,
        GROUP_NAME,
        "count_rust_a_za_z_a_a597381cf38db1eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a597381cf38db1eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a597381cf38db1eb)]
    fn reference_a597381cf38db1eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a597381cf38db1eb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eeb8930eff4cc1bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EEB8930EFF4CC1BD,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_eeb8930eff4cc1bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eeb8930eff4cc1bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eeb8930eff4cc1bd)]
    fn native_eeb8930eff4cc1bd(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eeb8930eff4cc1bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eeb8930eff4cc1bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EEB8930EFF4CC1BD,
        GROUP_NAME,
        "count_rust_sk_a_za_z0_eeb8930eff4cc1bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eeb8930eff4cc1bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eeb8930eff4cc1bd)]
    fn reference_eeb8930eff4cc1bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eeb8930eff4cc1bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c33ed23f2cb55dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C33ED23F2CB55DC9,
        GROUP_NAME,
        "count_rust_a_za_z_a_c33ed23f2cb55dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c33ed23f2cb55dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c33ed23f2cb55dc9)]
    fn native_c33ed23f2cb55dc9(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c33ed23f2cb55dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c33ed23f2cb55dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C33ED23F2CB55DC9,
        GROUP_NAME,
        "count_rust_a_za_z_a_c33ed23f2cb55dc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c33ed23f2cb55dc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c33ed23f2cb55dc9)]
    fn reference_c33ed23f2cb55dc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c33ed23f2cb55dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_006798edce381a31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_006798EDCE381A31,
        GROUP_NAME,
        "count_rust_xox_abprs_a_za_006798edce381a31"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_006798edce381a31)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_006798edce381a31)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_006798edce381a31)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_006798edce381a31)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_006798edce381a31)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_006798edce381a31)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_006798edce381a31)]
    #[bench::zero_run(args = (7usize), setup = setup_native_006798edce381a31)]
    #[bench::space_run(args = (8usize), setup = setup_native_006798edce381a31)]
    #[bench::newline_run(args = (9usize), setup = setup_native_006798edce381a31)]
    #[bench::alternating(args = (10usize), setup = setup_native_006798edce381a31)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_006798edce381a31)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_006798edce381a31)]
    fn native_006798edce381a31(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_006798edce381a31"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_006798edce381a31(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_006798EDCE381A31,
        GROUP_NAME,
        "count_rust_xox_abprs_a_za_006798edce381a31"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_006798edce381a31)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_006798edce381a31)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_006798edce381a31)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_006798edce381a31)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_006798edce381a31)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_006798edce381a31)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_006798edce381a31)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_006798edce381a31)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_006798edce381a31)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_006798edce381a31)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_006798edce381a31)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_006798edce381a31)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_006798edce381a31)]
    fn reference_006798edce381a31(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_006798edce381a31"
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
                criterion::BenchmarkId::new(NATIVE_28B218C6378F0D0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28b218c6378f0d0b(regime);
                    bencher.iter(|| native_28b218c6378f0d0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28B218C6378F0D0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28b218c6378f0d0b(regime);
                    bencher.iter(|| reference_28b218c6378f0d0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D57C1F140C31B151.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d57c1f140c31b151(regime);
                    bencher.iter(|| native_d57c1f140c31b151(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D57C1F140C31B151.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d57c1f140c31b151(regime);
                    bencher.iter(|| reference_d57c1f140c31b151(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E09F86776461B6C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e09f86776461b6c9(regime);
                    bencher.iter(|| native_e09f86776461b6c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E09F86776461B6C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e09f86776461b6c9(regime);
                    bencher.iter(|| reference_e09f86776461b6c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F6FF5FD5C7401C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f6ff5fd5c7401c8(regime);
                    bencher.iter(|| native_1f6ff5fd5c7401c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F6FF5FD5C7401C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f6ff5fd5c7401c8(regime);
                    bencher.iter(|| reference_1f6ff5fd5c7401c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6047EB815D1D0F51.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6047eb815d1d0f51(regime);
                    bencher.iter(|| native_6047eb815d1d0f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6047EB815D1D0F51.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6047eb815d1d0f51(regime);
                    bencher.iter(|| reference_6047eb815d1d0f51(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB138D598BAB7F77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab138d598bab7f77(regime);
                    bencher.iter(|| native_ab138d598bab7f77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB138D598BAB7F77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab138d598bab7f77(regime);
                    bencher.iter(|| reference_ab138d598bab7f77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1ED84A059BED85CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ed84a059bed85cf(regime);
                    bencher.iter(|| native_1ed84a059bed85cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1ED84A059BED85CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ed84a059bed85cf(regime);
                    bencher.iter(|| reference_1ed84a059bed85cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6247495381E6F4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6247495381e6f4f(regime);
                    bencher.iter(|| native_f6247495381e6f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6247495381E6F4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6247495381e6f4f(regime);
                    bencher.iter(|| reference_f6247495381e6f4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5A5AD759CF513DE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5a5ad759cf513de(regime);
                    bencher.iter(|| native_c5a5ad759cf513de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5A5AD759CF513DE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5a5ad759cf513de(regime);
                    bencher.iter(|| reference_c5a5ad759cf513de(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D9F62BB0543B696.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d9f62bb0543b696(regime);
                    bencher.iter(|| native_7d9f62bb0543b696(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D9F62BB0543B696.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d9f62bb0543b696(regime);
                    bencher.iter(|| reference_7d9f62bb0543b696(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36C9D9FF06E24B4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36c9d9ff06e24b4f(regime);
                    bencher.iter(|| native_36c9d9ff06e24b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36C9D9FF06E24B4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36c9d9ff06e24b4f(regime);
                    bencher.iter(|| reference_36c9d9ff06e24b4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CF670511B2C29D1B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cf670511b2c29d1b(regime);
                    bencher.iter(|| native_cf670511b2c29d1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF670511B2C29D1B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf670511b2c29d1b(regime);
                    bencher.iter(|| reference_cf670511b2c29d1b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D37220896F0FE839.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d37220896f0fe839(regime);
                    bencher.iter(|| native_d37220896f0fe839(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D37220896F0FE839.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d37220896f0fe839(regime);
                    bencher.iter(|| reference_d37220896f0fe839(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9A3B87597B72C76.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9a3b87597b72c76(regime);
                    bencher.iter(|| native_e9a3b87597b72c76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9A3B87597B72C76.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9a3b87597b72c76(regime);
                    bencher.iter(|| reference_e9a3b87597b72c76(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F85AA85F4A77FE82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f85aa85f4a77fe82(regime);
                    bencher.iter(|| native_f85aa85f4a77fe82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F85AA85F4A77FE82.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f85aa85f4a77fe82(regime);
                    bencher.iter(|| reference_f85aa85f4a77fe82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43CBA3C1C2A2EF50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43cba3c1c2a2ef50(regime);
                    bencher.iter(|| native_43cba3c1c2a2ef50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43CBA3C1C2A2EF50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43cba3c1c2a2ef50(regime);
                    bencher.iter(|| reference_43cba3c1c2a2ef50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4C4472306D64C20.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4c4472306d64c20(regime);
                    bencher.iter(|| native_f4c4472306d64c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4C4472306D64C20.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4c4472306d64c20(regime);
                    bencher.iter(|| reference_f4c4472306d64c20(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2502918D748F843.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2502918d748f843(regime);
                    bencher.iter(|| native_a2502918d748f843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A2502918D748F843.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a2502918d748f843(regime);
                    bencher.iter(|| reference_a2502918d748f843(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0EF7A15A50E677F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0ef7a15a50e677f(regime);
                    bencher.iter(|| native_c0ef7a15a50e677f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0EF7A15A50E677F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0ef7a15a50e677f(regime);
                    bencher.iter(|| reference_c0ef7a15a50e677f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D035071C88FF9041.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d035071c88ff9041(regime);
                    bencher.iter(|| native_d035071c88ff9041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D035071C88FF9041.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d035071c88ff9041(regime);
                    bencher.iter(|| reference_d035071c88ff9041(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5E4AA9B0B9A0FB2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5e4aa9b0b9a0fb2(regime);
                    bencher.iter(|| native_d5e4aa9b0b9a0fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5E4AA9B0B9A0FB2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5e4aa9b0b9a0fb2(regime);
                    bencher.iter(|| reference_d5e4aa9b0b9a0fb2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DFB7D6F5FE1EE2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dfb7d6f5fe1ee2a(regime);
                    bencher.iter(|| native_3dfb7d6f5fe1ee2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DFB7D6F5FE1EE2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dfb7d6f5fe1ee2a(regime);
                    bencher.iter(|| reference_3dfb7d6f5fe1ee2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B97C91C41F5EAC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b97c91c41f5eac0(regime);
                    bencher.iter(|| native_5b97c91c41f5eac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B97C91C41F5EAC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b97c91c41f5eac0(regime);
                    bencher.iter(|| reference_5b97c91c41f5eac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78EAD0BA9E1F171F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78ead0ba9e1f171f(regime);
                    bencher.iter(|| native_78ead0ba9e1f171f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78EAD0BA9E1F171F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78ead0ba9e1f171f(regime);
                    bencher.iter(|| reference_78ead0ba9e1f171f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85848472AEB49358.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85848472aeb49358(regime);
                    bencher.iter(|| native_85848472aeb49358(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_85848472AEB49358.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_85848472aeb49358(regime);
                    bencher.iter(|| reference_85848472aeb49358(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1CACEAAE447C95F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1caceaae447c95f(regime);
                    bencher.iter(|| native_c1caceaae447c95f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1CACEAAE447C95F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1caceaae447c95f(regime);
                    bencher.iter(|| reference_c1caceaae447c95f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EE5A1165FD1F453.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ee5a1165fd1f453(regime);
                    bencher.iter(|| native_2ee5a1165fd1f453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EE5A1165FD1F453.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ee5a1165fd1f453(regime);
                    bencher.iter(|| reference_2ee5a1165fd1f453(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_950F26F42B4A7274.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_950f26f42b4a7274(regime);
                    bencher.iter(|| native_950f26f42b4a7274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_950F26F42B4A7274.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_950f26f42b4a7274(regime);
                    bencher.iter(|| reference_950f26f42b4a7274(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A597381CF38DB1EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a597381cf38db1eb(regime);
                    bencher.iter(|| native_a597381cf38db1eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A597381CF38DB1EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a597381cf38db1eb(regime);
                    bencher.iter(|| reference_a597381cf38db1eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EEB8930EFF4CC1BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eeb8930eff4cc1bd(regime);
                    bencher.iter(|| native_eeb8930eff4cc1bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EEB8930EFF4CC1BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eeb8930eff4cc1bd(regime);
                    bencher.iter(|| reference_eeb8930eff4cc1bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C33ED23F2CB55DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c33ed23f2cb55dc9(regime);
                    bencher.iter(|| native_c33ed23f2cb55dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C33ED23F2CB55DC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c33ed23f2cb55dc9(regime);
                    bencher.iter(|| reference_c33ed23f2cb55dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_006798EDCE381A31.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_006798edce381a31(regime);
                    bencher.iter(|| native_006798edce381a31(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_006798EDCE381A31.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_006798edce381a31(regime);
                    bencher.iter(|| reference_006798edce381a31(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_28B218C6378F0D0B , REFERENCE_28B218C6378F0D0B , NATIVE_D57C1F140C31B151 , REFERENCE_D57C1F140C31B151 , NATIVE_E09F86776461B6C9 , REFERENCE_E09F86776461B6C9 , NATIVE_1F6FF5FD5C7401C8 , REFERENCE_1F6FF5FD5C7401C8 , NATIVE_6047EB815D1D0F51 , REFERENCE_6047EB815D1D0F51 , NATIVE_AB138D598BAB7F77 , REFERENCE_AB138D598BAB7F77 , NATIVE_1ED84A059BED85CF , REFERENCE_1ED84A059BED85CF , NATIVE_F6247495381E6F4F , REFERENCE_F6247495381E6F4F , NATIVE_C5A5AD759CF513DE , REFERENCE_C5A5AD759CF513DE , NATIVE_7D9F62BB0543B696 , REFERENCE_7D9F62BB0543B696 , NATIVE_36C9D9FF06E24B4F , REFERENCE_36C9D9FF06E24B4F , NATIVE_CF670511B2C29D1B , REFERENCE_CF670511B2C29D1B , NATIVE_D37220896F0FE839 , REFERENCE_D37220896F0FE839 , NATIVE_E9A3B87597B72C76 , REFERENCE_E9A3B87597B72C76 , NATIVE_F85AA85F4A77FE82 , REFERENCE_F85AA85F4A77FE82 , NATIVE_43CBA3C1C2A2EF50 , REFERENCE_43CBA3C1C2A2EF50 , NATIVE_F4C4472306D64C20 , REFERENCE_F4C4472306D64C20 , NATIVE_A2502918D748F843 , REFERENCE_A2502918D748F843 , NATIVE_C0EF7A15A50E677F , REFERENCE_C0EF7A15A50E677F , NATIVE_D035071C88FF9041 , REFERENCE_D035071C88FF9041 , NATIVE_D5E4AA9B0B9A0FB2 , REFERENCE_D5E4AA9B0B9A0FB2 , NATIVE_3DFB7D6F5FE1EE2A , REFERENCE_3DFB7D6F5FE1EE2A , NATIVE_5B97C91C41F5EAC0 , REFERENCE_5B97C91C41F5EAC0 , NATIVE_78EAD0BA9E1F171F , REFERENCE_78EAD0BA9E1F171F , NATIVE_85848472AEB49358 , REFERENCE_85848472AEB49358 , NATIVE_C1CACEAAE447C95F , REFERENCE_C1CACEAAE447C95F , NATIVE_2EE5A1165FD1F453 , REFERENCE_2EE5A1165FD1F453 , NATIVE_950F26F42B4A7274 , REFERENCE_950F26F42B4A7274 , NATIVE_A597381CF38DB1EB , REFERENCE_A597381CF38DB1EB , NATIVE_EEB8930EFF4CC1BD , REFERENCE_EEB8930EFF4CC1BD , NATIVE_C33ED23F2CB55DC9 , REFERENCE_C33ED23F2CB55DC9 , NATIVE_006798EDCE381A31 , REFERENCE_006798EDCE381A31] , } , } ,);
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
