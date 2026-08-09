//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_005";
regexity::regex!(Native0, "<Marker>([\\s\\S]*?)</Marker>", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "\"artists\":\\[(.*?)\\]", dialect = Rust);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "\\$\\$RUNTIME_GLOBAL_(.*?)\\$\\$", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "<title>(.*?)</title>", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "Location: ([^\\r\\n]*)", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "--------------- (.*) --------------\\n(.*)",
    dialect = Rust
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "/dns4/(?P<container>.*)/tcp/(?P<port>.*)",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "repo(.*)\\.store(\\d*).part([0-9]+).keys.txt",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "/ip4/(?P<host>.*)/tcp/(?P<port>.*)/p2p/(?P<host_id>.*)",
    dialect = Rust
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "p=(.*),(.*) v=(.*),(.*)", dialect = Rust);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "c Var '(.*)' direct represents '(.*)' with '(.*)'",
    dialect = Rust
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "c Var '(.*)' order represents '(.*)' with '(.*)'",
    dialect = Rust
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\{(.*)\\}", dialect = Rust);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "\\$\\(config ([^)]*)\\)", dialect = Rust);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "current parent commit is ([^.]*)\\.",
    dialect = Rust
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "]\\(([^)]*)\\)", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "!\\[([^\\]]*)\\]\\([^)]+\\)", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "```(\\w*)\\n.*?```", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?is)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
    dialect = Rust
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?is)-----BEGIN [^-\\r\\n]*PRIVATE KEY-----.*?-----END [^-\\r\\n]*PRIVATE KEY-----",
    dialect = Rust
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?is)<br\\s*/?>", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "#define\\s+(Q6_\\w+)\\s+__builtin_HEXAGON_(\\w+)",
    dialect = Rust
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "Local:\\s+(https?://\\S+)", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "#define\\s+(\\w+)", dialect = Rust);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "module\\s+(\\w+)", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "type\\s+(\\w+)", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "def\\s+(\\w+)", dialect = Rust);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "mod\\s+(\\w+)", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "fun\\s+(\\w+)", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "package\\s+(\\w+)", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "fn\\s+(\\w+)", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "const\\s+(\\w+)", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 14664usize,
        id: "4fcb70ab60714df2",
        pattern: "<Marker>([\\s\\S]*?)</Marker>",
        engine: "Rust regex",
        url: "https://github.com/PostPerfection/dcpdoctor/blob/175b71cc99861b9da45b38454734f4316d66a93e/rust/crates/dcpdoctor-core/src/validators.rs#L1196",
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
        index: 14641usize,
        id: "506974f89429e56d",
        pattern: "\"artists\":\\[(.*?)\\]",
        engine: "Rust regex",
        url: "https://github.com/twofolp/tucus-playes/blob/4229fa7b53a7f648418adc5487c7344326345de6/src-tauri/src/lib.rs#L3269",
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
        index: 6290usize,
        id: "50efc2d3e16605b0",
        pattern: "\\$\\$RUNTIME_GLOBAL_(.*?)\\$\\$",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_core/src/runtime_template.rs#L42",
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
        index: 14269usize,
        id: "8429bc453eabc6c8",
        pattern: "<title>(.*?)</title>",
        engine: "Rust regex",
        url: "https://github.com/cloudflare/pingora/blob/09696b51bc59315353d96686355861604d0bb48c/pingora/examples/client.rs#L51",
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
        index: 4944usize,
        id: "3b4403f7c28a03bd",
        pattern: "Location: ([^\\r\\n]*)",
        engine: "Rust regex",
        url: "https://github.com/PyO3/maturin/blob/479658ad9bce22c6e4955b2e47182111c166e37c/src/develop/mod.rs#L324",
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
        index: 3330usize,
        id: "419b9cbc9091b4fc",
        pattern: "--------------- (.*) --------------\\n(.*)",
        engine: "Rust regex",
        url: "https://github.com/tikv/tikv/blob/1ef0a1961c2f1647736730dfe72eefd8251ab778/cmd/tikv-ctl/src/main.rs#L1335",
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
        index: 14800usize,
        id: "5b8cdbdf1d8bbb95",
        pattern: "/dns4/(?P<container>.*)/tcp/(?P<port>.*)",
        engine: "Rust regex",
        url: "https://github.com/Autonomous-Times/distributed-static-site-generator-v1/blob/140e5bbe8cef3b31db14c6f4654093ef87a9dad2/src/tuDsgHelpers/multiaddr.rs#L27",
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
        index: 13701usize,
        id: "7132f69b54ac8a97",
        pattern: "repo(.*)\\.store(\\d*).part([0-9]+).keys.txt",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/mononoke/tools/packer/src/main.rs#L109",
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
        index: 14799usize,
        id: "817a6f1e0425a8e8",
        pattern: "/ip4/(?P<host>.*)/tcp/(?P<port>.*)/p2p/(?P<host_id>.*)",
        engine: "Rust regex",
        url: "https://github.com/Autonomous-Times/distributed-static-site-generator-v1/blob/140e5bbe8cef3b31db14c6f4654093ef87a9dad2/src/tuDsgHelpers/multiaddr.rs#L9",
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
        index: 14791usize,
        id: "a888fc2ac3645bc9",
        pattern: "p=(.*),(.*) v=(.*),(.*)",
        engine: "Rust regex",
        url: "https://github.com/nbrenwald/advent-of-code/blob/95e4fa72ad3c76393515b0523a1784f86c869eee/2024/day14/src/main.rs#L26",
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
        index: 14385usize,
        id: "b136fc3cf3ca1268",
        pattern: "c Var '(.*)' direct represents '(.*)' with '(.*)'",
        engine: "Rust regex",
        url: "https://github.com/stacs-cp/demystify-rs/blob/b173955ca181d8c1acd17b0ab77e049e00af7082/demystify/src/problem/parse.rs#L1694",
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
        index: 14386usize,
        id: "f07b360626874d25",
        pattern: "c Var '(.*)' order represents '(.*)' with '(.*)'",
        engine: "Rust regex",
        url: "https://github.com/stacs-cp/demystify-rs/blob/b173955ca181d8c1acd17b0ab77e049e00af7082/demystify/src/problem/parse.rs#L1695",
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
        index: 8449usize,
        id: "3d9ba4e239952bd0",
        pattern: "\\{(.*)\\}",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/cargo/blob/94ba974179df2adb3c911fadf361f03b84aa8f14/src/context/path.rs#L53",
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
        index: 6292usize,
        id: "4bf42ed118348a72",
        pattern: "\\$\\(config ([^)]*)\\)",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_common/src/legacy_configs/parser/resolver.rs#L151",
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
        index: 13175usize,
        id: "4d3444e2a3789fa6",
        pattern: "current parent commit is ([^.]*)\\.",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/scm/lib/workingcopy/src/workingcopy.rs#L819",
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
        index: 14867usize,
        id: "c9823ecb221bd379",
        pattern: "]\\(([^)]*)\\)",
        engine: "Rust regex",
        url: "https://github.com/jcdiv47/zednotes/blob/0c769cbb078d6a0deb64ca358ffad07522011a83/crates/editor/src/hover_links.rs#L975",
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
        index: 14646usize,
        id: "ac61bc9eecdf32bd",
        pattern: "!\\[([^\\]]*)\\]\\([^)]+\\)",
        engine: "Rust regex",
        url: "https://github.com/aftababu/SlashNotes_Collab_Project/blob/e6edc1e2c54eab679ba7bb5c4a8f0e9bf6e94965/src-tauri/src/lib.rs#L551",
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
        index: 13040usize,
        id: "896a22f0d5b93ae0",
        pattern: "```(\\w*)\\n.*?```",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/starlark-rust/starlark/src/docs/parse.rs#L212",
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
        index: 14091usize,
        id: "5c2686ba983a622a",
        pattern: "(?is)-----BEGIN [A-Z0-9 ]*PRIVATE KEY-----.*?-----END [A-Z0-9 ]*PRIVATE KEY-----",
        engine: "Rust regex",
        url: "https://github.com/unslothai/unsloth/blob/e1653bcd1da874466da48ee5360ff60fc10d7973/studio/src-tauri/src/diagnostics/redaction.rs#L103",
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
        index: 14609usize,
        id: "f8a8f8a8dca57300",
        pattern: "(?is)-----BEGIN [^-\\r\\n]*PRIVATE KEY-----.*?-----END [^-\\r\\n]*PRIVATE KEY-----",
        engine: "Rust regex",
        url: "https://github.com/blissito/ghostycode/blob/955b860e146f8f78ad4215a4748b19d8354cde61/crates/tui/src/commands/groups/session/export.rs#L766",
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
        index: 14577usize,
        id: "d78f12e19c0fc006",
        pattern: "(?is)<br\\s*/?>",
        engine: "Rust regex",
        url: "https://github.com/whatzhang/mdgo/blob/45e45543178ef442056d6297f7ec9b36e20c5b0b/tauri/src-tauri/src/core/document/html_clean.rs#L110",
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
        index: 14190usize,
        id: "026bb7f328c4693e",
        pattern: "#define\\s+(Q6_\\w+)\\s+__builtin_HEXAGON_(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/rust-lang/rust/blob/6bb812b714cce8e08864b7b569303f25ab08eaad/library/stdarch/crates/stdarch-gen-hexagon/src/scalar.rs#L309",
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
        index: 14089usize,
        id: "54da664af1fc462b",
        pattern: "Local:\\s+(https?://\\S+)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno/blob/1aa88c0388ba56970ec1bc7e8196bf688cb22ac9/cli/tools/desktop.rs#L1185",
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
        index: 14526usize,
        id: "05d32627250adbfa",
        pattern: "#define\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L401",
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
        index: 14530usize,
        id: "0adf4097ff65b28a",
        pattern: "module\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L519",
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
        index: 14516usize,
        id: "0f7301531eaf83da",
        pattern: "type\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L172",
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
        index: 14518usize,
        id: "156114c4acd59dcf",
        pattern: "def\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L236",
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
        index: 14514usize,
        id: "337d8b909c235948",
        pattern: "mod\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L170",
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
        index: 14527usize,
        id: "35b9524826409119",
        pattern: "fun\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L436",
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
        index: 14525usize,
        id: "405bdcc233b3b5a0",
        pattern: "package\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L320",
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
        index: 14510usize,
        id: "587336230d6a0a02",
        pattern: "fn\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L166",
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
        index: 14515usize,
        id: "65a8ddc408ffd437",
        pattern: "const\\s+(\\w+)",
        engine: "Rust regex",
        url: "https://github.com/Marssssss/OneAI/blob/323d2a9b7628d2fb8b53718b854226b101ec9dd3/crates/oneai-domain/src/repo_map.rs#L171",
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
    fn setup_native_4fcb70ab60714df2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FCB70AB60714DF2,
        GROUP_NAME,
        "count_rust_marker_s_s_marker_4fcb70ab60714df2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fcb70ab60714df2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fcb70ab60714df2)]
    fn native_4fcb70ab60714df2(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fcb70ab60714df2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fcb70ab60714df2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FCB70AB60714DF2,
        GROUP_NAME,
        "count_rust_marker_s_s_marker_4fcb70ab60714df2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fcb70ab60714df2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fcb70ab60714df2)]
    fn reference_4fcb70ab60714df2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fcb70ab60714df2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_506974f89429e56d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_506974F89429E56D,
        GROUP_NAME,
        "count_rust_artists_506974f89429e56d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_506974f89429e56d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_506974f89429e56d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_506974f89429e56d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_506974f89429e56d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_506974f89429e56d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_506974f89429e56d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_506974f89429e56d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_506974f89429e56d)]
    #[bench::space_run(args = (8usize), setup = setup_native_506974f89429e56d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_506974f89429e56d)]
    #[bench::alternating(args = (10usize), setup = setup_native_506974f89429e56d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_506974f89429e56d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_506974f89429e56d)]
    fn native_506974f89429e56d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_506974f89429e56d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_506974f89429e56d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_506974F89429E56D,
        GROUP_NAME,
        "count_rust_artists_506974f89429e56d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_506974f89429e56d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_506974f89429e56d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_506974f89429e56d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_506974f89429e56d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_506974f89429e56d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_506974f89429e56d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_506974f89429e56d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_506974f89429e56d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_506974f89429e56d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_506974f89429e56d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_506974f89429e56d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_506974f89429e56d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_506974f89429e56d)]
    fn reference_506974f89429e56d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_506974f89429e56d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50efc2d3e16605b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50EFC2D3E16605B0,
        GROUP_NAME,
        "count_rust_runtime_global_50efc2d3e16605b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50efc2d3e16605b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50efc2d3e16605b0)]
    fn native_50efc2d3e16605b0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50efc2d3e16605b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50efc2d3e16605b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50EFC2D3E16605B0,
        GROUP_NAME,
        "count_rust_runtime_global_50efc2d3e16605b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50efc2d3e16605b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50efc2d3e16605b0)]
    fn reference_50efc2d3e16605b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50efc2d3e16605b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8429bc453eabc6c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8429BC453EABC6C8,
        GROUP_NAME,
        "count_rust_title_title_8429bc453eabc6c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::space_run(args = (8usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::alternating(args = (10usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8429bc453eabc6c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8429bc453eabc6c8)]
    fn native_8429bc453eabc6c8(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8429bc453eabc6c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8429bc453eabc6c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8429BC453EABC6C8,
        GROUP_NAME,
        "count_rust_title_title_8429bc453eabc6c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8429bc453eabc6c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8429bc453eabc6c8)]
    fn reference_8429bc453eabc6c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8429bc453eabc6c8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b4403f7c28a03bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B4403F7C28A03BD,
        GROUP_NAME,
        "count_rust_location_r_n_3b4403f7c28a03bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b4403f7c28a03bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b4403f7c28a03bd)]
    fn native_3b4403f7c28a03bd(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b4403f7c28a03bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b4403f7c28a03bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B4403F7C28A03BD,
        GROUP_NAME,
        "count_rust_location_r_n_3b4403f7c28a03bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b4403f7c28a03bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b4403f7c28a03bd)]
    fn reference_3b4403f7c28a03bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b4403f7c28a03bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_419b9cbc9091b4fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_419B9CBC9091B4FC, GROUP_NAME, "count_rust_n_419b9cbc9091b4fc")]
    #[bench::empty(args = (0usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::space_run(args = (8usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::alternating(args = (10usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_419b9cbc9091b4fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_419b9cbc9091b4fc)]
    fn native_419b9cbc9091b4fc(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_419b9cbc9091b4fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_419b9cbc9091b4fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_419B9CBC9091B4FC,
        GROUP_NAME,
        "count_rust_n_419b9cbc9091b4fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_419b9cbc9091b4fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_419b9cbc9091b4fc)]
    fn reference_419b9cbc9091b4fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_419b9cbc9091b4fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b8cdbdf1d8bbb95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B8CDBDF1D8BBB95,
        GROUP_NAME,
        "count_rust_dns4_p_container_tcp_5b8cdbdf1d8bbb95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b8cdbdf1d8bbb95)]
    fn native_5b8cdbdf1d8bbb95(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b8cdbdf1d8bbb95"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b8cdbdf1d8bbb95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B8CDBDF1D8BBB95,
        GROUP_NAME,
        "count_rust_dns4_p_container_tcp_5b8cdbdf1d8bbb95"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b8cdbdf1d8bbb95)]
    fn reference_5b8cdbdf1d8bbb95(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b8cdbdf1d8bbb95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7132f69b54ac8a97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7132F69B54AC8A97,
        GROUP_NAME,
        "count_rust_repo_store_d_part_7132f69b54ac8a97"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::space_run(args = (8usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::alternating(args = (10usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7132f69b54ac8a97)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7132f69b54ac8a97)]
    fn native_7132f69b54ac8a97(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7132f69b54ac8a97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7132f69b54ac8a97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7132F69B54AC8A97,
        GROUP_NAME,
        "count_rust_repo_store_d_part_7132f69b54ac8a97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7132f69b54ac8a97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7132f69b54ac8a97)]
    fn reference_7132f69b54ac8a97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7132f69b54ac8a97"
        );
        std::hint::black_box(result)
    }
    fn setup_native_817a6f1e0425a8e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_817A6F1E0425A8E8,
        GROUP_NAME,
        "count_rust_ip4_p_host_tcp_817a6f1e0425a8e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_817a6f1e0425a8e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_817a6f1e0425a8e8)]
    fn native_817a6f1e0425a8e8(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_817a6f1e0425a8e8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_817a6f1e0425a8e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_817A6F1E0425A8E8,
        GROUP_NAME,
        "count_rust_ip4_p_host_tcp_817a6f1e0425a8e8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_817a6f1e0425a8e8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_817a6f1e0425a8e8)]
    fn reference_817a6f1e0425a8e8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_817a6f1e0425a8e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a888fc2ac3645bc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_A888FC2AC3645BC9, GROUP_NAME, "count_rust_p_v_a888fc2ac3645bc9")]
    #[bench::empty(args = (0usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a888fc2ac3645bc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a888fc2ac3645bc9)]
    fn native_a888fc2ac3645bc9(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a888fc2ac3645bc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a888fc2ac3645bc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A888FC2AC3645BC9,
        GROUP_NAME,
        "count_rust_p_v_a888fc2ac3645bc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a888fc2ac3645bc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a888fc2ac3645bc9)]
    fn reference_a888fc2ac3645bc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a888fc2ac3645bc9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b136fc3cf3ca1268(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B136FC3CF3CA1268,
        GROUP_NAME,
        "count_rust_c_var_direct_represents_b136fc3cf3ca1268"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::space_run(args = (8usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::alternating(args = (10usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b136fc3cf3ca1268)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b136fc3cf3ca1268)]
    fn native_b136fc3cf3ca1268(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b136fc3cf3ca1268"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b136fc3cf3ca1268(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B136FC3CF3CA1268,
        GROUP_NAME,
        "count_rust_c_var_direct_represents_b136fc3cf3ca1268"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b136fc3cf3ca1268)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b136fc3cf3ca1268)]
    fn reference_b136fc3cf3ca1268(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b136fc3cf3ca1268"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f07b360626874d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F07B360626874D25,
        GROUP_NAME,
        "count_rust_c_var_order_represents_f07b360626874d25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f07b360626874d25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f07b360626874d25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f07b360626874d25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f07b360626874d25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f07b360626874d25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f07b360626874d25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f07b360626874d25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f07b360626874d25)]
    #[bench::space_run(args = (8usize), setup = setup_native_f07b360626874d25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f07b360626874d25)]
    #[bench::alternating(args = (10usize), setup = setup_native_f07b360626874d25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f07b360626874d25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f07b360626874d25)]
    fn native_f07b360626874d25(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f07b360626874d25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f07b360626874d25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F07B360626874D25,
        GROUP_NAME,
        "count_rust_c_var_order_represents_f07b360626874d25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f07b360626874d25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f07b360626874d25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f07b360626874d25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f07b360626874d25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f07b360626874d25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f07b360626874d25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f07b360626874d25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f07b360626874d25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f07b360626874d25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f07b360626874d25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f07b360626874d25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f07b360626874d25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f07b360626874d25)]
    fn reference_f07b360626874d25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f07b360626874d25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3d9ba4e239952bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3D9BA4E239952BD0,
        GROUP_NAME,
        "count_rust_pattern_3d9ba4e239952bd0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::space_run(args = (8usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::alternating(args = (10usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3d9ba4e239952bd0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3d9ba4e239952bd0)]
    fn native_3d9ba4e239952bd0(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3d9ba4e239952bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3d9ba4e239952bd0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3D9BA4E239952BD0,
        GROUP_NAME,
        "count_rust_pattern_3d9ba4e239952bd0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3d9ba4e239952bd0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3d9ba4e239952bd0)]
    fn reference_3d9ba4e239952bd0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3d9ba4e239952bd0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bf42ed118348a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BF42ED118348A72,
        GROUP_NAME,
        "count_rust_config_4bf42ed118348a72"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bf42ed118348a72)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bf42ed118348a72)]
    fn native_4bf42ed118348a72(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bf42ed118348a72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4bf42ed118348a72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BF42ED118348A72,
        GROUP_NAME,
        "count_rust_config_4bf42ed118348a72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4bf42ed118348a72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4bf42ed118348a72)]
    fn reference_4bf42ed118348a72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4bf42ed118348a72"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4d3444e2a3789fa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4D3444E2A3789FA6,
        GROUP_NAME,
        "count_rust_current_parent_commit_is_4d3444e2a3789fa6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::space_run(args = (8usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::alternating(args = (10usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4d3444e2a3789fa6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4d3444e2a3789fa6)]
    fn native_4d3444e2a3789fa6(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4d3444e2a3789fa6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4d3444e2a3789fa6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4D3444E2A3789FA6,
        GROUP_NAME,
        "count_rust_current_parent_commit_is_4d3444e2a3789fa6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4d3444e2a3789fa6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4d3444e2a3789fa6)]
    fn reference_4d3444e2a3789fa6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4d3444e2a3789fa6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c9823ecb221bd379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C9823ECB221BD379,
        GROUP_NAME,
        "count_rust_pattern_c9823ecb221bd379"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::space_run(args = (8usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::alternating(args = (10usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c9823ecb221bd379)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c9823ecb221bd379)]
    fn native_c9823ecb221bd379(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c9823ecb221bd379"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c9823ecb221bd379(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C9823ECB221BD379,
        GROUP_NAME,
        "count_rust_pattern_c9823ecb221bd379"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c9823ecb221bd379)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c9823ecb221bd379)]
    fn reference_c9823ecb221bd379(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c9823ecb221bd379"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac61bc9eecdf32bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC61BC9EECDF32BD,
        GROUP_NAME,
        "count_rust_pattern_ac61bc9eecdf32bd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac61bc9eecdf32bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac61bc9eecdf32bd)]
    fn native_ac61bc9eecdf32bd(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac61bc9eecdf32bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac61bc9eecdf32bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC61BC9EECDF32BD,
        GROUP_NAME,
        "count_rust_pattern_ac61bc9eecdf32bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac61bc9eecdf32bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac61bc9eecdf32bd)]
    fn reference_ac61bc9eecdf32bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac61bc9eecdf32bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_896a22f0d5b93ae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_896A22F0D5B93AE0, GROUP_NAME, "count_rust_w_n_896a22f0d5b93ae0")]
    #[bench::empty(args = (0usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::space_run(args = (8usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::alternating(args = (10usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_896a22f0d5b93ae0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_896a22f0d5b93ae0)]
    fn native_896a22f0d5b93ae0(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_896a22f0d5b93ae0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_896a22f0d5b93ae0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_896A22F0D5B93AE0,
        GROUP_NAME,
        "count_rust_w_n_896a22f0d5b93ae0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_896a22f0d5b93ae0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_896a22f0d5b93ae0)]
    fn reference_896a22f0d5b93ae0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_896a22f0d5b93ae0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c2686ba983a622a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C2686BA983A622A,
        GROUP_NAME,
        "count_rust_is_begin_a_z0_5c2686ba983a622a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c2686ba983a622a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c2686ba983a622a)]
    fn native_5c2686ba983a622a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c2686ba983a622a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c2686ba983a622a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C2686BA983A622A,
        GROUP_NAME,
        "count_rust_is_begin_a_z0_5c2686ba983a622a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c2686ba983a622a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c2686ba983a622a)]
    fn reference_5c2686ba983a622a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c2686ba983a622a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f8a8f8a8dca57300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F8A8F8A8DCA57300,
        GROUP_NAME,
        "count_rust_is_begin_r_n_f8a8f8a8dca57300"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::space_run(args = (8usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::alternating(args = (10usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f8a8f8a8dca57300)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f8a8f8a8dca57300)]
    fn native_f8a8f8a8dca57300(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f8a8f8a8dca57300"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f8a8f8a8dca57300(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F8A8F8A8DCA57300,
        GROUP_NAME,
        "count_rust_is_begin_r_n_f8a8f8a8dca57300"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f8a8f8a8dca57300)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f8a8f8a8dca57300)]
    fn reference_f8a8f8a8dca57300(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f8a8f8a8dca57300"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d78f12e19c0fc006(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D78F12E19C0FC006,
        GROUP_NAME,
        "count_rust_is_br_s_d78f12e19c0fc006"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::space_run(args = (8usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::alternating(args = (10usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d78f12e19c0fc006)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d78f12e19c0fc006)]
    fn native_d78f12e19c0fc006(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d78f12e19c0fc006"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d78f12e19c0fc006(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D78F12E19C0FC006,
        GROUP_NAME,
        "count_rust_is_br_s_d78f12e19c0fc006"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d78f12e19c0fc006)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d78f12e19c0fc006)]
    fn reference_d78f12e19c0fc006(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d78f12e19c0fc006"
        );
        std::hint::black_box(result)
    }
    fn setup_native_026bb7f328c4693e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_026BB7F328C4693E,
        GROUP_NAME,
        "count_rust_define_s_q6_w_026bb7f328c4693e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::space_run(args = (8usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::alternating(args = (10usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_026bb7f328c4693e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_026bb7f328c4693e)]
    fn native_026bb7f328c4693e(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_026bb7f328c4693e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_026bb7f328c4693e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_026BB7F328C4693E,
        GROUP_NAME,
        "count_rust_define_s_q6_w_026bb7f328c4693e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_026bb7f328c4693e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_026bb7f328c4693e)]
    fn reference_026bb7f328c4693e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_026bb7f328c4693e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_54da664af1fc462b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_54DA664AF1FC462B,
        GROUP_NAME,
        "count_rust_local_s_https_s_54da664af1fc462b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_54da664af1fc462b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_54da664af1fc462b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_54da664af1fc462b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_54da664af1fc462b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_54da664af1fc462b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_54da664af1fc462b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_54da664af1fc462b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_54da664af1fc462b)]
    #[bench::space_run(args = (8usize), setup = setup_native_54da664af1fc462b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_54da664af1fc462b)]
    #[bench::alternating(args = (10usize), setup = setup_native_54da664af1fc462b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_54da664af1fc462b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_54da664af1fc462b)]
    fn native_54da664af1fc462b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_54da664af1fc462b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_54da664af1fc462b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_54DA664AF1FC462B,
        GROUP_NAME,
        "count_rust_local_s_https_s_54da664af1fc462b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_54da664af1fc462b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_54da664af1fc462b)]
    fn reference_54da664af1fc462b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_54da664af1fc462b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_05d32627250adbfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_05D32627250ADBFA,
        GROUP_NAME,
        "count_rust_define_s_w_05d32627250adbfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_05d32627250adbfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_05d32627250adbfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_05d32627250adbfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_05d32627250adbfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_05d32627250adbfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_05d32627250adbfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_05d32627250adbfa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_05d32627250adbfa)]
    #[bench::space_run(args = (8usize), setup = setup_native_05d32627250adbfa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_05d32627250adbfa)]
    #[bench::alternating(args = (10usize), setup = setup_native_05d32627250adbfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_05d32627250adbfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_05d32627250adbfa)]
    fn native_05d32627250adbfa(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_05d32627250adbfa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_05d32627250adbfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_05D32627250ADBFA,
        GROUP_NAME,
        "count_rust_define_s_w_05d32627250adbfa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_05d32627250adbfa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_05d32627250adbfa)]
    fn reference_05d32627250adbfa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_05d32627250adbfa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0adf4097ff65b28a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0ADF4097FF65B28A,
        GROUP_NAME,
        "count_rust_module_s_w_0adf4097ff65b28a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::space_run(args = (8usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::alternating(args = (10usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0adf4097ff65b28a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0adf4097ff65b28a)]
    fn native_0adf4097ff65b28a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0adf4097ff65b28a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0adf4097ff65b28a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ADF4097FF65B28A,
        GROUP_NAME,
        "count_rust_module_s_w_0adf4097ff65b28a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0adf4097ff65b28a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0adf4097ff65b28a)]
    fn reference_0adf4097ff65b28a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0adf4097ff65b28a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0f7301531eaf83da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0F7301531EAF83DA,
        GROUP_NAME,
        "count_rust_type_s_w_0f7301531eaf83da"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::space_run(args = (8usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::alternating(args = (10usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0f7301531eaf83da)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0f7301531eaf83da)]
    fn native_0f7301531eaf83da(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0f7301531eaf83da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0f7301531eaf83da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0F7301531EAF83DA,
        GROUP_NAME,
        "count_rust_type_s_w_0f7301531eaf83da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0f7301531eaf83da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0f7301531eaf83da)]
    fn reference_0f7301531eaf83da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0f7301531eaf83da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_156114c4acd59dcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_156114C4ACD59DCF,
        GROUP_NAME,
        "count_rust_def_s_w_156114c4acd59dcf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::space_run(args = (8usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::alternating(args = (10usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_156114c4acd59dcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_156114c4acd59dcf)]
    fn native_156114c4acd59dcf(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_156114c4acd59dcf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_156114c4acd59dcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_156114C4ACD59DCF,
        GROUP_NAME,
        "count_rust_def_s_w_156114c4acd59dcf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_156114c4acd59dcf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_156114c4acd59dcf)]
    fn reference_156114c4acd59dcf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_156114c4acd59dcf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_337d8b909c235948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_337D8B909C235948,
        GROUP_NAME,
        "count_rust_mod_s_w_337d8b909c235948"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_337d8b909c235948)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_337d8b909c235948)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_337d8b909c235948)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_337d8b909c235948)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_337d8b909c235948)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_337d8b909c235948)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_337d8b909c235948)]
    #[bench::zero_run(args = (7usize), setup = setup_native_337d8b909c235948)]
    #[bench::space_run(args = (8usize), setup = setup_native_337d8b909c235948)]
    #[bench::newline_run(args = (9usize), setup = setup_native_337d8b909c235948)]
    #[bench::alternating(args = (10usize), setup = setup_native_337d8b909c235948)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_337d8b909c235948)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_337d8b909c235948)]
    fn native_337d8b909c235948(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_337d8b909c235948"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_337d8b909c235948(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_337D8B909C235948,
        GROUP_NAME,
        "count_rust_mod_s_w_337d8b909c235948"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_337d8b909c235948)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_337d8b909c235948)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_337d8b909c235948)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_337d8b909c235948)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_337d8b909c235948)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_337d8b909c235948)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_337d8b909c235948)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_337d8b909c235948)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_337d8b909c235948)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_337d8b909c235948)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_337d8b909c235948)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_337d8b909c235948)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_337d8b909c235948)]
    fn reference_337d8b909c235948(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_337d8b909c235948"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35b9524826409119(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35B9524826409119,
        GROUP_NAME,
        "count_rust_fun_s_w_35b9524826409119"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35b9524826409119)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35b9524826409119)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35b9524826409119)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35b9524826409119)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35b9524826409119)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35b9524826409119)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35b9524826409119)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35b9524826409119)]
    #[bench::space_run(args = (8usize), setup = setup_native_35b9524826409119)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35b9524826409119)]
    #[bench::alternating(args = (10usize), setup = setup_native_35b9524826409119)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35b9524826409119)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35b9524826409119)]
    fn native_35b9524826409119(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35b9524826409119"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35b9524826409119(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35B9524826409119,
        GROUP_NAME,
        "count_rust_fun_s_w_35b9524826409119"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35b9524826409119)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35b9524826409119)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35b9524826409119)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35b9524826409119)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35b9524826409119)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35b9524826409119)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35b9524826409119)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35b9524826409119)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35b9524826409119)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35b9524826409119)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35b9524826409119)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35b9524826409119)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35b9524826409119)]
    fn reference_35b9524826409119(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35b9524826409119"
        );
        std::hint::black_box(result)
    }
    fn setup_native_405bdcc233b3b5a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_405BDCC233B3B5A0,
        GROUP_NAME,
        "count_rust_package_s_w_405bdcc233b3b5a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_405bdcc233b3b5a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_405bdcc233b3b5a0)]
    fn native_405bdcc233b3b5a0(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_405bdcc233b3b5a0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_405bdcc233b3b5a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_405BDCC233B3B5A0,
        GROUP_NAME,
        "count_rust_package_s_w_405bdcc233b3b5a0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_405bdcc233b3b5a0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_405bdcc233b3b5a0)]
    fn reference_405bdcc233b3b5a0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_405bdcc233b3b5a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_587336230d6a0a02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_587336230D6A0A02,
        GROUP_NAME,
        "count_rust_fn_s_w_587336230d6a0a02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_587336230d6a0a02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_587336230d6a0a02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_587336230d6a0a02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_587336230d6a0a02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_587336230d6a0a02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_587336230d6a0a02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_587336230d6a0a02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_587336230d6a0a02)]
    #[bench::space_run(args = (8usize), setup = setup_native_587336230d6a0a02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_587336230d6a0a02)]
    #[bench::alternating(args = (10usize), setup = setup_native_587336230d6a0a02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_587336230d6a0a02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_587336230d6a0a02)]
    fn native_587336230d6a0a02(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_587336230d6a0a02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_587336230d6a0a02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_587336230D6A0A02,
        GROUP_NAME,
        "count_rust_fn_s_w_587336230d6a0a02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_587336230d6a0a02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_587336230d6a0a02)]
    fn reference_587336230d6a0a02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_587336230d6a0a02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65a8ddc408ffd437(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65A8DDC408FFD437,
        GROUP_NAME,
        "count_rust_const_s_w_65a8ddc408ffd437"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::space_run(args = (8usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::alternating(args = (10usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65a8ddc408ffd437)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65a8ddc408ffd437)]
    fn native_65a8ddc408ffd437(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65a8ddc408ffd437"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65a8ddc408ffd437(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65A8DDC408FFD437,
        GROUP_NAME,
        "count_rust_const_s_w_65a8ddc408ffd437"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65a8ddc408ffd437)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65a8ddc408ffd437)]
    fn reference_65a8ddc408ffd437(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65a8ddc408ffd437"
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
                criterion::BenchmarkId::new(NATIVE_4FCB70AB60714DF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fcb70ab60714df2(regime);
                    bencher.iter(|| native_4fcb70ab60714df2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FCB70AB60714DF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fcb70ab60714df2(regime);
                    bencher.iter(|| reference_4fcb70ab60714df2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_506974F89429E56D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_506974f89429e56d(regime);
                    bencher.iter(|| native_506974f89429e56d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_506974F89429E56D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_506974f89429e56d(regime);
                    bencher.iter(|| reference_506974f89429e56d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50EFC2D3E16605B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50efc2d3e16605b0(regime);
                    bencher.iter(|| native_50efc2d3e16605b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50EFC2D3E16605B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50efc2d3e16605b0(regime);
                    bencher.iter(|| reference_50efc2d3e16605b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8429BC453EABC6C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8429bc453eabc6c8(regime);
                    bencher.iter(|| native_8429bc453eabc6c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8429BC453EABC6C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8429bc453eabc6c8(regime);
                    bencher.iter(|| reference_8429bc453eabc6c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B4403F7C28A03BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b4403f7c28a03bd(regime);
                    bencher.iter(|| native_3b4403f7c28a03bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B4403F7C28A03BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b4403f7c28a03bd(regime);
                    bencher.iter(|| reference_3b4403f7c28a03bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_419B9CBC9091B4FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_419b9cbc9091b4fc(regime);
                    bencher.iter(|| native_419b9cbc9091b4fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_419B9CBC9091B4FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_419b9cbc9091b4fc(regime);
                    bencher.iter(|| reference_419b9cbc9091b4fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B8CDBDF1D8BBB95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b8cdbdf1d8bbb95(regime);
                    bencher.iter(|| native_5b8cdbdf1d8bbb95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B8CDBDF1D8BBB95.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b8cdbdf1d8bbb95(regime);
                    bencher.iter(|| reference_5b8cdbdf1d8bbb95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7132F69B54AC8A97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7132f69b54ac8a97(regime);
                    bencher.iter(|| native_7132f69b54ac8a97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7132F69B54AC8A97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7132f69b54ac8a97(regime);
                    bencher.iter(|| reference_7132f69b54ac8a97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_817A6F1E0425A8E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_817a6f1e0425a8e8(regime);
                    bencher.iter(|| native_817a6f1e0425a8e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_817A6F1E0425A8E8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_817a6f1e0425a8e8(regime);
                    bencher.iter(|| reference_817a6f1e0425a8e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A888FC2AC3645BC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a888fc2ac3645bc9(regime);
                    bencher.iter(|| native_a888fc2ac3645bc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A888FC2AC3645BC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a888fc2ac3645bc9(regime);
                    bencher.iter(|| reference_a888fc2ac3645bc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B136FC3CF3CA1268.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b136fc3cf3ca1268(regime);
                    bencher.iter(|| native_b136fc3cf3ca1268(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B136FC3CF3CA1268.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b136fc3cf3ca1268(regime);
                    bencher.iter(|| reference_b136fc3cf3ca1268(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F07B360626874D25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f07b360626874d25(regime);
                    bencher.iter(|| native_f07b360626874d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F07B360626874D25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f07b360626874d25(regime);
                    bencher.iter(|| reference_f07b360626874d25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3D9BA4E239952BD0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3d9ba4e239952bd0(regime);
                    bencher.iter(|| native_3d9ba4e239952bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3D9BA4E239952BD0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3d9ba4e239952bd0(regime);
                    bencher.iter(|| reference_3d9ba4e239952bd0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BF42ED118348A72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bf42ed118348a72(regime);
                    bencher.iter(|| native_4bf42ed118348a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BF42ED118348A72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4bf42ed118348a72(regime);
                    bencher.iter(|| reference_4bf42ed118348a72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4D3444E2A3789FA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4d3444e2a3789fa6(regime);
                    bencher.iter(|| native_4d3444e2a3789fa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4D3444E2A3789FA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4d3444e2a3789fa6(regime);
                    bencher.iter(|| reference_4d3444e2a3789fa6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C9823ECB221BD379.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c9823ecb221bd379(regime);
                    bencher.iter(|| native_c9823ecb221bd379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C9823ECB221BD379.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c9823ecb221bd379(regime);
                    bencher.iter(|| reference_c9823ecb221bd379(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC61BC9EECDF32BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac61bc9eecdf32bd(regime);
                    bencher.iter(|| native_ac61bc9eecdf32bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC61BC9EECDF32BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac61bc9eecdf32bd(regime);
                    bencher.iter(|| reference_ac61bc9eecdf32bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_896A22F0D5B93AE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_896a22f0d5b93ae0(regime);
                    bencher.iter(|| native_896a22f0d5b93ae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_896A22F0D5B93AE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_896a22f0d5b93ae0(regime);
                    bencher.iter(|| reference_896a22f0d5b93ae0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C2686BA983A622A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c2686ba983a622a(regime);
                    bencher.iter(|| native_5c2686ba983a622a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C2686BA983A622A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c2686ba983a622a(regime);
                    bencher.iter(|| reference_5c2686ba983a622a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F8A8F8A8DCA57300.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f8a8f8a8dca57300(regime);
                    bencher.iter(|| native_f8a8f8a8dca57300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F8A8F8A8DCA57300.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f8a8f8a8dca57300(regime);
                    bencher.iter(|| reference_f8a8f8a8dca57300(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D78F12E19C0FC006.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d78f12e19c0fc006(regime);
                    bencher.iter(|| native_d78f12e19c0fc006(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D78F12E19C0FC006.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d78f12e19c0fc006(regime);
                    bencher.iter(|| reference_d78f12e19c0fc006(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_026BB7F328C4693E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_026bb7f328c4693e(regime);
                    bencher.iter(|| native_026bb7f328c4693e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_026BB7F328C4693E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_026bb7f328c4693e(regime);
                    bencher.iter(|| reference_026bb7f328c4693e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_54DA664AF1FC462B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_54da664af1fc462b(regime);
                    bencher.iter(|| native_54da664af1fc462b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_54DA664AF1FC462B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_54da664af1fc462b(regime);
                    bencher.iter(|| reference_54da664af1fc462b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_05D32627250ADBFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_05d32627250adbfa(regime);
                    bencher.iter(|| native_05d32627250adbfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_05D32627250ADBFA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_05d32627250adbfa(regime);
                    bencher.iter(|| reference_05d32627250adbfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0ADF4097FF65B28A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0adf4097ff65b28a(regime);
                    bencher.iter(|| native_0adf4097ff65b28a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ADF4097FF65B28A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0adf4097ff65b28a(regime);
                    bencher.iter(|| reference_0adf4097ff65b28a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0F7301531EAF83DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0f7301531eaf83da(regime);
                    bencher.iter(|| native_0f7301531eaf83da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0F7301531EAF83DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0f7301531eaf83da(regime);
                    bencher.iter(|| reference_0f7301531eaf83da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_156114C4ACD59DCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_156114c4acd59dcf(regime);
                    bencher.iter(|| native_156114c4acd59dcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_156114C4ACD59DCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_156114c4acd59dcf(regime);
                    bencher.iter(|| reference_156114c4acd59dcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_337D8B909C235948.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_337d8b909c235948(regime);
                    bencher.iter(|| native_337d8b909c235948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_337D8B909C235948.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_337d8b909c235948(regime);
                    bencher.iter(|| reference_337d8b909c235948(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35B9524826409119.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35b9524826409119(regime);
                    bencher.iter(|| native_35b9524826409119(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35B9524826409119.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35b9524826409119(regime);
                    bencher.iter(|| reference_35b9524826409119(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_405BDCC233B3B5A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_405bdcc233b3b5a0(regime);
                    bencher.iter(|| native_405bdcc233b3b5a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_405BDCC233B3B5A0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_405bdcc233b3b5a0(regime);
                    bencher.iter(|| reference_405bdcc233b3b5a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_587336230D6A0A02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_587336230d6a0a02(regime);
                    bencher.iter(|| native_587336230d6a0a02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_587336230D6A0A02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_587336230d6a0a02(regime);
                    bencher.iter(|| reference_587336230d6a0a02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65A8DDC408FFD437.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65a8ddc408ffd437(regime);
                    bencher.iter(|| native_65a8ddc408ffd437(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65A8DDC408FFD437.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65a8ddc408ffd437(regime);
                    bencher.iter(|| reference_65a8ddc408ffd437(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_4FCB70AB60714DF2 , REFERENCE_4FCB70AB60714DF2 , NATIVE_506974F89429E56D , REFERENCE_506974F89429E56D , NATIVE_50EFC2D3E16605B0 , REFERENCE_50EFC2D3E16605B0 , NATIVE_8429BC453EABC6C8 , REFERENCE_8429BC453EABC6C8 , NATIVE_3B4403F7C28A03BD , REFERENCE_3B4403F7C28A03BD , NATIVE_419B9CBC9091B4FC , REFERENCE_419B9CBC9091B4FC , NATIVE_5B8CDBDF1D8BBB95 , REFERENCE_5B8CDBDF1D8BBB95 , NATIVE_7132F69B54AC8A97 , REFERENCE_7132F69B54AC8A97 , NATIVE_817A6F1E0425A8E8 , REFERENCE_817A6F1E0425A8E8 , NATIVE_A888FC2AC3645BC9 , REFERENCE_A888FC2AC3645BC9 , NATIVE_B136FC3CF3CA1268 , REFERENCE_B136FC3CF3CA1268 , NATIVE_F07B360626874D25 , REFERENCE_F07B360626874D25 , NATIVE_3D9BA4E239952BD0 , REFERENCE_3D9BA4E239952BD0 , NATIVE_4BF42ED118348A72 , REFERENCE_4BF42ED118348A72 , NATIVE_4D3444E2A3789FA6 , REFERENCE_4D3444E2A3789FA6 , NATIVE_C9823ECB221BD379 , REFERENCE_C9823ECB221BD379 , NATIVE_AC61BC9EECDF32BD , REFERENCE_AC61BC9EECDF32BD , NATIVE_896A22F0D5B93AE0 , REFERENCE_896A22F0D5B93AE0 , NATIVE_5C2686BA983A622A , REFERENCE_5C2686BA983A622A , NATIVE_F8A8F8A8DCA57300 , REFERENCE_F8A8F8A8DCA57300 , NATIVE_D78F12E19C0FC006 , REFERENCE_D78F12E19C0FC006 , NATIVE_026BB7F328C4693E , REFERENCE_026BB7F328C4693E , NATIVE_54DA664AF1FC462B , REFERENCE_54DA664AF1FC462B , NATIVE_05D32627250ADBFA , REFERENCE_05D32627250ADBFA , NATIVE_0ADF4097FF65B28A , REFERENCE_0ADF4097FF65B28A , NATIVE_0F7301531EAF83DA , REFERENCE_0F7301531EAF83DA , NATIVE_156114C4ACD59DCF , REFERENCE_156114C4ACD59DCF , NATIVE_337D8B909C235948 , REFERENCE_337D8B909C235948 , NATIVE_35B9524826409119 , REFERENCE_35B9524826409119 , NATIVE_405BDCC233B3B5A0 , REFERENCE_405BDCC233B3B5A0 , NATIVE_587336230D6A0A02 , REFERENCE_587336230D6A0A02 , NATIVE_65A8DDC408FFD437 , REFERENCE_65A8DDC408FFD437] , } , } ,);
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
