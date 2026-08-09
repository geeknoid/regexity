//! Count workloads for related rust expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_rust_repeat_unicode_anchored_002";
regexity::regex!(Native0, "^([.-]|[^a-zA-Z0-9_-])+", dialect = Rust);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^\\w+ (?P<uri>.+) HTTP/\\d(?:\\.\\d)?",
    dialect = Rust
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^[\\s]+from", dialect = Rust);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "^[\\s]+at", dialect = Rust);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "\\A%+\\s?", dialect = Rust);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^[\\p{L}\\p{N}\\-_\\s]{1,64}$", dialect = Rust);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^\\d{4}[-/]\\d{2}[-/]\\d{2}[T ]\\d{2}:\\d{2}:\\d{2}[.,]?\\d*\\s*",
    dialect = Rust
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "(?s)^.*?Process exited with code (\\d+)\\n.*?Output:\\n(.*)$",
    dialect = Rust
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "^[ \\t\\r\\n]*\\n[^ \\t\\r\\n]", dialect = Rust);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "^\\s*(?<process_name>.+?)\\s*pid: (?<pid>[0-9]+)\\s*type: (?<resource_type>[^ ]*)\\s*([^ ]*)\\s*(.*?): (?<path>.*)",
    dialect = Rust
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "^\\s*([A-Za-z]+)", dialect = Rust);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "^\\s*([0-9]+)", dialect = Rust);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^\\s*(\\d+)\\s+(\\d+) TOTAL over \\d+ changed files?$",
    dialect = Rust
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(?i)^\\s*(?P<start>\\d*)-(?P<end>\\d*)\\s*$",
    dialect = Rust
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "(?i)^.*\\berr\\b.*$", dialect = Rust);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "(?i)^.*\\bwarn\\b.*$", dialect = Rust);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "^\\s*[},]", dialect = Rust);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(?i)^.*exception.*$", dialect = Rust);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "(?i)^.*failure.*$", dialect = Rust);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "(?i)^.*warning[\\s:\\[].*$", dialect = Rust);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "(?i)^.*failed.*$", dialect = Rust);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(?i)^.*panic.*$", dialect = Rust);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "(?i)^.*error[\\s:\\[].*$", dialect = Rust);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^\\d*\\s*\\S*\\s*0x\\w*\\s*(\\S*) \\+ \\d*$",
    dialect = Rust
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "^\\s*\\d*:\\s*(.*)$", dialect = Rust);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "^\\s*(-> )?.*$", dialect = Rust);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?i)^\\s*select\\s+\\*\\s+from\\s+([a-zA-Z0-9_\\-`\".*]+)\\s*$",
    dialect = Rust
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "(?s)^\\s*@(\\S+)", dialect = Rust);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "^\\s*\\[([^\\]]+)\\]\\s*$", dialect = Rust);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "^\\s*```([\\w+-]*)(.*)$", dialect = Rust);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "^\\s*note:", dialect = Rust);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "^\\s*help:", dialect = Rust);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9645usize,
        id: "e742e7d58b01d7b4",
        pattern: "^([.-]|[^a-zA-Z0-9_-])+",
        engine: "Rust regex",
        url: "https://github.com/web-infra-dev/rspack/blob/19f07b50cccabb05ec3eae47c79fb4d0a6889d11/crates/rspack_plugin_css/src/utils.rs#L477",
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
        index: 12301usize,
        id: "ad36451f05025b78",
        pattern: "^\\w+ (?P<uri>.+) HTTP/\\d(?:\\.\\d)?",
        engine: "Rust regex",
        url: "https://github.com/cloudflare/pingora/blob/09696b51bc59315353d96686355861604d0bb48c/pingora-core/src/protocols/http/v1/server.rs#L1753",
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
        index: 14264usize,
        id: "2f8be128830c4a8b",
        pattern: "^[\\s]+from",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/src/line_agg.rs#L609",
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
        index: 14263usize,
        id: "926cd29aa09529a2",
        pattern: "^[\\s]+at",
        engine: "Rust regex",
        url: "https://github.com/vectordotdev/vector/blob/1f7f0a70af1a3562625a95bc441545fa2dd4eef8/src/line_agg.rs#L583",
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
        index: 14116usize,
        id: "5af6af70163285c0",
        pattern: "\\A%+\\s?",
        engine: "Rust regex",
        url: "https://github.com/colbymchenry/codegraph/blob/6a056ec5db35172f9dc348f87b54ea415aa5169e/codegraph-kernel/src/docstring.rs#L58",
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
        index: 14740usize,
        id: "735c273d0674602f",
        pattern: "^[\\p{L}\\p{N}\\-_\\s]{1,64}$",
        engine: "Rust regex",
        url: "https://github.com/YUxiangLuo/miao/blob/32ef8ed61bff8eb5d6d1d4735d7c97703bd96cf2/crates/miao-core/src/validation.rs#L5",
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
        index: 14056usize,
        id: "ff5657947202cf55",
        pattern: "^\\d{4}[-/]\\d{2}[-/]\\d{2}[T ]\\d{2}:\\d{2}:\\d{2}[.,]?\\d*\\s*",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/system/log_cmd.rs#L15",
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
        index: 14882usize,
        id: "28f6e223c6d81a2f",
        pattern: "(?s)^.*?Process exited with code (\\d+)\\n.*?Output:\\n(.*)$",
        engine: "Rust regex",
        url: "https://github.com/az9713/codex-cli-tutorial/blob/30e832c6a5d8bfdf8b1da1314aa03a84f86d83e7/codex-rs/core/tests/suite/request_permissions.rs#L69",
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
        index: 10912usize,
        id: "3ce7730f90afc24d",
        pattern: "^[ \\t\\r\\n]*\\n[^ \\t\\r\\n]",
        engine: "Rust regex",
        url: "https://github.com/casey/just/blob/b20386abdbae867a49cdff6c3c0f2b547faa9b23/src/lexer.rs#L4",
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
        index: 12074usize,
        id: "b4ecb02142d6eb37",
        pattern: "^\\s*(?<process_name>.+?)\\s*pid: (?<pid>[0-9]+)\\s*type: (?<resource_type>[^ ]*)\\s*([^ ]*)\\s*(.*?): (?<path>.*)",
        engine: "Rust regex",
        url: "https://github.com/facebook/sapling/blob/ec5a6d75a0f6cccccdeeb78195281fcc4b532f93/eden/fs/cli_rs/edenfs-client/src/fsutil.rs#L62",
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
        index: 14309usize,
        id: "201205ceda1d8b2e",
        pattern: "^\\s*([A-Za-z]+)",
        engine: "Rust regex",
        url: "https://github.com/microsoft/agent-governance-toolkit/blob/46463ef8689433817fcc0c582a7881f515d4df15/agent-governance-rust/agentmesh/src/protocol_facets.rs#L537",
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
        index: 12079usize,
        id: "2cc2001860407386",
        pattern: "^\\s*([0-9]+)",
        engine: "Rust regex",
        url: "https://github.com/greymd/teip/blob/07a17777f135e3bdf1b3bf3776be0c01347a0829/src/stringutils.rs#L23",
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
        index: 12100usize,
        id: "473fc5be6536cbcd",
        pattern: "^\\s*(\\d+)\\s+(\\d+) TOTAL over \\d+ changed files?$",
        engine: "Rust regex",
        url: "https://github.com/starship/starship/blob/0b48f454da65c147b360c3d7357d16412d00df4c/src/modules/fossil_metrics.rs#L66",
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
        index: 1576usize,
        id: "ade2c876f9e7e6f8",
        pattern: "(?i)^\\s*(?P<start>\\d*)-(?P<end>\\d*)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/cloudflare/pingora/blob/09696b51bc59315353d96686355861604d0bb48c/pingora-proxy/src/proxy_cache.rs#L1078",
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
        index: 14026usize,
        id: "8ba8a12c9ab1d861",
        pattern: "(?i)^.*\\berr\\b.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L17",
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
        index: 14028usize,
        id: "0b6b63c467fc95d4",
        pattern: "(?i)^.*\\bwarn\\b.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L19",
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
        index: 14626usize,
        id: "9b97e79939c23845",
        pattern: "^\\s*[},]",
        engine: "Rust regex",
        url: "https://github.com/MamiyaTakuji2005/DvaDva/blob/32e442fc8933ad02f0e42615562849a8da1f1eb3/server/dvadva-agent/src/tools/file/replace.rs#L539",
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
        index: 14031usize,
        id: "fe01425309001bb3",
        pattern: "(?i)^.*exception.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L22",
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
        index: 14030usize,
        id: "3e91ef9ddcafd51a",
        pattern: "(?i)^.*failure.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L21",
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
        index: 14027usize,
        id: "61cd356995c3b5f6",
        pattern: "(?i)^.*warning[\\s:\\[].*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L18",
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
        index: 14029usize,
        id: "49e955f757bddb8f",
        pattern: "(?i)^.*failed.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L20",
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
        index: 14032usize,
        id: "78f7e6caabc32501",
        pattern: "(?i)^.*panic.*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L23",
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
        index: 14025usize,
        id: "0001894a5883bbf0",
        pattern: "(?i)^.*error[\\s:\\[].*$",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/rust/runner.rs#L16",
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
        index: 11958usize,
        id: "b8606d56545e2e43",
        pattern: "^\\d*\\s*\\S*\\s*0x\\w*\\s*(\\S*) \\+ \\d*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/subscribers/classify_server_stderr.rs#L104",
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
        index: 12205usize,
        id: "9fb42da9b344f104",
        pattern: "^\\s*\\d*:\\s*(.*)$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/subscribers/classify_server_stderr.rs#L85",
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
        index: 12046usize,
        id: "808ca80a0720fda5",
        pattern: "^\\s*(-> )?.*$",
        engine: "Rust regex",
        url: "https://github.com/facebook/buck2/blob/6200659522f23add84a9cd842e6689ba7556caca/app/buck2_client_ctx/src/subscribers/classify_server_stderr.rs#L112",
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
        index: 14296usize,
        id: "f02c8270780f2a68",
        pattern: "(?i)^\\s*select\\s+\\*\\s+from\\s+([a-zA-Z0-9_\\-`\".*]+)\\s*$",
        engine: "Rust regex",
        url: "https://github.com/cube-js/cube/blob/f00645aabe4a605a218b0e67250567b531dae026/rust/cube/cubesqlplanner/cubesqlplanner/src/planner/symbols/cube_symbol.rs#L118",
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
        index: 1734usize,
        id: "f1710b9044396c4e",
        pattern: "(?s)^\\s*@(\\S+)",
        engine: "Rust regex",
        url: "https://github.com/denoland/deno_doc/blob/3f60f02414ba3e4087fd4d36e110c6fa1ee5bf41/src/js_doc.rs#L16",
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
        index: 14389usize,
        id: "facd63200ce7c30a",
        pattern: "^\\s*\\[([^\\]]+)\\]\\s*$",
        engine: "Rust regex",
        url: "https://github.com/rvben/upd/blob/e9e228046f4cd15a9ebeb8f92930a1c8af160a68/src/updater/pyproject.rs#L982",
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
        index: 14124usize,
        id: "ef84a6a86bdae53d",
        pattern: "^\\s*```([\\w+-]*)(.*)$",
        engine: "Rust regex",
        url: "https://github.com/warpdotdev/warp/blob/066ec71b736fc3755e29f58f733deadbdac3d1af/app/src/ai/agent/util.rs#L24",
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
        index: 14052usize,
        id: "1b90ef856d70629c",
        pattern: "^\\s*note:",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L38",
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
        index: 14053usize,
        id: "3adc6adb142e4e6d",
        pattern: "^\\s*help:",
        engine: "Rust regex",
        url: "https://github.com/rtk-ai/rtk/blob/a93d63b9b99fbbdded5ce22cb83b9bc032b5b2a5/src/cmds/python/uv_cmd.rs#L39",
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
    fn setup_native_e742e7d58b01d7b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E742E7D58B01D7B4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e742e7d58b01d7b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e742e7d58b01d7b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e742e7d58b01d7b4)]
    fn native_e742e7d58b01d7b4(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e742e7d58b01d7b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e742e7d58b01d7b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E742E7D58B01D7B4,
        GROUP_NAME,
        "count_rust_a_za_z0_9_e742e7d58b01d7b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e742e7d58b01d7b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e742e7d58b01d7b4)]
    fn reference_e742e7d58b01d7b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e742e7d58b01d7b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad36451f05025b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD36451F05025B78,
        GROUP_NAME,
        "count_rust_w_p_uri_http_ad36451f05025b78"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad36451f05025b78)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad36451f05025b78)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad36451f05025b78)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad36451f05025b78)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad36451f05025b78)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad36451f05025b78)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad36451f05025b78)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad36451f05025b78)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad36451f05025b78)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad36451f05025b78)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad36451f05025b78)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad36451f05025b78)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad36451f05025b78)]
    fn native_ad36451f05025b78(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad36451f05025b78"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad36451f05025b78(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD36451F05025B78,
        GROUP_NAME,
        "count_rust_w_p_uri_http_ad36451f05025b78"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad36451f05025b78)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad36451f05025b78)]
    fn reference_ad36451f05025b78(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad36451f05025b78"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f8be128830c4a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F8BE128830C4A8B,
        GROUP_NAME,
        "count_rust_s_from_2f8be128830c4a8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f8be128830c4a8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f8be128830c4a8b)]
    fn native_2f8be128830c4a8b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f8be128830c4a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2f8be128830c4a8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2F8BE128830C4A8B,
        GROUP_NAME,
        "count_rust_s_from_2f8be128830c4a8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2f8be128830c4a8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2f8be128830c4a8b)]
    fn reference_2f8be128830c4a8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2f8be128830c4a8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_926cd29aa09529a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_926CD29AA09529A2,
        GROUP_NAME,
        "count_rust_s_at_926cd29aa09529a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_926cd29aa09529a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_926cd29aa09529a2)]
    fn native_926cd29aa09529a2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_926cd29aa09529a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_926cd29aa09529a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_926CD29AA09529A2,
        GROUP_NAME,
        "count_rust_s_at_926cd29aa09529a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_926cd29aa09529a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_926cd29aa09529a2)]
    fn reference_926cd29aa09529a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_926cd29aa09529a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5af6af70163285c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_5AF6AF70163285C0, GROUP_NAME, "count_rust_a_s_5af6af70163285c0")]
    #[bench::empty(args = (0usize), setup = setup_native_5af6af70163285c0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5af6af70163285c0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5af6af70163285c0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5af6af70163285c0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5af6af70163285c0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5af6af70163285c0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5af6af70163285c0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5af6af70163285c0)]
    #[bench::space_run(args = (8usize), setup = setup_native_5af6af70163285c0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5af6af70163285c0)]
    #[bench::alternating(args = (10usize), setup = setup_native_5af6af70163285c0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5af6af70163285c0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5af6af70163285c0)]
    fn native_5af6af70163285c0(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5af6af70163285c0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5af6af70163285c0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AF6AF70163285C0,
        GROUP_NAME,
        "count_rust_a_s_5af6af70163285c0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5af6af70163285c0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5af6af70163285c0)]
    fn reference_5af6af70163285c0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5af6af70163285c0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_735c273d0674602f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_735C273D0674602F,
        GROUP_NAME,
        "count_rust_p_l_p_n_735c273d0674602f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_735c273d0674602f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_735c273d0674602f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_735c273d0674602f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_735c273d0674602f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_735c273d0674602f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_735c273d0674602f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_735c273d0674602f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_735c273d0674602f)]
    #[bench::space_run(args = (8usize), setup = setup_native_735c273d0674602f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_735c273d0674602f)]
    #[bench::alternating(args = (10usize), setup = setup_native_735c273d0674602f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_735c273d0674602f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_735c273d0674602f)]
    fn native_735c273d0674602f(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_735c273d0674602f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_735c273d0674602f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_735C273D0674602F,
        GROUP_NAME,
        "count_rust_p_l_p_n_735c273d0674602f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_735c273d0674602f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_735c273d0674602f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_735c273d0674602f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_735c273d0674602f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_735c273d0674602f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_735c273d0674602f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_735c273d0674602f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_735c273d0674602f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_735c273d0674602f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_735c273d0674602f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_735c273d0674602f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_735c273d0674602f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_735c273d0674602f)]
    fn reference_735c273d0674602f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_735c273d0674602f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff5657947202cf55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF5657947202CF55,
        GROUP_NAME,
        "count_rust_d_4_d_2_ff5657947202cf55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff5657947202cf55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff5657947202cf55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff5657947202cf55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff5657947202cf55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff5657947202cf55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff5657947202cf55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff5657947202cf55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff5657947202cf55)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff5657947202cf55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff5657947202cf55)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff5657947202cf55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff5657947202cf55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff5657947202cf55)]
    fn native_ff5657947202cf55(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff5657947202cf55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff5657947202cf55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF5657947202CF55,
        GROUP_NAME,
        "count_rust_d_4_d_2_ff5657947202cf55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff5657947202cf55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff5657947202cf55)]
    fn reference_ff5657947202cf55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff5657947202cf55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_28f6e223c6d81a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_28F6E223C6D81A2F,
        GROUP_NAME,
        "count_rust_s_process_exited_with_28f6e223c6d81a2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_28f6e223c6d81a2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_28f6e223c6d81a2f)]
    fn native_28f6e223c6d81a2f(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_28f6e223c6d81a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28f6e223c6d81a2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28F6E223C6D81A2F,
        GROUP_NAME,
        "count_rust_s_process_exited_with_28f6e223c6d81a2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28f6e223c6d81a2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28f6e223c6d81a2f)]
    fn reference_28f6e223c6d81a2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28f6e223c6d81a2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ce7730f90afc24d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CE7730F90AFC24D,
        GROUP_NAME,
        "count_rust_t_r_n_n_3ce7730f90afc24d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ce7730f90afc24d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ce7730f90afc24d)]
    fn native_3ce7730f90afc24d(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ce7730f90afc24d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3ce7730f90afc24d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3CE7730F90AFC24D,
        GROUP_NAME,
        "count_rust_t_r_n_n_3ce7730f90afc24d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3ce7730f90afc24d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3ce7730f90afc24d)]
    fn reference_3ce7730f90afc24d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3ce7730f90afc24d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b4ecb02142d6eb37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B4ECB02142D6EB37,
        GROUP_NAME,
        "count_rust_s_process_name_s_b4ecb02142d6eb37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::space_run(args = (8usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::alternating(args = (10usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b4ecb02142d6eb37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b4ecb02142d6eb37)]
    fn native_b4ecb02142d6eb37(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b4ecb02142d6eb37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b4ecb02142d6eb37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B4ECB02142D6EB37,
        GROUP_NAME,
        "count_rust_s_process_name_s_b4ecb02142d6eb37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b4ecb02142d6eb37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b4ecb02142d6eb37)]
    fn reference_b4ecb02142d6eb37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b4ecb02142d6eb37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_201205ceda1d8b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_201205CEDA1D8B2E,
        GROUP_NAME,
        "count_rust_s_a_za_z_201205ceda1d8b2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_201205ceda1d8b2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_201205ceda1d8b2e)]
    fn native_201205ceda1d8b2e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_201205ceda1d8b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_201205ceda1d8b2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_201205CEDA1D8B2E,
        GROUP_NAME,
        "count_rust_s_a_za_z_201205ceda1d8b2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_201205ceda1d8b2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_201205ceda1d8b2e)]
    fn reference_201205ceda1d8b2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_201205ceda1d8b2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cc2001860407386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2CC2001860407386,
        GROUP_NAME,
        "count_rust_s_0_9_2cc2001860407386"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2cc2001860407386)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cc2001860407386)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cc2001860407386)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cc2001860407386)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cc2001860407386)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cc2001860407386)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cc2001860407386)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cc2001860407386)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cc2001860407386)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cc2001860407386)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cc2001860407386)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cc2001860407386)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cc2001860407386)]
    fn native_2cc2001860407386(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cc2001860407386"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2cc2001860407386(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2CC2001860407386,
        GROUP_NAME,
        "count_rust_s_0_9_2cc2001860407386"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2cc2001860407386)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2cc2001860407386)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2cc2001860407386)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2cc2001860407386)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2cc2001860407386)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2cc2001860407386)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2cc2001860407386)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2cc2001860407386)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2cc2001860407386)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2cc2001860407386)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2cc2001860407386)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2cc2001860407386)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2cc2001860407386)]
    fn reference_2cc2001860407386(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2cc2001860407386"
        );
        std::hint::black_box(result)
    }
    fn setup_native_473fc5be6536cbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_473FC5BE6536CBCD,
        GROUP_NAME,
        "count_rust_s_d_s_d_473fc5be6536cbcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::space_run(args = (8usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::alternating(args = (10usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_473fc5be6536cbcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_473fc5be6536cbcd)]
    fn native_473fc5be6536cbcd(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_473fc5be6536cbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_473fc5be6536cbcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_473FC5BE6536CBCD,
        GROUP_NAME,
        "count_rust_s_d_s_d_473fc5be6536cbcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_473fc5be6536cbcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_473fc5be6536cbcd)]
    fn reference_473fc5be6536cbcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_473fc5be6536cbcd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ade2c876f9e7e6f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ADE2C876F9E7E6F8,
        GROUP_NAME,
        "count_rust_i_s_p_start_ade2c876f9e7e6f8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ade2c876f9e7e6f8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ade2c876f9e7e6f8)]
    fn native_ade2c876f9e7e6f8(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ade2c876f9e7e6f8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ade2c876f9e7e6f8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADE2C876F9E7E6F8,
        GROUP_NAME,
        "count_rust_i_s_p_start_ade2c876f9e7e6f8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ade2c876f9e7e6f8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ade2c876f9e7e6f8)]
    fn reference_ade2c876f9e7e6f8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ade2c876f9e7e6f8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ba8a12c9ab1d861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BA8A12C9AB1D861,
        GROUP_NAME,
        "count_rust_i_berr_b_8ba8a12c9ab1d861"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ba8a12c9ab1d861)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ba8a12c9ab1d861)]
    fn native_8ba8a12c9ab1d861(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ba8a12c9ab1d861"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ba8a12c9ab1d861(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BA8A12C9AB1D861,
        GROUP_NAME,
        "count_rust_i_berr_b_8ba8a12c9ab1d861"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ba8a12c9ab1d861)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ba8a12c9ab1d861)]
    fn reference_8ba8a12c9ab1d861(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ba8a12c9ab1d861"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0b6b63c467fc95d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0B6B63C467FC95D4,
        GROUP_NAME,
        "count_rust_i_bwarn_b_0b6b63c467fc95d4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::space_run(args = (8usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::alternating(args = (10usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0b6b63c467fc95d4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0b6b63c467fc95d4)]
    fn native_0b6b63c467fc95d4(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0b6b63c467fc95d4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0b6b63c467fc95d4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0B6B63C467FC95D4,
        GROUP_NAME,
        "count_rust_i_bwarn_b_0b6b63c467fc95d4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0b6b63c467fc95d4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0b6b63c467fc95d4)]
    fn reference_0b6b63c467fc95d4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0b6b63c467fc95d4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9b97e79939c23845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_9B97E79939C23845, GROUP_NAME, "count_rust_s_9b97e79939c23845")]
    #[bench::empty(args = (0usize), setup = setup_native_9b97e79939c23845)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9b97e79939c23845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9b97e79939c23845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9b97e79939c23845)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9b97e79939c23845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9b97e79939c23845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9b97e79939c23845)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9b97e79939c23845)]
    #[bench::space_run(args = (8usize), setup = setup_native_9b97e79939c23845)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9b97e79939c23845)]
    #[bench::alternating(args = (10usize), setup = setup_native_9b97e79939c23845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9b97e79939c23845)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9b97e79939c23845)]
    fn native_9b97e79939c23845(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9b97e79939c23845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9b97e79939c23845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9B97E79939C23845,
        GROUP_NAME,
        "count_rust_s_9b97e79939c23845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9b97e79939c23845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9b97e79939c23845)]
    fn reference_9b97e79939c23845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9b97e79939c23845"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe01425309001bb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE01425309001BB3,
        GROUP_NAME,
        "count_rust_i_exception_fe01425309001bb3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe01425309001bb3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe01425309001bb3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe01425309001bb3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe01425309001bb3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe01425309001bb3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe01425309001bb3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe01425309001bb3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe01425309001bb3)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe01425309001bb3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe01425309001bb3)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe01425309001bb3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe01425309001bb3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe01425309001bb3)]
    fn native_fe01425309001bb3(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe01425309001bb3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe01425309001bb3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE01425309001BB3,
        GROUP_NAME,
        "count_rust_i_exception_fe01425309001bb3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe01425309001bb3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe01425309001bb3)]
    fn reference_fe01425309001bb3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe01425309001bb3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e91ef9ddcafd51a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E91EF9DDCAFD51A,
        GROUP_NAME,
        "count_rust_i_failure_3e91ef9ddcafd51a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e91ef9ddcafd51a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e91ef9ddcafd51a)]
    fn native_3e91ef9ddcafd51a(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e91ef9ddcafd51a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e91ef9ddcafd51a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E91EF9DDCAFD51A,
        GROUP_NAME,
        "count_rust_i_failure_3e91ef9ddcafd51a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e91ef9ddcafd51a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e91ef9ddcafd51a)]
    fn reference_3e91ef9ddcafd51a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e91ef9ddcafd51a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61cd356995c3b5f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61CD356995C3B5F6,
        GROUP_NAME,
        "count_rust_i_warning_s_61cd356995c3b5f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61cd356995c3b5f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61cd356995c3b5f6)]
    fn native_61cd356995c3b5f6(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61cd356995c3b5f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61cd356995c3b5f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61CD356995C3B5F6,
        GROUP_NAME,
        "count_rust_i_warning_s_61cd356995c3b5f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61cd356995c3b5f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61cd356995c3b5f6)]
    fn reference_61cd356995c3b5f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61cd356995c3b5f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_49e955f757bddb8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_49E955F757BDDB8F,
        GROUP_NAME,
        "count_rust_i_failed_49e955f757bddb8f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_49e955f757bddb8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_49e955f757bddb8f)]
    fn native_49e955f757bddb8f(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_49e955f757bddb8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_49e955f757bddb8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_49E955F757BDDB8F,
        GROUP_NAME,
        "count_rust_i_failed_49e955f757bddb8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_49e955f757bddb8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_49e955f757bddb8f)]
    fn reference_49e955f757bddb8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_49e955f757bddb8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78f7e6caabc32501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78F7E6CAABC32501,
        GROUP_NAME,
        "count_rust_i_panic_78f7e6caabc32501"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::space_run(args = (8usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::alternating(args = (10usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78f7e6caabc32501)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78f7e6caabc32501)]
    fn native_78f7e6caabc32501(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78f7e6caabc32501"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78f7e6caabc32501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78F7E6CAABC32501,
        GROUP_NAME,
        "count_rust_i_panic_78f7e6caabc32501"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78f7e6caabc32501)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78f7e6caabc32501)]
    fn reference_78f7e6caabc32501(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78f7e6caabc32501"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0001894a5883bbf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0001894A5883BBF0,
        GROUP_NAME,
        "count_rust_i_error_s_0001894a5883bbf0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::space_run(args = (8usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::alternating(args = (10usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0001894a5883bbf0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0001894a5883bbf0)]
    fn native_0001894a5883bbf0(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0001894a5883bbf0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0001894a5883bbf0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0001894A5883BBF0,
        GROUP_NAME,
        "count_rust_i_error_s_0001894a5883bbf0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0001894a5883bbf0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0001894a5883bbf0)]
    fn reference_0001894a5883bbf0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0001894a5883bbf0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b8606d56545e2e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B8606D56545E2E43,
        GROUP_NAME,
        "count_rust_d_s_s_s_b8606d56545e2e43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::space_run(args = (8usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::alternating(args = (10usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b8606d56545e2e43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b8606d56545e2e43)]
    fn native_b8606d56545e2e43(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b8606d56545e2e43"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8606d56545e2e43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8606D56545E2E43,
        GROUP_NAME,
        "count_rust_d_s_s_s_b8606d56545e2e43"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8606d56545e2e43)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8606d56545e2e43)]
    fn reference_b8606d56545e2e43(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8606d56545e2e43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9fb42da9b344f104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9FB42DA9B344F104,
        GROUP_NAME,
        "count_rust_s_d_s_9fb42da9b344f104"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::space_run(args = (8usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::alternating(args = (10usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9fb42da9b344f104)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9fb42da9b344f104)]
    fn native_9fb42da9b344f104(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9fb42da9b344f104"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9fb42da9b344f104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9FB42DA9B344F104,
        GROUP_NAME,
        "count_rust_s_d_s_9fb42da9b344f104"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9fb42da9b344f104)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9fb42da9b344f104)]
    fn reference_9fb42da9b344f104(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9fb42da9b344f104"
        );
        std::hint::black_box(result)
    }
    fn setup_native_808ca80a0720fda5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_808CA80A0720FDA5, GROUP_NAME, "count_rust_s_808ca80a0720fda5")]
    #[bench::empty(args = (0usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::space_run(args = (8usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::alternating(args = (10usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_808ca80a0720fda5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_808ca80a0720fda5)]
    fn native_808ca80a0720fda5(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_808ca80a0720fda5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_808ca80a0720fda5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_808CA80A0720FDA5,
        GROUP_NAME,
        "count_rust_s_808ca80a0720fda5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_808ca80a0720fda5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_808ca80a0720fda5)]
    fn reference_808ca80a0720fda5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_808ca80a0720fda5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f02c8270780f2a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F02C8270780F2A68,
        GROUP_NAME,
        "count_rust_i_s_select_s_f02c8270780f2a68"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::space_run(args = (8usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::alternating(args = (10usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f02c8270780f2a68)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f02c8270780f2a68)]
    fn native_f02c8270780f2a68(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f02c8270780f2a68"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f02c8270780f2a68(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F02C8270780F2A68,
        GROUP_NAME,
        "count_rust_i_s_select_s_f02c8270780f2a68"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f02c8270780f2a68)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f02c8270780f2a68)]
    fn reference_f02c8270780f2a68(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f02c8270780f2a68"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f1710b9044396c4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F1710B9044396C4E,
        GROUP_NAME,
        "count_rust_s_s_s_f1710b9044396c4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::space_run(args = (8usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::alternating(args = (10usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f1710b9044396c4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f1710b9044396c4e)]
    fn native_f1710b9044396c4e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f1710b9044396c4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f1710b9044396c4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F1710B9044396C4E,
        GROUP_NAME,
        "count_rust_s_s_s_f1710b9044396c4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f1710b9044396c4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f1710b9044396c4e)]
    fn reference_f1710b9044396c4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f1710b9044396c4e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_facd63200ce7c30a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FACD63200CE7C30A, GROUP_NAME, "count_rust_s_s_facd63200ce7c30a")]
    #[bench::empty(args = (0usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::space_run(args = (8usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::alternating(args = (10usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_facd63200ce7c30a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_facd63200ce7c30a)]
    fn native_facd63200ce7c30a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_facd63200ce7c30a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_facd63200ce7c30a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FACD63200CE7C30A,
        GROUP_NAME,
        "count_rust_s_s_facd63200ce7c30a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_facd63200ce7c30a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_facd63200ce7c30a)]
    fn reference_facd63200ce7c30a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_facd63200ce7c30a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef84a6a86bdae53d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EF84A6A86BDAE53D, GROUP_NAME, "count_rust_s_w_ef84a6a86bdae53d")]
    #[bench::empty(args = (0usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef84a6a86bdae53d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef84a6a86bdae53d)]
    fn native_ef84a6a86bdae53d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef84a6a86bdae53d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef84a6a86bdae53d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF84A6A86BDAE53D,
        GROUP_NAME,
        "count_rust_s_w_ef84a6a86bdae53d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef84a6a86bdae53d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef84a6a86bdae53d)]
    fn reference_ef84a6a86bdae53d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef84a6a86bdae53d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b90ef856d70629c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B90EF856D70629C,
        GROUP_NAME,
        "count_rust_s_note_1b90ef856d70629c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b90ef856d70629c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b90ef856d70629c)]
    fn native_1b90ef856d70629c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b90ef856d70629c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b90ef856d70629c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B90EF856D70629C,
        GROUP_NAME,
        "count_rust_s_note_1b90ef856d70629c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b90ef856d70629c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b90ef856d70629c)]
    fn reference_1b90ef856d70629c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b90ef856d70629c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3adc6adb142e4e6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3ADC6ADB142E4E6D,
        GROUP_NAME,
        "count_rust_s_help_3adc6adb142e4e6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3adc6adb142e4e6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3adc6adb142e4e6d)]
    fn native_3adc6adb142e4e6d(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3adc6adb142e4e6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3adc6adb142e4e6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3ADC6ADB142E4E6D,
        GROUP_NAME,
        "count_rust_s_help_3adc6adb142e4e6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3adc6adb142e4e6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3adc6adb142e4e6d)]
    fn reference_3adc6adb142e4e6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3adc6adb142e4e6d"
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
                criterion::BenchmarkId::new(NATIVE_E742E7D58B01D7B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e742e7d58b01d7b4(regime);
                    bencher.iter(|| native_e742e7d58b01d7b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E742E7D58B01D7B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e742e7d58b01d7b4(regime);
                    bencher.iter(|| reference_e742e7d58b01d7b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD36451F05025B78.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad36451f05025b78(regime);
                    bencher.iter(|| native_ad36451f05025b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD36451F05025B78.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad36451f05025b78(regime);
                    bencher.iter(|| reference_ad36451f05025b78(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F8BE128830C4A8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f8be128830c4a8b(regime);
                    bencher.iter(|| native_2f8be128830c4a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2F8BE128830C4A8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2f8be128830c4a8b(regime);
                    bencher.iter(|| reference_2f8be128830c4a8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_926CD29AA09529A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_926cd29aa09529a2(regime);
                    bencher.iter(|| native_926cd29aa09529a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_926CD29AA09529A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_926cd29aa09529a2(regime);
                    bencher.iter(|| reference_926cd29aa09529a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5AF6AF70163285C0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5af6af70163285c0(regime);
                    bencher.iter(|| native_5af6af70163285c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AF6AF70163285C0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5af6af70163285c0(regime);
                    bencher.iter(|| reference_5af6af70163285c0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_735C273D0674602F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_735c273d0674602f(regime);
                    bencher.iter(|| native_735c273d0674602f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_735C273D0674602F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_735c273d0674602f(regime);
                    bencher.iter(|| reference_735c273d0674602f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF5657947202CF55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff5657947202cf55(regime);
                    bencher.iter(|| native_ff5657947202cf55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF5657947202CF55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff5657947202cf55(regime);
                    bencher.iter(|| reference_ff5657947202cf55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_28F6E223C6D81A2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_28f6e223c6d81a2f(regime);
                    bencher.iter(|| native_28f6e223c6d81a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28F6E223C6D81A2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28f6e223c6d81a2f(regime);
                    bencher.iter(|| reference_28f6e223c6d81a2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CE7730F90AFC24D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ce7730f90afc24d(regime);
                    bencher.iter(|| native_3ce7730f90afc24d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3CE7730F90AFC24D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3ce7730f90afc24d(regime);
                    bencher.iter(|| reference_3ce7730f90afc24d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B4ECB02142D6EB37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b4ecb02142d6eb37(regime);
                    bencher.iter(|| native_b4ecb02142d6eb37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B4ECB02142D6EB37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b4ecb02142d6eb37(regime);
                    bencher.iter(|| reference_b4ecb02142d6eb37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_201205CEDA1D8B2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_201205ceda1d8b2e(regime);
                    bencher.iter(|| native_201205ceda1d8b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_201205CEDA1D8B2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_201205ceda1d8b2e(regime);
                    bencher.iter(|| reference_201205ceda1d8b2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CC2001860407386.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cc2001860407386(regime);
                    bencher.iter(|| native_2cc2001860407386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2CC2001860407386.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2cc2001860407386(regime);
                    bencher.iter(|| reference_2cc2001860407386(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_473FC5BE6536CBCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_473fc5be6536cbcd(regime);
                    bencher.iter(|| native_473fc5be6536cbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_473FC5BE6536CBCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_473fc5be6536cbcd(regime);
                    bencher.iter(|| reference_473fc5be6536cbcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ADE2C876F9E7E6F8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ade2c876f9e7e6f8(regime);
                    bencher.iter(|| native_ade2c876f9e7e6f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADE2C876F9E7E6F8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ade2c876f9e7e6f8(regime);
                    bencher.iter(|| reference_ade2c876f9e7e6f8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BA8A12C9AB1D861.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ba8a12c9ab1d861(regime);
                    bencher.iter(|| native_8ba8a12c9ab1d861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BA8A12C9AB1D861.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ba8a12c9ab1d861(regime);
                    bencher.iter(|| reference_8ba8a12c9ab1d861(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0B6B63C467FC95D4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0b6b63c467fc95d4(regime);
                    bencher.iter(|| native_0b6b63c467fc95d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0B6B63C467FC95D4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0b6b63c467fc95d4(regime);
                    bencher.iter(|| reference_0b6b63c467fc95d4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9B97E79939C23845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9b97e79939c23845(regime);
                    bencher.iter(|| native_9b97e79939c23845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9B97E79939C23845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9b97e79939c23845(regime);
                    bencher.iter(|| reference_9b97e79939c23845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE01425309001BB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe01425309001bb3(regime);
                    bencher.iter(|| native_fe01425309001bb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE01425309001BB3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe01425309001bb3(regime);
                    bencher.iter(|| reference_fe01425309001bb3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E91EF9DDCAFD51A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e91ef9ddcafd51a(regime);
                    bencher.iter(|| native_3e91ef9ddcafd51a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E91EF9DDCAFD51A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e91ef9ddcafd51a(regime);
                    bencher.iter(|| reference_3e91ef9ddcafd51a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61CD356995C3B5F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61cd356995c3b5f6(regime);
                    bencher.iter(|| native_61cd356995c3b5f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61CD356995C3B5F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61cd356995c3b5f6(regime);
                    bencher.iter(|| reference_61cd356995c3b5f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_49E955F757BDDB8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_49e955f757bddb8f(regime);
                    bencher.iter(|| native_49e955f757bddb8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_49E955F757BDDB8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_49e955f757bddb8f(regime);
                    bencher.iter(|| reference_49e955f757bddb8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78F7E6CAABC32501.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78f7e6caabc32501(regime);
                    bencher.iter(|| native_78f7e6caabc32501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78F7E6CAABC32501.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78f7e6caabc32501(regime);
                    bencher.iter(|| reference_78f7e6caabc32501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0001894A5883BBF0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0001894a5883bbf0(regime);
                    bencher.iter(|| native_0001894a5883bbf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0001894A5883BBF0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0001894a5883bbf0(regime);
                    bencher.iter(|| reference_0001894a5883bbf0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B8606D56545E2E43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b8606d56545e2e43(regime);
                    bencher.iter(|| native_b8606d56545e2e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8606D56545E2E43.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8606d56545e2e43(regime);
                    bencher.iter(|| reference_b8606d56545e2e43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9FB42DA9B344F104.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9fb42da9b344f104(regime);
                    bencher.iter(|| native_9fb42da9b344f104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9FB42DA9B344F104.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9fb42da9b344f104(regime);
                    bencher.iter(|| reference_9fb42da9b344f104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_808CA80A0720FDA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_808ca80a0720fda5(regime);
                    bencher.iter(|| native_808ca80a0720fda5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_808CA80A0720FDA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_808ca80a0720fda5(regime);
                    bencher.iter(|| reference_808ca80a0720fda5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F02C8270780F2A68.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f02c8270780f2a68(regime);
                    bencher.iter(|| native_f02c8270780f2a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F02C8270780F2A68.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f02c8270780f2a68(regime);
                    bencher.iter(|| reference_f02c8270780f2a68(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F1710B9044396C4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f1710b9044396c4e(regime);
                    bencher.iter(|| native_f1710b9044396c4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F1710B9044396C4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f1710b9044396c4e(regime);
                    bencher.iter(|| reference_f1710b9044396c4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FACD63200CE7C30A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_facd63200ce7c30a(regime);
                    bencher.iter(|| native_facd63200ce7c30a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FACD63200CE7C30A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_facd63200ce7c30a(regime);
                    bencher.iter(|| reference_facd63200ce7c30a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF84A6A86BDAE53D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef84a6a86bdae53d(regime);
                    bencher.iter(|| native_ef84a6a86bdae53d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF84A6A86BDAE53D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef84a6a86bdae53d(regime);
                    bencher.iter(|| reference_ef84a6a86bdae53d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B90EF856D70629C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b90ef856d70629c(regime);
                    bencher.iter(|| native_1b90ef856d70629c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B90EF856D70629C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b90ef856d70629c(regime);
                    bencher.iter(|| reference_1b90ef856d70629c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3ADC6ADB142E4E6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3adc6adb142e4e6d(regime);
                    bencher.iter(|| native_3adc6adb142e4e6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3ADC6ADB142E4E6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3adc6adb142e4e6d(regime);
                    bencher.iter(|| reference_3adc6adb142e4e6d(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_E742E7D58B01D7B4 , REFERENCE_E742E7D58B01D7B4 , NATIVE_AD36451F05025B78 , REFERENCE_AD36451F05025B78 , NATIVE_2F8BE128830C4A8B , REFERENCE_2F8BE128830C4A8B , NATIVE_926CD29AA09529A2 , REFERENCE_926CD29AA09529A2 , NATIVE_5AF6AF70163285C0 , REFERENCE_5AF6AF70163285C0 , NATIVE_735C273D0674602F , REFERENCE_735C273D0674602F , NATIVE_FF5657947202CF55 , REFERENCE_FF5657947202CF55 , NATIVE_28F6E223C6D81A2F , REFERENCE_28F6E223C6D81A2F , NATIVE_3CE7730F90AFC24D , REFERENCE_3CE7730F90AFC24D , NATIVE_B4ECB02142D6EB37 , REFERENCE_B4ECB02142D6EB37 , NATIVE_201205CEDA1D8B2E , REFERENCE_201205CEDA1D8B2E , NATIVE_2CC2001860407386 , REFERENCE_2CC2001860407386 , NATIVE_473FC5BE6536CBCD , REFERENCE_473FC5BE6536CBCD , NATIVE_ADE2C876F9E7E6F8 , REFERENCE_ADE2C876F9E7E6F8 , NATIVE_8BA8A12C9AB1D861 , REFERENCE_8BA8A12C9AB1D861 , NATIVE_0B6B63C467FC95D4 , REFERENCE_0B6B63C467FC95D4 , NATIVE_9B97E79939C23845 , REFERENCE_9B97E79939C23845 , NATIVE_FE01425309001BB3 , REFERENCE_FE01425309001BB3 , NATIVE_3E91EF9DDCAFD51A , REFERENCE_3E91EF9DDCAFD51A , NATIVE_61CD356995C3B5F6 , REFERENCE_61CD356995C3B5F6 , NATIVE_49E955F757BDDB8F , REFERENCE_49E955F757BDDB8F , NATIVE_78F7E6CAABC32501 , REFERENCE_78F7E6CAABC32501 , NATIVE_0001894A5883BBF0 , REFERENCE_0001894A5883BBF0 , NATIVE_B8606D56545E2E43 , REFERENCE_B8606D56545E2E43 , NATIVE_9FB42DA9B344F104 , REFERENCE_9FB42DA9B344F104 , NATIVE_808CA80A0720FDA5 , REFERENCE_808CA80A0720FDA5 , NATIVE_F02C8270780F2A68 , REFERENCE_F02C8270780F2A68 , NATIVE_F1710B9044396C4E , REFERENCE_F1710B9044396C4E , NATIVE_FACD63200CE7C30A , REFERENCE_FACD63200CE7C30A , NATIVE_EF84A6A86BDAE53D , REFERENCE_EF84A6A86BDAE53D , NATIVE_1B90EF856D70629C , REFERENCE_1B90EF856D70629C , NATIVE_3ADC6ADB142E4E6D , REFERENCE_3ADC6ADB142E4E6D] , } , } ,);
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
